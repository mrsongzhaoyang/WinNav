use std::fs;
use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{AppError, AppResult};
use crate::models::{AppData, BackupInfo, Group, ItemType, NavItem, Settings};
use crate::models::new_id;
use crate::path_detect::parse_input;

#[derive(Clone)]
pub struct DataPaths {
    pub root: PathBuf,
    pub data_file: PathBuf,
    pub settings_file: PathBuf,
    pub icons_dir: PathBuf,
    pub backups_dir: PathBuf,
}

impl DataPaths {
    pub fn resolve(portable: bool, profile: &str) -> AppResult<Self> {
        let root = if portable {
            std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                .unwrap_or_else(|| PathBuf::from("."))
        } else {
            dirs::data_dir()
                .map(|d| d.join("com.winnav.desktop"))
                .ok_or_else(|| AppError::msg("无法确定应用数据目录"))?
        };

        fs::create_dir_all(&root).map_err(|e| AppError::msg(e.to_string()))?;

        let data_file = if profile == "default" {
            root.join("data.json")
        } else {
            root.join(format!("data-{profile}.json"))
        };

        Ok(Self {
            icons_dir: root.join("icons"),
            backups_dir: root.join("backups"),
            settings_file: root.join("settings.json"),
            data_file,
            root,
        })
    }

    pub fn ensure_dirs(&self) -> AppResult<()> {
        fs::create_dir_all(&self.icons_dir).map_err(|e| AppError::msg(e.to_string()))?;
        fs::create_dir_all(&self.backups_dir).map_err(|e| AppError::msg(e.to_string()))?;
        Ok(())
    }
}

pub fn load_settings(paths: &DataPaths) -> Settings {
    if paths.settings_file.exists() {
        if let Ok(content) = fs::read_to_string(&paths.settings_file) {
            if let Ok(s) = serde_json::from_str::<Settings>(&content) {
                return s;
            }
        }
    }
    Settings::default()
}

pub fn save_settings(paths: &DataPaths, settings: &Settings) -> AppResult<()> {
    let tmp = paths.settings_file.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(settings).map_err(|e| AppError::msg(e.to_string()))?;
    fs::write(&tmp, json).map_err(|e| AppError::msg(e.to_string()))?;
    fs::rename(&tmp, &paths.settings_file).map_err(|e| AppError::msg(e.to_string()))?;
    Ok(())
}

pub fn load_data(paths: &DataPaths) -> AppData {
    if !paths.data_file.exists() {
        if let Ok(data) = default_seed_data() {
            let _ = save_data(paths, &data);
            return data;
        }
        return AppData::default();
    }
    if let Ok(data) = try_load(&paths.data_file) {
        return data;
    }
    let bak = paths.data_file.with_extension("json.bak");
    if bak.exists() {
        if let Ok(data) = try_load(&bak) {
            return data;
        }
    }
    AppData::default()
}

/// 首次安装：三个默认分组 + 网页示例
pub fn default_seed_data() -> AppResult<AppData> {
    let now = Utc::now();
    let g_remote = new_id();
    let g_web = new_id();
    let g_soft = new_id();

    let groups = vec![
        Group {
            id: g_remote.clone(),
            name: "远程电脑".to_string(),
            order: 0,
            collapsed: false,
        },
        Group {
            id: g_web.clone(),
            name: "网页".to_string(),
            order: 1,
            collapsed: false,
        },
        Group {
            id: g_soft.clone(),
            name: "软件".to_string(),
            order: 2,
            collapsed: false,
        },
    ];

    let mut items = Vec::new();
    let seeds: [(&str, &str); 2] = [
        ("https://www.baidu.com", "百度"),
        ("https://www.doubao.com", "豆包"),
    ];
    for (i, (url, title)) in seeds.iter().enumerate() {
        let parsed = parse_input(url)?;
        items.push(NavItem {
            id: new_id(),
            item_type: ItemType::Web,
            title: title.to_string(),
            url: parsed.url,
            path: None,
            order: i as i32,
            pinned: false,
            group_id: Some(g_web.clone()),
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
    }

    Ok(AppData {
        version: 3,
        app: "WinNav".to_string(),
        profile: "default".to_string(),
        groups,
        items,
        notes: Vec::new(),
    })
}

fn try_load(path: &Path) -> AppResult<AppData> {
    let content = fs::read_to_string(path).map_err(|e| AppError::msg(e.to_string()))?;
    let mut data: AppData = serde_json::from_str(&content).map_err(|e| AppError::msg(e.to_string()))?;
    if data.app.is_empty() {
        data.app = "WinNav".to_string();
    }
    if data.version < 2 {
        data.version = 2;
    }
    for item in &mut data.items {
        if item.open_with.is_empty() {
            item.open_with = "default".to_string();
        }
    }
    Ok(data)
}

pub fn save_data(paths: &DataPaths, data: &AppData) -> AppResult<()> {
    paths.ensure_dirs()?;
    if paths.data_file.exists() {
        let bak = paths.data_file.with_extension("json.bak");
        let _ = fs::copy(&paths.data_file, &bak);
    }
    let tmp = paths.data_file.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(data).map_err(|e| AppError::msg(e.to_string()))?;
    fs::write(&tmp, &json).map_err(|e| AppError::msg(e.to_string()))?;
    fs::rename(&tmp, &paths.data_file).map_err(|e| AppError::msg(e.to_string()))?;
    rotate_backups(paths, &json)?;
    Ok(())
}

fn rotate_backups(paths: &DataPaths, json: &str) -> AppResult<()> {
    let ts = Utc::now().format("%Y%m%d-%H%M%S");
    let name = format!("data-{ts}.json");
    let dest = paths.backups_dir.join(&name);
    fs::write(&dest, json).map_err(|e| AppError::msg(e.to_string()))?;
    let mut entries: Vec<_> = fs::read_dir(&paths.backups_dir)
        .map_err(|e| AppError::msg(e.to_string()))?
        .filter_map(|e| e.ok())
        .filter(|e| {
            e.path()
                .extension()
                .map(|x| x == "json")
                .unwrap_or(false)
        })
        .collect();
    entries.sort_by_key(|e| e.file_name());
    while entries.len() > 10 {
        if let Some(old) = entries.first() {
            let _ = fs::remove_file(old.path());
        }
        entries.remove(0);
    }
    Ok(())
}

pub fn list_backups(paths: &DataPaths) -> AppResult<Vec<BackupInfo>> {
    paths.ensure_dirs()?;
    let mut list = Vec::new();
    if let Ok(rd) = fs::read_dir(&paths.backups_dir) {
        for entry in rd.filter_map(|e| e.ok()) {
            let path = entry.path();
            if path.extension().map(|e| e == "json").unwrap_or(false) {
                let meta = fs::metadata(&path).ok();
                list.push(BackupInfo {
                    filename: entry.file_name().to_string_lossy().to_string(),
                    created_at: entry
                        .metadata()
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .map(|t| {
                            format!(
                                "{:?}",
                                chrono::DateTime::<Utc>::from(t)
                            )
                        })
                        .unwrap_or_default(),
                    size: meta.map(|m| m.len()).unwrap_or(0),
                });
            }
        }
    }
    list.sort_by(|a, b| b.filename.cmp(&a.filename));
    Ok(list)
}

pub fn delete_backup(paths: &DataPaths, filename: &str) -> AppResult<()> {
    let path = paths.backups_dir.join(filename);
    if !path.exists() {
        return Err(AppError::msg("备份文件不存在"));
    }
    // 防止路径穿越
    if !path.starts_with(&paths.backups_dir) {
        return Err(AppError::msg("非法路径"));
    }
    fs::remove_file(&path).map_err(|e| AppError::msg(e.to_string()))?;
    Ok(())
}

pub fn restore_backup(paths: &DataPaths, filename: &str) -> AppResult<AppData> {
    let path = paths.backups_dir.join(filename);
    if !path.exists() {
        return Err(AppError::msg("备份文件不存在"));
    }
    let data = try_load(&path)?;
    save_data(paths, &data)?;
    Ok(data)
}

pub fn icon_path(paths: &DataPaths, item_id: &str) -> PathBuf {
    paths.icons_dir.join(format!("{item_id}.png"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::AppData;
    use tempfile::tempdir;

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempdir().unwrap();
        let paths = DataPaths {
            root: dir.path().to_path_buf(),
            data_file: dir.path().join("data.json"),
            settings_file: dir.path().join("settings.json"),
            icons_dir: dir.path().join("icons"),
            backups_dir: dir.path().join("backups"),
        };
        paths.ensure_dirs().unwrap();
        let mut data = AppData::default();
        data.items.push(crate::models::NavItem {
            id: "test".into(),
            item_type: crate::models::ItemType::Web,
            title: "test".into(),
            url: Some("https://example.com".into()),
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
        });
        save_data(&paths, &data).unwrap();
        let loaded = load_data(&paths);
        assert_eq!(loaded.items.len(), 1);
    }
}
