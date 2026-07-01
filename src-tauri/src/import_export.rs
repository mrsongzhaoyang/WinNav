use std::fs;
use std::path::Path;

use crate::error::{AppError, AppResult};
use crate::models::{AppData, NavItem};

const MAX_IMPORT_BYTES: u64 = 2 * 1024 * 1024;
const MAX_ITEMS: usize = 2000;

pub fn validate_import(content: &str) -> AppResult<AppData> {
    if content.len() as u64 > MAX_IMPORT_BYTES {
        return Err(AppError::msg("导入文件过大"));
    }
    let data: AppData = serde_json::from_str(content).map_err(|_| AppError::InvalidImport)?;
    if data.app != "WinNav" && !data.app.is_empty() {
        return Err(AppError::InvalidImport);
    }
    if data.items.len() > MAX_ITEMS {
        return Err(AppError::msg("标签数量超过上限"));
    }
    Ok(data)
}

pub fn merge_data(current: &AppData, imported: AppData) -> AppData {
    let mut result = current.clone();
    let existing_keys: std::collections::HashSet<String> = result
        .items
        .iter()
        .filter_map(|i| i.key())
        .collect();

    for mut item in imported.items {
        if let Some(key) = item.key() {
            if existing_keys.contains(&key) {
                continue;
            }
        }
        item.order = result.items.len() as i32;
        result.items.push(item);
    }

    for g in imported.groups {
        if !result.groups.iter().any(|x| x.id == g.id) {
            result.groups.push(g);
        }
    }
    result
}

pub fn replace_data(imported: AppData) -> AppData {
    let mut data = imported;
    if data.app.is_empty() {
        data.app = "WinNav".to_string();
    }
    data.version = 3;
    data
}

pub fn read_import_file(path: &Path) -> AppResult<AppData> {
    let content = fs::read_to_string(path).map_err(|e| AppError::msg(e.to_string()))?;
    validate_import(&content)
}

pub fn write_export_file(path: &Path, data: &AppData) -> AppResult<()> {
    let json = serde_json::to_string_pretty(data).map_err(|e| AppError::msg(e.to_string()))?;
    fs::write(path, json).map_err(|e| AppError::msg(e.to_string()))?;
    Ok(())
}

pub fn item_exists(items: &[NavItem], parsed_url: &Option<String>, parsed_path: &Option<String>) -> bool {
    items.iter().any(|i| {
        if let Some(u) = parsed_url {
            if i.url.as_ref() == Some(u) {
                return true;
            }
        }
        if let Some(p) = parsed_path {
            if i.path.as_ref() == Some(p) {
                return true;
            }
        }
        false
    })
}
