use std::fs;
use std::path::PathBuf;

use base64::Engine;
use chrono::Utc;
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

use crate::bookmarks::{
    chrome_bookmarks_default_path, import_chrome_into_data, parse_bookmarks_content,
    read_chrome_bookmarks_file, BookmarkImportResult,
};
use crate::icons::{import_icon_from_clipboard, set_custom_icon};
use crate::models::{compute_usage_stats, sort_items, Note, UsageStats};
use crate::secrets::encrypt_secret;
use crate::state::SharedState;

#[tauri::command]
pub fn batch_remove_items(ids: Vec<String>, state: State<'_, SharedState>) -> Result<u32, String> {
    state.with_mut(|inner| {
        let before = inner.data.items.len();
        inner.data.items.retain(|i| !ids.contains(&i.id));
        let removed = before.saturating_sub(inner.data.items.len()) as u32;
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(removed)
    })
}

#[tauri::command]
pub fn batch_set_group(
    ids: Vec<String>,
    group_id: Option<String>,
    state: State<'_, SharedState>,
) -> Result<u32, String> {
    state.with_mut(|inner| {
        let mut n = 0u32;
        for item in &mut inner.data.items {
            if ids.contains(&item.id) {
                item.group_id = group_id.clone();
                item.updated_at = Utc::now();
                n += 1;
            }
        }
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(n)
    })
}

#[tauri::command]
pub fn batch_set_icon(
    ids: Vec<String>,
    icon: String,
    state: State<'_, SharedState>,
) -> Result<u32, String> {
    state.with_mut(|inner| {
        let paths = inner.paths.clone();
        let mut n = 0u32;
        for id in &ids {
            if inner.data.items.iter().any(|i| i.id == *id) {
                let icon_ref =
                    set_custom_icon(&paths, id, &icon).map_err(|e| e.to_string())?;
                if let Some(item) = inner.data.items.iter_mut().find(|i| i.id == *id) {
                    item.icon = Some(icon_ref);
                    item.updated_at = Utc::now();
                    n += 1;
                }
            }
        }
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(n)
    })
}

#[tauri::command]
pub fn update_remote_item(
    id: String,
    title: Option<String>,
    username: Option<String>,
    password: Option<String>,
    state: State<'_, SharedState>,
) -> Result<crate::models::NavItem, String> {
    state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        if item.item_type != crate::models::ItemType::Remote {
            return Err("仅远程桌面项可编辑凭据".to_string());
        }
        if let Some(t) = title {
            item.title = t.chars().take(64).collect();
        }
        if let Some(u) = username {
            item.rdp_username = if u.is_empty() { None } else { Some(u) };
        }
        if let Some(pw) = password {
            if pw.is_empty() {
                item.rdp_password_enc = None;
            } else {
                item.rdp_password_enc = Some(
                    encrypt_secret(&inner.paths, &pw).map_err(|e| e.to_string())?,
                );
            }
        }
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn import_chrome_bookmarks(
    group_id: Option<String>,
    use_default_path: Option<bool>,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<BookmarkImportResult, String> {
    let content = if use_default_path.unwrap_or(true) {
        if let Some(p) = chrome_bookmarks_default_path() {
            if p.exists() {
                read_chrome_bookmarks_file(&p)?
            } else {
                pick_bookmarks_file(&app)?
            }
        } else {
            pick_bookmarks_file(&app)?
        }
    } else {
        pick_bookmarks_file(&app)?
    };

    let entries = parse_bookmarks_content(&content).map_err(|e| e.to_string())?;
    let result = state.with_mut(|inner| {
        let gid = group_id.or_else(|| {
            inner
                .data
                .groups
                .iter()
                .find(|g| g.name == "网页")
                .map(|g| g.id.clone())
        });
        let result = import_chrome_into_data(&mut inner.data, &entries, gid.clone());
        sort_items(&mut inner.data.items, &inner.settings.sort_mode);
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(result)
    })?;
    let state_clone = state.inner().clone();
    std::thread::spawn(move || {
        crate::commands::backfill_missing_icons(&state_clone, app);
    });
    Ok(result)
}

fn pick_bookmarks_file(app: &AppHandle) -> Result<String, String> {
    let path = app
        .dialog()
        .file()
        .add_filter("书签文件", &["json", "html", "htm"])
        .set_file_name("Bookmarks")
        .blocking_pick_file();
    let Some(file_path) = path else {
        return Err("已取消".to_string());
    };
    let path_buf = file_path.into_path().map_err(|e| e.to_string())?;
    read_chrome_bookmarks_file(&path_buf).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn pick_icon_file(id: String, app: AppHandle, state: State<'_, SharedState>) -> Result<crate::models::NavItem, String> {
    let path = app
        .dialog()
        .file()
        .add_filter("图片", &["png", "jpg", "jpeg", "ico", "webp", "bmp"])
        .blocking_pick_file();
    let Some(file_path) = path else {
        return Err("已取消".to_string());
    };
    let path_buf = file_path.into_path().map_err(|e| e.to_string())?;
    let bytes = fs::read(&path_buf).map_err(|e| e.to_string())?;
    let mime = guess_image_mime(&path_buf);
    let b64 = base64::engine::general_purpose::STANDARD.encode(&bytes);
    let payload = format!("data:{mime};base64,{b64}");
    let item = state.with_mut(|inner| {
        let icon_ref = set_custom_icon(&inner.paths, &id, &payload).map_err(|e| e.to_string())?;
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.icon = Some(icon_ref);
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })?;
    let _ = app.emit("icon-updated", id);
    Ok(item)
}

fn guess_image_mime(path: &PathBuf) -> &'static str {
    match path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("bmp") => "image/bmp",
        _ => "image/png",
    }
}

#[tauri::command]
pub fn import_icon_from_clipboard_cmd(
    id: String,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<crate::models::NavItem, String> {
    let item = state.with_mut(|inner| {
        import_icon_from_clipboard(&inner.paths, &id).map_err(|e| e.to_string())?;
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.icon = Some(format!("{id}.png"));
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })?;
    let _ = app.emit("icon-updated", id);
    Ok(item)
}

#[tauri::command]
pub fn get_usage_stats(state: State<'_, SharedState>) -> Result<UsageStats, String> {
    Ok(state.read(|inner| compute_usage_stats(&inner.data.items)))
}

#[tauri::command]
pub fn save_notes(notes: Vec<Note>, state: State<'_, SharedState>) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.data.notes = notes;
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

pub fn apply_widget_mode_from_settings(
    app: AppHandle,
    state: &SharedState,
) -> Result<(), String> {
    let enabled = state.read(|inner| inner.settings.widget_mode);
    apply_widget_window(&app, enabled)
}

#[tauri::command]
pub async fn apply_widget_mode(
    enabled: bool,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.settings.widget_mode = enabled;
        crate::storage::save_settings(&inner.paths, &inner.settings).map_err(|e| e.to_string())?;
        Ok(())
    })?;
    apply_widget_window(&app, enabled)
}

pub fn apply_widget_window(app: &AppHandle, enabled: bool) -> Result<(), String> {
    use tauri::{LogicalSize, Size};
    let window = app
        .get_webview_window("main")
        .ok_or_else(|| "主窗口不存在".to_string())?;
    window
        .set_always_on_top(enabled)
        .map_err(|e| e.to_string())?;
    if enabled {
        window
            .set_size(Size::Logical(LogicalSize {
                width: 400.0,
                height: 560.0,
            }))
            .map_err(|e| e.to_string())?;
        window.set_resizable(true).map_err(|e| e.to_string())?;
        window
            .set_min_size(Some(Size::Logical(LogicalSize {
                width: 320.0,
                height: 400.0,
            })))
            .map_err(|e| e.to_string())?;
    } else {
        window
            .set_size(Size::Logical(LogicalSize {
                width: 960.0,
                height: 640.0,
            }))
            .map_err(|e| e.to_string())?;
        window.set_resizable(true).map_err(|e| e.to_string())?;
        window.set_min_size(None::<Size>).map_err(|e| e.to_string())?;
    }
    Ok(())
}
