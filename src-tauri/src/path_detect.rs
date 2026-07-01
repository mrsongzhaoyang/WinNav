use std::path::{Path, PathBuf};

use url::Url;

use crate::error::{AppError, AppResult};
use crate::models::{ItemType, ParsedInput};

pub fn parse_input(text: &str) -> AppResult<ParsedInput> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidInput);
    }

    if trimmed.to_lowercase().starts_with("file://") {
        return parse_file_url(trimmed);
    }

    if looks_like_windows_path(trimmed) {
        return parse_local(trimmed);
    }

    if trimmed.ends_with(".lnk") || trimmed.ends_with(".LNK") {
        return parse_local(trimmed);
    }

    if let Some(parsed) = try_parse_remote(trimmed) {
        return Ok(parsed);
    }

    if let Some(parsed) = try_parse_url(trimmed) {
        return Ok(parsed);
    }

    if trimmed.contains("://") {
        return Ok(ParsedInput {
            item_type: ItemType::Web,
            title: default_web_title(trimmed),
            url: Some(trimmed.to_string()),
            path: None,
        });
    }

    if Path::new(trimmed).exists() {
        return parse_local(trimmed);
    }

    if trimmed.contains('.') && !trimmed.contains('\\') && !trimmed.contains('/') {
        let with_https = format!("https://{trimmed}");
        if let Ok(u) = Url::parse(&with_https) {
            if u.host_str().is_some() {
                return Ok(ParsedInput {
                    item_type: ItemType::Web,
                    title: default_web_title(&with_https),
                    url: Some(with_https),
                    path: None,
                });
            }
        }
    }

    Err(AppError::InvalidInput)
}

fn looks_like_windows_path(s: &str) -> bool {
    let bytes = s.as_bytes();
    if bytes.len() >= 3
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
        && bytes[0].is_ascii_alphabetic()
    {
        return true;
    }
    s.starts_with("\\\\")
}

fn try_parse_remote(trimmed: &str) -> Option<ParsedInput> {
    let raw = trimmed
        .trim()
        .trim_start_matches("rdp://")
        .trim_start_matches("RDP://")
        .trim_start_matches("remote://")
        .trim_start_matches("REMOTE://");
    let (host, port_str) = raw.rsplit_once(':')?;
    let port: u16 = port_str.parse().ok()?;
    if port == 0 {
        return None;
    }
    let host = host.trim();
    if host.is_empty() || host.contains('/') || host.contains('\\') {
        return None;
    }
    if !host.contains('.') && !host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    let addr = format!("{host}:{port}");
    Some(ParsedInput {
        item_type: ItemType::Remote,
        title: default_remote_title(host),
        url: Some(addr),
        path: None,
    })
}

fn default_remote_title(host: &str) -> String {
    format!("远程 {host}")
}

fn try_parse_url(trimmed: &str) -> Option<ParsedInput> {
    let candidate = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else if trimmed.starts_with("www.") {
        format!("https://{trimmed}")
    } else {
        return None;
    };

    let u = Url::parse(&candidate).ok()?;
    if u.host_str().is_none() {
        return None;
    }
    Some(ParsedInput {
        item_type: ItemType::Web,
        title: default_web_title(&candidate),
        url: Some(candidate),
        path: None,
    })
}

fn parse_file_url(raw: &str) -> AppResult<ParsedInput> {
    let url = Url::parse(raw).map_err(|_| AppError::InvalidInput)?;
    let path = url
        .to_file_path()
        .map_err(|_| AppError::InvalidInput)?;
    let normalized = normalize_local_path(&path)?;
    Ok(ParsedInput {
        item_type: ItemType::Local,
        title: default_local_title(&normalized),
        url: None,
        path: Some(normalized.to_string_lossy().to_string()),
    })
}

fn parse_local(trimmed: &str) -> AppResult<ParsedInput> {
    let path = PathBuf::from(trimmed.replace('/', "\\"));
    let normalized = normalize_local_path(&path)?;
    if !normalized.exists() {
        return Err(AppError::PathNotFound);
    }
    Ok(ParsedInput {
        item_type: ItemType::Local,
        title: default_local_title(&normalized),
        url: None,
        path: Some(normalized.to_string_lossy().to_string()),
    })
}

pub fn normalize_local_path(path: &Path) -> AppResult<PathBuf> {
    let canonical = dunce::canonicalize(path).map_err(|_| AppError::PathNotFound)?;
    Ok(canonical)
}

pub fn default_web_title(url_str: &str) -> String {
    if let Ok(u) = Url::parse(url_str) {
        if let Some(host) = u.host_str() {
            let h = host.strip_prefix("www.").unwrap_or(host);
            return h.to_string();
        }
    }
    url_str.chars().take(32).collect()
}

pub fn default_local_title(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| path.to_string_lossy().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_www_baidu() {
        let p = parse_input("www.baidu.com").unwrap();
        assert_eq!(p.item_type, ItemType::Web);
        assert_eq!(p.url.as_deref(), Some("https://www.baidu.com"));
    }

    #[test]
    fn parse_https() {
        let p = parse_input("https://chat.deepseek.com").unwrap();
        assert_eq!(p.item_type, ItemType::Web);
    }

    #[test]
    fn parse_rdp_host_port() {
        let p = parse_input("114.132.165.27:3389").unwrap();
        assert_eq!(p.item_type, ItemType::Remote);
        assert_eq!(p.url.as_deref(), Some("114.132.165.27:3389"));
    }

    #[test]
    fn parse_rdp_scheme() {
        let p = parse_input("rdp://114.132.165.27:3389").unwrap();
        assert_eq!(p.item_type, ItemType::Remote);
    }

    #[test]
    fn empty_fails() {
        assert!(parse_input("  ").is_err());
    }
}
