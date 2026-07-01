use std::collections::HashMap;
use std::fs;
use std::path::Path;

use image::{ImageBuffer, Rgba};
use reqwest::blocking::Client;
use resvg::tiny_skia::{self, IntSize, Transform};
use resvg::usvg;
use url::Url;

use crate::error::{AppError, AppResult};
use crate::models::{ItemType, NavItem};
use crate::storage::DataPaths;

const ICON_SIZE: u32 = 64;
const ICONIFY_BASE: &str = "https://api.iconify.design";

/// 域名 → Simple Icons 品牌 slug（https://github.com/simple-icons/simple-icons）
fn simple_icon_slug(host: &str) -> Option<String> {
    let h = host.strip_prefix("www.").unwrap_or(host);
    static MAP: &[(&str, &str)] = &[
        ("doubao.com", "bytedance"),
        ("deepseek.com", "deepseek"),
        ("chat.deepseek.com", "deepseek"),
        ("baidu.com", "baidu"),
        ("zhihu.com", "zhihu"),
        ("bilibili.com", "bilibili"),
        ("taobao.com", "taobao"),
        ("jd.com", "jd"),
        ("github.com", "github"),
        ("figma.com", "figma"),
        ("notion.so", "notion"),
        ("google.com", "google"),
        ("microsoft.com", "microsoft"),
        ("qq.com", "tencentqq"),
        ("weixin.qq.com", "wechat"),
        ("163.com", "neteasecloudmusic"),
        ("youtube.com", "youtube"),
        ("twitter.com", "x"),
        ("x.com", "x"),
        ("facebook.com", "facebook"),
        ("instagram.com", "instagram"),
        ("linkedin.com", "linkedin"),
        ("reddit.com", "reddit"),
        ("stackoverflow.com", "stackoverflow"),
        ("npmjs.com", "npm"),
        ("nodejs.org", "nodedotjs"),
        ("rust-lang.org", "rust"),
        ("python.org", "python"),
        ("vuejs.org", "vuedotjs"),
        ("react.dev", "react"),
        ("angular.io", "angular"),
        ("docker.com", "docker"),
        ("kubernetes.io", "kubernetes"),
        ("aws.amazon.com", "amazonaws"),
        ("aliyun.com", "alibabacloud"),
        ("tencent.com", "tencentqq"),
    ];
    let map: HashMap<&str, &str> = MAP.iter().copied().collect();
    if let Some(&slug) = map.get(h) {
        return Some(slug.to_string());
    }
    // 主域名段作为 slug 尝试（如 foo.com → foo）
    h.split('.')
        .next()
        .filter(|s| s.len() >= 2)
        .map(|s| s.to_string())
}

/// 从 Iconify 免费 API 拉取 SVG 并栅格化为 PNG
fn fetch_iconify(client: &Client, collection: &str, name: &str, dest: &Path) -> bool {
    let url = format!("{ICONIFY_BASE}/{collection}/{name}.svg");
    let resp = match client.get(&url).send() {
        Ok(r) if r.status().is_success() => r,
        _ => return false,
    };
    let bytes = match resp.bytes() {
        Ok(b) if !b.is_empty() => b,
        _ => return false,
    };
    rasterize_svg(&bytes, dest)
}

fn rasterize_svg(svg_data: &[u8], dest: &Path) -> bool {
    let tree = match usvg::Tree::from_data(svg_data, &usvg::Options::default()) {
        Ok(t) => t,
        Err(_) => return false,
    };
    let size = match IntSize::from_wh(ICON_SIZE, ICON_SIZE) {
        Some(s) => s,
        None => return false,
    };
    let mut pixmap = match tiny_skia::Pixmap::new(size.width(), size.height()) {
        Some(p) => p,
        None => return false,
    };
    let svg_w = tree.size().width();
    let svg_h = tree.size().height();
    if svg_w <= 0.0 || svg_h <= 0.0 {
        return false;
    }
    let scale = (ICON_SIZE as f32 / svg_w).min(ICON_SIZE as f32 / svg_h);
    let transform = Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    pixmap.save_png(dest).is_ok()
}

fn icon_meta_path(paths: &DataPaths, item_id: &str) -> std::path::PathBuf {
    paths.icons_dir.join(format!("{item_id}.meta"))
}

/// 自动拉取图标的缓存键（URL/路径变化时需重新下载）
pub fn icon_cache_key(item: &NavItem) -> String {
    match item.item_type {
        ItemType::Web => format!("web:{}", item.url.as_deref().unwrap_or("")),
        ItemType::Remote => format!("remote:{}", item.url.as_deref().unwrap_or("")),
        ItemType::Local => format!("local:{}", item.path.as_deref().unwrap_or("")),
    }
}

fn read_icon_meta(paths: &DataPaths, item_id: &str) -> Option<String> {
    fs::read_to_string(icon_meta_path(paths, item_id))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

fn write_icon_meta(paths: &DataPaths, item_id: &str, key: &str) {
    let _ = fs::write(icon_meta_path(paths, item_id), key);
}

/// 磁盘 PNG + `.meta` 键一致则跳过网络；`force` 为 true 时强制重拉（右键刷新）
pub fn fetch_item_icon(
    paths: &DataPaths,
    item: &NavItem,
    force: bool,
) -> AppResult<Option<String>> {
    paths.ensure_dirs()?;
    let dest = paths.icons_dir.join(format!("{}.png", item.id));
    let key = icon_cache_key(item);

    if !force && dest.exists() {
        match read_icon_meta(paths, &item.id) {
            Some(stored) if stored == key => {
                return Ok(Some(format!("{}.png", item.id)));
            }
            None => {
                // 旧版仅有 PNG、无 meta：直接复用并补齐键，避免启动重复下载
                write_icon_meta(paths, &item.id, &key);
                return Ok(Some(format!("{}.png", item.id)));
            }
            _ => {}
        }
    }

    let ok = match item.item_type {
        ItemType::Web => {
            if let Some(url) = &item.url {
                fetch_web_icon(url, &dest)
            } else {
                false
            }
        }
        ItemType::Remote => fetch_type_icon("mdi", "remote-desktop", &dest),
        ItemType::Local => {
            if extract_shell_icon(item.path.as_deref().unwrap_or(""), &dest) {
                true
            } else {
                fetch_type_icon("mdi", "folder-outline", &dest)
            }
        }
    };

    if !ok {
        let letter = item.title.chars().next().unwrap_or('?');
        let _ = generate_letter_icon(letter, &dest);
    }

    if dest.exists() {
        write_icon_meta(paths, &item.id, &key);
        Ok(Some(format!("{}.png", item.id)))
    } else {
        Ok(None)
    }
}

fn http_client() -> Option<Client> {
    Client::builder()
        .connect_timeout(std::time::Duration::from_secs(3))
        .timeout(std::time::Duration::from_secs(6))
        .user_agent("WinNav/1.0")
        .build()
        .ok()
}

fn fetch_type_icon(collection: &str, name: &str, dest: &Path) -> bool {
    let client = match http_client() {
        Some(c) => c,
        None => return false,
    };
    fetch_iconify(&client, collection, name, dest)
}

fn fetch_web_icon(url_str: &str, dest: &Path) -> bool {
    let parsed = match Url::parse(url_str) {
        Ok(u) => u,
        Err(_) => return false,
    };
    let host = match parsed.host_str() {
        Some(h) => h,
        None => return false,
    };
    let scheme = parsed.scheme();
    let client = match http_client() {
        Some(c) => c,
        None => return false,
    };

    // 1. Simple Icons（Iconify 免费 CDN）
    if let Some(slug) = simple_icon_slug(host) {
        if fetch_iconify(&client, "simple-icons", &slug, dest) {
            return true;
        }
        if fetch_iconify(&client, "logos", &slug, dest) {
            return true;
        }
    }

    // 2. DuckDuckGo 图标库（免费 favicon 聚合）
    if try_download_raster(
        &client,
        &format!("https://icons.duckduckgo.com/ip3/{host}.ico"),
        dest,
    ) {
        return true;
    }

    // 3. 站点自带 favicon
    if try_download_raster(&client, &format!("{scheme}://{host}/favicon.ico"), dest) {
        return true;
    }
    if !host.starts_with("www.") {
        if try_download_raster(
            &client,
            &format!("{scheme}://www.{host}/favicon.ico"),
            dest,
        ) {
            return true;
        }
    }

    // 4. 通用网页图标（Material Design Icons / Iconify）
    fetch_iconify(&client, "mdi", "web", dest)
}

fn try_download_raster(client: &Client, url: &str, dest: &Path) -> bool {
    let resp = match client.get(url).send() {
        Ok(r) if r.status().is_success() => r,
        _ => return false,
    };
    let bytes = match resp.bytes() {
        Ok(b) if !b.is_empty() => b,
        _ => return false,
    };
    save_icon_bytes(&bytes, dest)
}

fn save_icon_bytes(bytes: &[u8], dest: &Path) -> bool {
    if bytes.starts_with(b"<") {
        return rasterize_svg(bytes, dest);
    }
    if let Ok(img) = image::load_from_memory(bytes) {
        let resized = img.resize_to_fill(ICON_SIZE, ICON_SIZE, image::imageops::FilterType::Triangle);
        return resized.save(dest).is_ok();
    }
    false
}

#[cfg(windows)]
fn extract_shell_icon(path_str: &str, _dest: &Path) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
    use windows::Win32::UI::WindowsAndMessaging::DestroyIcon;

    let wide: Vec<u16> = OsStr::new(path_str)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let mut shfi = SHFILEINFOW::default();
    unsafe {
        let result = SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            Default::default(),
            Some(&mut shfi),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        );
        if result == 0 || shfi.hIcon.is_invalid() {
            return false;
        }
        let _ = DestroyIcon(shfi.hIcon);
    }
    false
}

#[cfg(not(windows))]
fn extract_shell_icon(_path_str: &str, _dest: &Path) -> bool {
    false
}

fn generate_letter_icon(letter: char, dest: &Path) -> bool {
    let hue = (letter as u32).wrapping_mul(37) % 360;
    let (r, g, b) = hsl_to_rgb(hue as f32 / 360.0, 0.45, 0.55);
    let mut img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::new(ICON_SIZE, ICON_SIZE);
    for pixel in img.pixels_mut() {
        *pixel = Rgba([r, g, b, 255]);
    }
    img.save(dest).is_ok()
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let r = hue_to_rgb(p, q, h + 1.0 / 3.0);
    let g = hue_to_rgb(p, q, h);
    let b = hue_to_rgb(p, q, h - 1.0 / 3.0);
    ((r * 255.0) as u8, (g * 255.0) as u8, (b * 255.0) as u8)
}

fn hue_to_rgb(p: f32, q: f32, mut t: f32) -> f32 {
    if t < 0.0 {
        t += 1.0;
    }
    if t > 1.0 {
        t -= 1.0;
    }
    if t < 1.0 / 6.0 {
        return p + (q - p) * 6.0 * t;
    }
    if t < 1.0 / 2.0 {
        return q;
    }
    if t < 2.0 / 3.0 {
        return p + (q - p) * (2.0 / 3.0 - t) * 6.0;
    }
    p
}

pub fn set_custom_icon(paths: &DataPaths, item_id: &str, icon_data: &str) -> AppResult<String> {
    paths.ensure_dirs()?;
    let dest = paths.icons_dir.join(format!("{item_id}.png"));

    if icon_data.starts_with("emoji:") {
        let fname = format!("{item_id}.emoji");
        let marker = paths.icons_dir.join(&fname);
        fs::write(&marker, &icon_data[6..]).map_err(|e| AppError::msg(e.to_string()))?;
        write_icon_meta(paths, item_id, "custom:emoji");
        return Ok(fname);
    }

    if icon_data.starts_with("data:image") {
        let b64 = icon_data.split(',').nth(1).unwrap_or("");
        let bytes = base64::Engine::decode(
            &base64::engine::general_purpose::STANDARD,
            b64,
        )
        .map_err(|e| AppError::msg(e.to_string()))?;
        if !save_icon_bytes(&bytes, &dest) {
            return Err(AppError::msg(
                "无法解码或保存该图片，请尝试 PNG、JPG 等常见格式",
            ));
        }
        let emoji_marker = paths.icons_dir.join(format!("{item_id}.emoji"));
        let _ = fs::remove_file(emoji_marker);
        write_icon_meta(paths, item_id, "custom:data");
        return Ok(format!("{item_id}.png"));
    }

    if icon_data.starts_with("iconify:") {
        let spec = icon_data.trim_start_matches("iconify:");
        let (collection, name) = parse_iconify_spec(spec)
            .ok_or_else(|| AppError::msg("图标格式应为 collection:name，如 mdi:home"))?;
        let client = http_client().ok_or_else(|| AppError::msg("网络初始化失败"))?;
        if !fetch_iconify(&client, collection, name, &dest) {
            return Err(AppError::msg("无法从 Iconify 图标库下载该图标"));
        }
        let emoji_marker = paths.icons_dir.join(format!("{item_id}.emoji"));
        let _ = fs::remove_file(emoji_marker);
        write_icon_meta(paths, item_id, &format!("custom:iconify:{spec}"));
        return Ok(format!("{item_id}.png"));
    }

    Err(AppError::msg("不支持的图标格式"))
}

fn parse_iconify_spec(spec: &str) -> Option<(&str, &str)> {
    let (collection, name) = spec.split_once(':')?;
    if collection.is_empty() || name.is_empty() {
        None
    } else {
        Some((collection, name))
    }
}

pub fn read_emoji(paths: &DataPaths, icon: &str) -> Option<String> {
    if icon.ends_with(".emoji") {
        fs::read_to_string(paths.icons_dir.join(icon)).ok()
    } else {
        None
    }
}

/// 从剪贴板图片生成图标（Win+Shift+S 截图后可用）
pub fn import_icon_from_clipboard(paths: &DataPaths, item_id: &str) -> AppResult<()> {
    paths.ensure_dirs()?;
    let mut clipboard = arboard::Clipboard::new().map_err(|e| AppError::msg(e.to_string()))?;
    let img = clipboard
        .get_image()
        .map_err(|_| AppError::msg("剪贴板中没有图片，请先截图 (Win+Shift+S)"))?;
    let w = img.width as u32;
    let h = img.height as u32;
    if w == 0 || h == 0 {
        return Err(AppError::msg("剪贴板图片无效"));
    }
    let bytes: Vec<u8> = img.bytes.into_owned();
    let dest = paths.icons_dir.join(format!("{item_id}.png"));
    let buffer = if bytes.len() == (w as usize) * (h as usize) * 4 {
        image::ImageBuffer::<image::Rgba<u8>, Vec<u8>>::from_raw(w, h, bytes)
    } else {
        None
    }
    .ok_or_else(|| AppError::msg("无法处理剪贴板图片"))?;
    let dynamic = image::DynamicImage::ImageRgba8(buffer);
    let resized = dynamic.resize_to_fill(ICON_SIZE, ICON_SIZE, image::imageops::FilterType::Triangle);
    resized
        .save(&dest)
        .map_err(|e| AppError::msg(e.to_string()))?;
    write_icon_meta(paths, item_id, "custom:clipboard");
    Ok(())
}

pub fn icon_url(paths: &DataPaths, icon: &str) -> Option<String> {
    if icon.ends_with(".emoji") {
        return None;
    }
    let path = paths.icons_dir.join(icon);
    if path.exists() {
        Some(path.to_string_lossy().to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_baidu() {
        assert_eq!(simple_icon_slug("www.baidu.com").as_deref(), Some("baidu"));
    }

    #[test]
    fn slug_doubao() {
        assert_eq!(simple_icon_slug("doubao.com").as_deref(), Some("bytedance"));
    }

    #[test]
    fn cache_key_web() {
        let item = NavItem {
            id: "x".into(),
            item_type: ItemType::Web,
            title: "百度".into(),
            url: Some("https://www.baidu.com".into()),
            path: None,
            order: 0,
            pinned: false,
            group_id: None,
            icon: None,
            open_with: "default".into(),
            last_opened_at: None,
            open_count: 0,
            open_history: Vec::new(),
            rdp_username: None,
            rdp_password_enc: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
            invalid: false,
        };
        assert_eq!(
            icon_cache_key(&item),
            "web:https://www.baidu.com"
        );
    }
}
