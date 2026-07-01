use std::path::Path;
use std::process::Command;

use crate::error::{AppError, AppResult};
use crate::models::NavItem;
use crate::secrets::decrypt_secret;
use crate::storage::DataPaths;

pub fn open_item(
    item: &NavItem,
    modifiers: Option<&str>,
    paths: Option<&DataPaths>,
) -> AppResult<()> {
    if modifiers == Some("ctrl") {
        return copy_item_content(item);
    }

    match item.item_type {
        crate::models::ItemType::Web => open_web(item),
        crate::models::ItemType::Local => open_local(item),
        crate::models::ItemType::Remote => open_remote(item, paths),
    }
}

fn open_local(item: &NavItem) -> AppResult<()> {
    if let Some(p) = &item.path {
        open::that(p).map_err(|e| AppError::msg(e.to_string()))?;
    }
    Ok(())
}

fn open_web(item: &NavItem) -> AppResult<()> {
    let url = item.url.as_ref().ok_or(AppError::InvalidInput)?;
    match item.open_with.as_str() {
        "chrome" => launch_browser(
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            url,
        ),
        "edge" => launch_browser(
            r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
            url,
        ),
        "firefox" => launch_browser(
            r"C:\Program Files\Mozilla Firefox\firefox.exe",
            url,
        ),
        _ => open::that(url).map_err(|e| AppError::msg(e.to_string())),
    }
}

#[cfg(windows)]
fn open_remote(item: &NavItem, paths: Option<&DataPaths>) -> AppResult<()> {
    let addr = item
        .url
        .as_ref()
        .ok_or(AppError::InvalidInput)?
        .trim();
    let mstsc = Path::new(r"C:\Windows\System32\mstsc.exe");
    if !mstsc.exists() {
        return Err(AppError::msg("未找到 mstsc.exe，请确认已安装远程桌面客户端"));
    }

    let user = item.rdp_username.as_deref().filter(|s| !s.is_empty());
    let pass = paths.and_then(|p| {
        item.rdp_password_enc
            .as_ref()
            .filter(|s| !s.is_empty())
            .and_then(|enc| decrypt_secret(p, enc).ok())
    });

    if let (Some(user), Some(pass)) = (user, pass.as_deref()) {
        let target = format!("TERMSRV/{addr}");
        let _ = Command::new("cmdkey")
            .args([
                "/generic:",
                &target,
                "/user:",
                user,
                "/pass:",
                pass,
            ])
            .output();
    } else if let Some(user) = user {
        let target = format!("TERMSRV/{addr}");
        let _ = Command::new("cmdkey")
            .args(["/generic:", &target, "/user:", user])
            .output();
    }

    Command::new(mstsc)
        .arg(format!("/v:{addr}"))
        .spawn()
        .map_err(|e| AppError::msg(format!("启动远程桌面失败: {e}")))?;
    Ok(())
}

#[cfg(not(windows))]
fn open_remote(_item: &NavItem, _paths: Option<&DataPaths>) -> AppResult<()> {
    Err(AppError::msg("远程桌面连接仅支持 Windows"))
}

fn launch_browser(exe: &str, url: &str) -> AppResult<()> {
    if Path::new(exe).exists() {
        Command::new(exe)
            .arg(url)
            .spawn()
            .map_err(|e| AppError::msg(e.to_string()))?;
        Ok(())
    } else {
        open::that(url).map_err(|e| AppError::msg(e.to_string()))
    }
}

pub fn copy_item_content(item: &NavItem) -> AppResult<()> {
    let _text = match item.item_type {
        crate::models::ItemType::Web | crate::models::ItemType::Remote => item.url.clone(),
        crate::models::ItemType::Local => item.path.clone(),
    }
    .ok_or(AppError::InvalidInput)?;
    Ok(())
}

pub fn reveal_in_explorer(path: &str) -> AppResult<()> {
    let p = Path::new(path);
    if p.is_file() {
        Command::new("explorer")
            .arg(format!("/select,{}", p.display()))
            .spawn()
            .map_err(|e| AppError::msg(e.to_string()))?;
    } else {
        open::that(path).map_err(|e| AppError::msg(e.to_string()))?;
    }
    Ok(())
}
