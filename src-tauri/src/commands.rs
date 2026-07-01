use std::fs;
use std::path::Path;

use chrono::Utc;
use tauri::{AppHandle, Emitter, State};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;

use crate::error::AppError;
use crate::icons::{fetch_item_icon, set_custom_icon};
use crate::import_export::{
    item_exists, merge_data, read_import_file, replace_data, validate_import,
};
use crate::models::{
    new_id, record_item_open, sort_items, sort_items_if_mode_changed, sort_items_on_open, AppData,
    Group, NavItem, ParsedInput, Settings,
};
use crate::open_util::{open_item as do_open, reveal_in_explorer};
use crate::path_detect::parse_input;
use crate::state::SharedState;
use crate::state::AppState;
use crate::storage::{delete_backup, list_backups, restore_backup, DataPaths};

fn icon_fetch_snapshot(state: &SharedState, id: &str) -> Option<(DataPaths, NavItem)> {
    state.read(|inner| {
        let item = inner.data.items.iter().find(|i| i.id == id)?.clone();
        Some((inner.paths.clone(), item))
    })
}

fn apply_fetched_icon(state: &SharedState, id: &str, icon: Option<String>) -> Result<(), String> {
    state.with_mut(|inner| {
        if let Some(icon) = icon {
            if let Some(it) = inner.data.items.iter_mut().find(|i| i.id == id) {
                it.icon = Some(icon);
                it.updated_at = Utc::now();
            }
        }
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

fn fetch_icon_async(state: &SharedState, id: &str, app: AppHandle) {
    let state = state.clone();
    let id = id.to_string();
    std::thread::spawn(move || {
        let Some((paths, item)) = icon_fetch_snapshot(&state, &id) else {
            return;
        };
        let icon = fetch_item_icon(&paths, &item, false)
            .ok()
            .flatten();
        let _ = apply_fetched_icon(&state, &id, icon);
        let _ = app.emit("icon-updated", id);
    });
}

/// 启动后顺序补拉缺失图标，避免并行占满网络
pub fn backfill_missing_icons(state: &SharedState, app: AppHandle) {
    let state = state.clone();
    std::thread::spawn(move || {
        let ids = state.read(|inner| {
            inner
                .data
                .items
                .iter()
                .filter(|i| i.icon.is_none())
                .map(|i| i.id.clone())
                .collect::<Vec<_>>()
        });
        for id in ids {
            let Some((paths, item)) = icon_fetch_snapshot(&state, &id) else {
                continue;
            };
            let icon = fetch_item_icon(&paths, &item, false).ok().flatten();
            let _ = apply_fetched_icon(&state, &id, icon);
            let _ = app.emit("icon-updated", id.clone());
        }
    });
}

pub fn add_item_cli(state: &AppState, text: &str) -> Result<NavItem, String> {
    let parsed = parse_input(text).map_err(|e| e.to_string())?;
    state.with_mut(|inner| {
        let min_order = inner
            .data
            .items
            .iter()
            .map(|i| i.order)
            .min()
            .unwrap_or(0)
            .saturating_sub(1);
        let now = Utc::now();
        let item = NavItem {
            id: new_id(),
            item_type: parsed.item_type,
            title: parsed.title,
            url: parsed.url,
            path: parsed.path,
            order: min_order,
            pinned: false,
            group_id: None,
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
        };
        inner.data.items.push(item.clone());
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(item)
    })
}

#[tauri::command]
pub fn load_data(state: State<'_, SharedState>) -> Result<AppData, String> {
    Ok(state.read(|inner| inner.data.clone()))
}

#[tauri::command]
pub fn save_data_cmd(data: AppData, state: State<'_, SharedState>) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.data = data;
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn parse_input_cmd(text: String) -> Result<ParsedInput, String> {
    parse_input(&text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_item(
    text: String,
    force: Option<bool>,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<NavItem, String> {
    let parsed = parse_input(&text).map_err(|e| e.to_string())?;
    let item = state.with_mut(|inner| {
        if !force.unwrap_or(false)
            && item_exists(&inner.data.items, &parsed.url, &parsed.path)
        {
            return Err(AppError::AlreadyExists.to_string());
        }

        let min_order = inner
            .data
            .items
            .iter()
            .map(|i| i.order)
            .min()
            .unwrap_or(0)
            .saturating_sub(1);

        let now = Utc::now();
        let item = NavItem {
            id: new_id(),
            item_type: parsed.item_type.clone(),
            title: parsed.title,
            url: parsed.url,
            path: parsed.path,
            order: min_order,
            pinned: false,
            group_id: None,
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
        };
        inner.data.items.push(item.clone());
        sort_items(&mut inner.data.items, &inner.settings.sort_mode);
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(item)
    })?;

    fetch_icon_async(state.inner(), &item.id, app);
    Ok(item)
}

#[tauri::command]
pub fn open_item(
    id: String,
    modifiers: Option<String>,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let (item, url_or_path, paths) = state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?
            .clone();
        let idx = inner.data.items.iter().position(|i| i.id == id).unwrap();
        record_item_open(&mut inner.data.items[idx]);
        sort_items_on_open(&mut inner.data.items, &inner.settings.sort_mode);
        let paths = inner.paths.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;

        let text = match item.item_type {
            crate::models::ItemType::Web | crate::models::ItemType::Remote => item.url.clone(),
            crate::models::ItemType::Local => item.path.clone(),
        };
        Ok((item, text, paths))
    })?;

    if modifiers.as_deref() == Some("ctrl") {
        if let Some(t) = url_or_path {
            app.clipboard()
                .write_text(t)
                .map_err(|e| e.to_string())?;
        }
        return Ok(());
    }

    do_open(&item, modifiers.as_deref(), Some(&paths)).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_item(id: String, state: State<'_, SharedState>) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.data.items.retain(|i| i.id != id);
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn update_item(id: String, title: String, state: State<'_, SharedState>) -> Result<NavItem, String> {
    state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.title = title.chars().take(64).collect();
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn clear_all(state: State<'_, SharedState>) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.data.items.clear();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn export_data(
    password: Option<String>,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<Option<String>, String> {
    let ts = Utc::now().format("%Y%m%d-%H%M%S");
    let default_name = format!("winnav-export-{ts}.json");
    let path = app
        .dialog()
        .file()
        .set_file_name(&default_name)
        .add_filter("JSON", &["json"])
        .blocking_save_file();

    let Some(file_path) = path else {
        return Ok(None);
    };

    let path_buf = file_path.into_path().map_err(|e| e.to_string())?;
    let json = state.read(|inner| {
        serde_json::to_string_pretty(&inner.data).map_err(|e| e.to_string())
    })?;
    let content = if let Some(pw) = password.filter(|p| !p.is_empty()) {
        crate::crypto::encrypt_json(&json, &pw)?
    } else {
        json
    };
    fs::write(&path_buf, content).map_err(|e| e.to_string())?;
    Ok(Some(path_buf.to_string_lossy().to_string()))
}

#[tauri::command]
pub fn import_data(
    mode: String,
    password: Option<String>,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<AppData, String> {
    let path = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file();

    let Some(file_path) = path else {
        return Err("已取消".to_string());
    };
    let path_buf = file_path.into_path().map_err(|e| e.to_string())?;
    let content = fs::read_to_string(&path_buf).map_err(|e| e.to_string())?;
    let json = if content.trim_start().starts_with('{') {
        content
    } else if let Some(pw) = password {
        crate::crypto::decrypt_json(&content, &pw)?
    } else {
        return Err("导入失败：文件格式无效".to_string());
    };

    let imported = validate_import(&json).map_err(|e| e.to_string())?;

    state.with_mut(|inner| {
        inner.data = if mode == "replace" {
            replace_data(imported)
        } else {
            merge_data(&inner.data, imported)
        };
        sort_items(&mut inner.data.items, &inner.settings.sort_mode);
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(inner.data.clone())
    })
}

#[tauri::command]
pub fn path_exists(path: String) -> Result<bool, String> {
    Ok(Path::new(&path).exists())
}

#[tauri::command]
pub fn copy_item(id: String, app: AppHandle, state: State<'_, SharedState>) -> Result<(), String> {
    let text = state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        match item.item_type {
            crate::models::ItemType::Web | crate::models::ItemType::Remote => item.url.clone(),
            crate::models::ItemType::Local => item.path.clone(),
        }
        .ok_or_else(|| "无内容".to_string())
    })?;
    app.clipboard().write_text(text).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn reveal_in_explorer_cmd(id: String, state: State<'_, SharedState>) -> Result<(), String> {
    let path = state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.path.clone().ok_or_else(|| "仅本地项支持".to_string())
    })?;
    reveal_in_explorer(&path).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_pin(id: String, state: State<'_, SharedState>) -> Result<NavItem, String> {
    state.with_mut(|inner| {
        let idx = inner
            .data
            .items
            .iter()
            .position(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        inner.data.items[idx].pinned = !inner.data.items[idx].pinned;
        inner.data.items[idx].updated_at = Utc::now();
        sort_items(&mut inner.data.items, &inner.settings.sort_mode);
        let cloned = inner.data.items[idx].clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn set_item_group(
    id: String,
    group_id: Option<String>,
    state: State<'_, SharedState>,
) -> Result<NavItem, String> {
    state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.group_id = group_id;
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn check_items_health(state: State<'_, SharedState>) -> Result<Vec<String>, String> {
    state.with_mut(|inner| {
        let mut invalid = Vec::new();
        for item in &mut inner.data.items {
            if item.item_type == crate::models::ItemType::Local {
                if let Some(p) = &item.path {
                    let exists = Path::new(p).exists();
                    item.invalid = !exists;
                    if !exists {
                        invalid.push(item.id.clone());
                    }
                }
            } else {
                item.invalid = false;
            }
        }
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(invalid)
    })
}

#[tauri::command]
pub fn fetch_item_icon_cmd(id: String, state: State<'_, SharedState>) -> Result<NavItem, String> {
    let (paths, item) = icon_fetch_snapshot(state.inner(), &id)
        .ok_or_else(|| "标签不存在".to_string())?;
    let icon = fetch_item_icon(&paths, &item, true).ok().flatten();
    apply_fetched_icon(state.inner(), &id, icon)?;
    state.read(|inner| {
        inner
            .data
            .items
            .iter()
            .find(|i| i.id == id)
            .cloned()
            .ok_or_else(|| "标签不存在".to_string())
    })
}

#[tauri::command]
pub fn set_item_icon(
    id: String,
    icon: String,
    state: State<'_, SharedState>,
) -> Result<NavItem, String> {
    state.with_mut(|inner| {
        let icon_ref = set_custom_icon(&inner.paths, &id, &icon).map_err(|e| e.to_string())?;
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
    })
}

#[tauri::command]
pub fn get_settings(state: State<'_, SharedState>) -> Result<Settings, String> {
    Ok(state.read(|inner| inner.settings.clone()))
}

#[tauri::command]
pub async fn save_settings_cmd(
    settings: Settings,
    app: AppHandle,
    state: State<'_, SharedState>,
) -> Result<(), String> {
    let widget = settings.widget_mode;
    state.with_mut(|inner| {
        let old_sort = inner.settings.sort_mode.clone();
        inner.settings = settings.clone();
        sort_items_if_mode_changed(
            &mut inner.data.items,
            &old_sort,
            &inner.settings.sort_mode,
        );
        crate::storage::save_settings(&inner.paths, &inner.settings).map_err(|e| e.to_string())?;
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })?;
    crate::v2_commands::apply_widget_window(&app, widget)
}

#[tauri::command]
pub fn list_backups_cmd(state: State<'_, SharedState>) -> Result<Vec<crate::models::BackupInfo>, String> {
    let paths = state.read(|inner| inner.paths.clone());
    list_backups(&paths).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn delete_backup_cmd(filename: String, state: State<'_, SharedState>) -> Result<(), String> {
    let paths = state.read(|inner| inner.paths.clone());
    delete_backup(&paths, &filename).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn restore_backup_cmd(
    filename: String,
    state: State<'_, SharedState>,
) -> Result<AppData, String> {
    state.with_mut(|inner| {
        let data = restore_backup(&inner.paths, &filename).map_err(|e| e.to_string())?;
        inner.data = data.clone();
        Ok(data)
    })
}

#[tauri::command]
pub fn switch_profile(profile: String, state: State<'_, SharedState>) -> Result<AppData, String> {
    state.with_mut(|inner| {
        let portable = inner.settings.portable;
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        let paths = DataPaths::resolve(portable, &profile).map_err(|e| e.to_string())?;
        paths.ensure_dirs().map_err(|e| e.to_string())?;
        let data = crate::storage::load_data(&paths);
        inner.settings.profile = profile;
        inner.paths = paths;
        inner.data = data.clone();
        crate::storage::save_settings(&inner.paths, &inner.settings).map_err(|e| e.to_string())?;
        Ok(data)
    })
}

#[tauri::command]
pub fn add_group(name: String, state: State<'_, SharedState>) -> Result<Group, String> {
    state.with_mut(|inner| {
        let order = inner.data.groups.len() as i32;
        let group = Group {
            id: new_id(),
            name: name.chars().take(32).collect(),
            order,
            collapsed: false,
        };
        inner.data.groups.push(group.clone());
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(group)
    })
}

#[tauri::command]
pub fn rename_group(id: String, name: String, state: State<'_, SharedState>) -> Result<Group, String> {
    state.with_mut(|inner| {
        let group = inner
            .data
            .groups
            .iter_mut()
            .find(|g| g.id == id)
            .ok_or_else(|| "分组不存在".to_string())?;
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return Err("分组名称不能为空".to_string());
        }
        group.name = trimmed.chars().take(32).collect();
        let cloned = group.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn remove_group(id: String, state: State<'_, SharedState>) -> Result<(), String> {
    state.with_mut(|inner| {
        inner.data.groups.retain(|g| g.id != id);
        for item in &mut inner.data.items {
            if item.group_id.as_deref() == Some(id.as_str()) {
                item.group_id = None;
            }
        }
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn add_from_clipboard(_state: State<'_, SharedState>) -> Result<NavItem, String> {
    // Called from frontend with text after reading clipboard
    Err("请使用 add_item".to_string())
}

#[tauri::command]
pub fn get_icon_path(icon: String, state: State<'_, SharedState>) -> Result<Option<String>, String> {
    let paths = state.read(|inner| inner.paths.clone());
    Ok(crate::icons::icon_url(&paths, &icon))
}

/// 返回 data URL 或 emoji 文本，供 WebView 直接显示图标
#[tauri::command]
pub fn get_icon_display(icon: String, state: State<'_, SharedState>) -> Result<Option<String>, String> {
    let paths = state.read(|inner| inner.paths.clone());
    if icon.ends_with(".emoji") {
        return Ok(crate::icons::read_emoji(&paths, &icon));
    }
    let path = paths.icons_dir.join(&icon);
    if !path.exists() {
        return Ok(None);
    }
    let bytes = fs::read(&path).map_err(|e| e.to_string())?;
    let b64 = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        &bytes,
    );
    Ok(Some(format!("data:image/png;base64,{b64}")))
}

#[tauri::command]
pub fn set_open_with(id: String, open_with: String, state: State<'_, SharedState>) -> Result<NavItem, String> {
    state.with_mut(|inner| {
        let item = inner
            .data
            .items
            .iter_mut()
            .find(|i| i.id == id)
            .ok_or_else(|| "标签不存在".to_string())?;
        item.open_with = open_with;
        item.updated_at = Utc::now();
        let cloned = item.clone();
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(cloned)
    })
}

#[tauri::command]
pub fn read_import_file_cmd(path: String, state: State<'_, SharedState>) -> Result<AppData, String> {
    let imported = read_import_file(Path::new(&path)).map_err(|e| e.to_string())?;
    state.with_mut(|inner| {
        inner.data = merge_data(&inner.data, imported);
        crate::storage::save_data(&inner.paths, &inner.data).map_err(|e| e.to_string())?;
        Ok(inner.data.clone())
    })
}
