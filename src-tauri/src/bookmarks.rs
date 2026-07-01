use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::error::{AppError, AppResult};
use crate::import_export::item_exists;
use crate::models::{new_id, AppData, ItemType, NavItem};
use chrono::Utc;

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookmarkImportResult {
    pub added: u32,
    pub skipped: u32,
    pub group_id: Option<String>,
}

pub fn chrome_bookmarks_default_path() -> Option<PathBuf> {
    dirs::data_local_dir().map(|d| {
        d.join("Google")
            .join("Chrome")
            .join("User Data")
            .join("Default")
            .join("Bookmarks")
    })
}

fn chrome_bookmarks_bak_path(bookmarks: &Path) -> PathBuf {
    bookmarks
        .parent()
        .map(|p| p.join("Bookmarks.bak"))
        .unwrap_or_else(|| bookmarks.with_extension("bak"))
}

#[derive(Deserialize)]
struct ChromeRoot {
    roots: ChromeRoots,
}

#[derive(Deserialize)]
struct ChromeRoots {
    #[serde(default)]
    bookmark_bar: Option<ChromeNode>,
    #[serde(default)]
    other: Option<ChromeNode>,
    #[serde(default)]
    synced: Option<ChromeNode>,
}

#[derive(Deserialize)]
struct ChromeNode {
    #[serde(rename = "type")]
    node_type: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    children: Vec<ChromeNode>,
}

fn strip_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

/// 统一入口：Chrome JSON / 导出 HTML
pub fn parse_bookmarks_content(content: &str) -> AppResult<Vec<(String, String)>> {
    let content = strip_bom(content.trim());
    if content.is_empty() {
        return Err(AppError::msg(
            "书签文件为空。请完全退出 Chrome 后再导入，或使用 Chrome 书签管理器「导出书签」得到的 .html 文件",
        ));
    }
    let first = content.chars().next().unwrap_or(' ');
    if first == '{' || first == '[' {
        return collect_urls_from_json(content);
    }
    if first == '<' {
        let entries = collect_urls_from_html(content);
        if entries.is_empty() {
            return Err(AppError::msg("HTML 书签中未找到有效链接"));
        }
        return Ok(entries);
    }
    Err(AppError::msg(
        "无法识别书签格式。请使用 Chrome 配置目录中的 Bookmarks 文件，或从 chrome://bookmarks 导出的 HTML",
    ))
}

pub fn collect_urls_from_json(content: &str) -> AppResult<Vec<(String, String)>> {
    let content = strip_bom(content.trim());
    let root: ChromeRoot = serde_json::from_str(content)
        .map_err(|e| AppError::msg(format!("书签 JSON 解析失败: {e}")))?;
    let mut out = Vec::new();
    if let Some(n) = root.roots.bookmark_bar {
        walk_node(&n, &mut out);
    }
    if let Some(n) = root.roots.other {
        walk_node(&n, &mut out);
    }
    if let Some(n) = root.roots.synced {
        walk_node(&n, &mut out);
    }
    if out.is_empty() {
        return Err(AppError::msg("JSON 书签中未找到 http/https 链接"));
    }
    Ok(dedupe_entries(out))
}

fn walk_node(node: &ChromeNode, out: &mut Vec<(String, String)>) {
    if node.node_type.as_deref() == Some("url") {
        if let (Some(name), Some(url)) = (&node.name, &node.url) {
            push_url(out, name, url);
        }
    }
    for child in &node.children {
        walk_node(child, out);
    }
}

fn push_url(out: &mut Vec<(String, String)>, name: &str, url: &str) {
    let url = url.trim();
    if url.is_empty() {
        return;
    }
    let lower = url.to_ascii_lowercase();
    if !lower.starts_with("http://") && !lower.starts_with("https://") {
        return;
    }
    let title = name.trim();
    let title = if title.is_empty() {
        url.to_string()
    } else {
        title.to_string()
    };
    out.push((title.chars().take(64).collect(), url.to_string()));
}

/// Netscape / Chrome 导出的 HTML 书签
pub fn collect_urls_from_html(html: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let lower = html.to_ascii_lowercase();
    let mut i = 0;
    while i < lower.len() {
        if let Some(rel) = lower[i..].find("<a ") {
            let start = i + rel;
            let gt = lower[start..].find('>').map(|p| start + p);
            if let Some(gt) = gt {
                let tag = &html[start..=gt];
                if let Some(url) = extract_href_attr(tag) {
                    let after = gt + 1;
                    let close = lower[after..]
                        .find("</a>")
                        .map(|p| after + p)
                        .unwrap_or_else(|| html.len().min(after + 256));
                    let title = decode_html_text(html[after..close].trim());
                    push_url(&mut out, &title, &url);
                }
                i = gt + 1;
                continue;
            }
        }
        break;
    }
    dedupe_entries(out)
}

fn extract_href_attr(tag: &str) -> Option<String> {
    let lower = tag.to_ascii_lowercase();
    for needle in ["href=\"", "href='", "href = \""] {
        if let Some(pos) = lower.find(needle) {
            let rest = &tag[pos + needle.len()..];
            let quote = needle.chars().last().unwrap_or('"');
            let end = rest.find(quote).unwrap_or(rest.len());
            let url = rest[..end].trim();
            if !url.is_empty() {
                return Some(url.to_string());
            }
        }
    }
    None
}

fn decode_html_text(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}

fn dedupe_entries(entries: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (title, url) in entries {
        let key = url.to_ascii_lowercase();
        if seen.insert(key) {
            out.push((title, url));
        }
    }
    out
}

pub fn import_chrome_into_data(
    data: &mut AppData,
    entries: &[(String, String)],
    group_id: Option<String>,
) -> BookmarkImportResult {
    let mut added = 0u32;
    let mut skipped = 0u32;
    let min_order = data
        .items
        .iter()
        .map(|i| i.order)
        .min()
        .unwrap_or(0);

    let mut order = min_order.saturating_sub(entries.len() as i32);
    let now = Utc::now();

    for (title, url) in entries {
        if item_exists(&data.items, &Some(url.clone()), &None) {
            skipped += 1;
            continue;
        }
        data.items.push(NavItem {
            id: new_id(),
            item_type: ItemType::Web,
            title: title.clone(),
            url: Some(url.clone()),
            path: None,
            order,
            pinned: false,
            group_id: group_id.clone(),
            icon: None,
            open_with: "default".to_string(),
            last_opened_at: None,
            open_count: 0,
            open_history: Vec::new(),
            rdp_username: None,
            rdp_password_enc: None,
            created_at: now,
            updated_at: now,
            invalid: false,
        });
        order += 1;
        added += 1;
    }

    BookmarkImportResult {
        added,
        skipped,
        group_id,
    }
}

/// 读取 Chrome Bookmarks；主文件为空或无效时尝试 Bookmarks.bak
pub fn read_chrome_bookmarks_file(path: &Path) -> AppResult<String> {
    let primary = fs::read_to_string(path)
        .map_err(|e| AppError::msg(format!("无法读取书签文件: {e}")))?;
    let trimmed = strip_bom(primary.trim());
    if !trimmed.is_empty() && (trimmed.starts_with('{') || trimmed.starts_with('<')) {
        return Ok(primary);
    }

    let bak = chrome_bookmarks_bak_path(path);
    if bak.exists() {
        let bak_content = fs::read_to_string(&bak)
            .map_err(|e| AppError::msg(format!("无法读取书签备份: {e}")))?;
        let bak_trim = strip_bom(bak_content.trim());
        if !bak_trim.is_empty() {
            return Ok(bak_content);
        }
    }

    if trimmed.is_empty() {
        return Err(AppError::msg(
            "Bookmarks 文件为空（Chrome 可能正在占用）。请完全退出 Chrome 后重试，或导出 HTML 书签再导入",
        ));
    }
    Ok(primary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_html_anchor() {
        let html = r#"<DT><A HREF="https://www.baidu.com/" ADD_DATE="1">百度</A>"#;
        let v = collect_urls_from_html(html);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1, "https://www.baidu.com/");
    }

    #[test]
    fn strip_bom_json() {
        let json = "\u{feff}{\"roots\":{\"bookmark_bar\":{\"children\":[],\"type\":\"folder\"},\"other\":{\"children\":[],\"type\":\"folder\"},\"synced\":{\"children\":[],\"type\":\"folder\"}}}";
        // minimal won't have urls - just ensure parse doesn't fail at column 1
        let err = parse_bookmarks_content(json).unwrap_err();
        assert!(err.to_string().contains("未找到") || err.to_string().contains("链接"));
    }
}
