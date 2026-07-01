use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ItemType {
    Web,
    Local,
    Remote,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NavItem {
    pub id: String,
    #[serde(rename = "type")]
    pub item_type: ItemType,
    pub title: String,
    pub url: Option<String>,
    pub path: Option<String>,
    pub order: i32,
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub group_id: Option<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default = "default_open_with")]
    pub open_with: String,
    #[serde(default)]
    pub last_opened_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub open_count: u32,
    /// 按日打开次数（YYYY-MM-DD → count），用于热力图
    #[serde(default)]
    pub open_history: Vec<OpenDayStat>,
    #[serde(default)]
    pub rdp_username: Option<String>,
    #[serde(default)]
    pub rdp_password_enc: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    #[serde(default)]
    pub invalid: bool,
}

fn default_open_with() -> String {
    "default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenDayStat {
    pub date: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub title: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    pub order: i32,
    #[serde(default)]
    pub collapsed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppData {
    pub version: u32,
    pub app: String,
    #[serde(default = "default_profile")]
    pub profile: String,
    #[serde(default)]
    pub groups: Vec<Group>,
    #[serde(default)]
    pub items: Vec<NavItem>,
    #[serde(default)]
    pub notes: Vec<Note>,
}

fn default_profile() -> String {
    "default".to_string()
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            version: 3,
            app: "WinNav".to_string(),
            profile: "default".to_string(),
            groups: Vec::new(),
            items: Vec::new(),
            notes: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParsedInput {
    #[serde(rename = "type")]
    pub item_type: ItemType,
    pub title: String,
    pub url: Option<String>,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_view_mode")]
    pub view_mode: String,
    #[serde(default = "default_sort_mode")]
    pub sort_mode: String,
    #[serde(default)]
    pub autostart: bool,
    #[serde(default = "default_hotkey")]
    pub hotkey: String,
    #[serde(default = "default_launcher_hotkey")]
    pub launcher_hotkey: String,
    #[serde(default)]
    pub backup_dir: Option<String>,
    #[serde(default)]
    pub portable: bool,
    #[serde(default = "default_profile")]
    pub profile: String,
    /// 桌面小窗：置顶 + 紧凑尺寸
    #[serde(default)]
    pub widget_mode: bool,
}

fn default_theme() -> String {
    "dark".to_string()
}
fn default_view_mode() -> String {
    "tile".to_string()
}
fn default_sort_mode() -> String {
    "manual".to_string()
}
fn default_hotkey() -> String {
    "Ctrl+Shift+W".to_string()
}
fn default_launcher_hotkey() -> String {
    "Alt+Space".to_string()
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            view_mode: default_view_mode(),
            sort_mode: default_sort_mode(),
            autostart: false,
            hotkey: default_hotkey(),
            launcher_hotkey: default_launcher_hotkey(),
            backup_dir: None,
            portable: false,
            profile: default_profile(),
            widget_mode: false,
        }
    }
}

/// 记录一次打开（总计 + 按日）
pub fn record_item_open(item: &mut NavItem) {
    item.open_count = item.open_count.saturating_add(1);
    let now = Utc::now();
    item.last_opened_at = Some(now);
    item.updated_at = now;
    let today = now.format("%Y-%m-%d").to_string();
    if let Some(day) = item.open_history.iter_mut().find(|d| d.date == today) {
        day.count = day.count.saturating_add(1);
    } else {
        item.open_history.push(OpenDayStat {
            date: today,
            count: 1,
        });
    }
    item.open_history.sort_by(|a, b| a.date.cmp(&b.date));
    if item.open_history.len() > 400 {
        let drop_n = item.open_history.len() - 365;
        item.open_history.drain(0..drop_n);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageItemBrief {
    pub id: String,
    pub title: String,
    pub item_type: ItemType,
    pub open_count: u32,
    pub last_opened_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HeatmapDay {
    pub date: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsageStats {
    pub total_opens: u64,
    pub top_items: Vec<UsageItemBrief>,
    pub unused_items: Vec<UsageItemBrief>,
    pub heatmap: Vec<HeatmapDay>,
}

pub fn compute_usage_stats(items: &[NavItem]) -> UsageStats {
    let total_opens: u64 = items.iter().map(|i| i.open_count as u64).sum();
    let mut ranked: Vec<&NavItem> = items.iter().collect();
    ranked.sort_by(|a, b| b.open_count.cmp(&a.open_count));
    let top_items: Vec<UsageItemBrief> = ranked
        .iter()
        .take(15)
        .map(|i| UsageItemBrief {
            id: i.id.clone(),
            title: i.title.clone(),
            item_type: i.item_type.clone(),
            open_count: i.open_count,
            last_opened_at: i.last_opened_at,
        })
        .collect();
    let unused_items: Vec<UsageItemBrief> = items
        .iter()
        .filter(|i| i.open_count == 0)
        .take(30)
        .map(|i| UsageItemBrief {
            id: i.id.clone(),
            title: i.title.clone(),
            item_type: i.item_type.clone(),
            open_count: 0,
            last_opened_at: i.last_opened_at,
        })
        .collect();
    let mut heatmap_map: std::collections::HashMap<String, u32> = std::collections::HashMap::new();
    for item in items {
        for day in &item.open_history {
            *heatmap_map.entry(day.date.clone()).or_insert(0) += day.count;
        }
    }
    let mut heatmap: Vec<HeatmapDay> = heatmap_map
        .into_iter()
        .map(|(date, count)| HeatmapDay { date, count })
        .collect();
    heatmap.sort_by(|a, b| a.date.cmp(&b.date));
    if heatmap.len() > 365 {
        heatmap = heatmap.split_off(heatmap.len() - 365);
    }
    UsageStats {
        total_opens,
        top_items,
        unused_items,
        heatmap,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupInfo {
    pub filename: String,
    pub created_at: String,
    pub size: u64,
}

impl NavItem {
    pub fn key(&self) -> Option<String> {
        match self.item_type {
            ItemType::Web | ItemType::Remote => self.url.clone(),
            ItemType::Local => self.path.clone(),
        }
    }
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

/// 打开标签时：仅「最近使用 / 打开次数」会改变相对顺序
pub fn sort_items_on_open(items: &mut [NavItem], mode: &str) {
    if matches!(mode, "recent" | "count") {
        sort_items(items, mode);
    }
}

/// 保存设置时：仅排序方式变更才重排
pub fn sort_items_if_mode_changed(items: &mut [NavItem], old_mode: &str, new_mode: &str) {
    if old_mode != new_mode {
        sort_items(items, new_mode);
    }
}

pub fn sort_items(items: &mut [NavItem], mode: &str) {
    match mode {
        "name" => {
            items.sort_by(|a, b| {
                let pa = a.pinned;
                let pb = b.pinned;
                pb.cmp(&pa).then(a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            });
        }
        "recent" => {
            items.sort_by(|a, b| {
                let pa = a.pinned;
                let pb = b.pinned;
                pb.cmp(&pa).then_with(|| {
                    let ta = a.last_opened_at.unwrap_or(a.created_at);
                    let tb = b.last_opened_at.unwrap_or(b.created_at);
                    tb.cmp(&ta)
                })
            });
        }
        "count" => {
            items.sort_by(|a, b| {
                let pa = a.pinned;
                let pb = b.pinned;
                pb.cmp(&pa)
                    .then(b.open_count.cmp(&a.open_count))
                    .then(a.order.cmp(&b.order))
            });
        }
        _ => {
            items.sort_by(|a, b| {
                let pa = a.pinned;
                let pb = b.pinned;
                pb.cmp(&pa).then(a.order.cmp(&b.order))
            });
        }
    }
}
