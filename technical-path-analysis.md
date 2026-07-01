# WinNav 桌面导航 — 技术路径分析

> 目标产品：**WinNav 桌面导航** — 统一收藏网页链接与本地路径，卡片网格展示，一键打开。  
> **唯一技术栈：Tauri 2 + Rust**（后端/系统能力）+ Web 前端（UI）。

---

## 1. 产品形态与约束

| 维度 | 说明 |
|------|------|
| 产品名称 | WinNav 桌面导航 |
| 平台 | Windows 10/11（V1 主打；Tauri 2 亦支持跨平台扩展） |
| 形态 | 单窗口桌面应用，可固定尺寸或支持最大化 |
| 离线 | 核心功能无需联网；数据本地持久化 |
| 系统集成 | 默认浏览器打开 URL；资源管理器打开本地路径 |
| UI 风格 | 浅色、圆角卡片、Fluent/现代扁平（WebView 渲染） |

**非目标（V1 可不做）**：多用户同步、云备份、插件市场、移动端。

---

## 2. 技术栈（固定）

| 层级 | 选型 | 说明 |
|------|------|------|
| 桌面壳 | **Tauri 2** | 轻量、安全边界清晰、Windows 安装包体积小 |
| 系统与业务逻辑 | **Rust** | 路径检测、持久化、打开外链/文件夹、对话框 |
| 前端 UI | **Vite + React 18 + TypeScript** | 还原参考 UI；搜索过滤放前端 |
| 样式 | **Tailwind CSS** 或 CSS Modules | 卡片网格、圆角、阴影 |
| 状态 | **Zustand**（可选）或 React Context | 标签列表 + 搜索关键词 |
| 序列化 | **serde** / **serde_json** | 读写 `data.json` |
| ID | **uuid**（Rust） | 生成 `NavItem.id` |
| 打包 | **Tauri CLI** + NSIS（Windows） | `tauri build` |

**环境要求**

- Rust stable（`rustup`）
- Node.js 18+（仅用于前端构建）
- Windows：WebView2（Win10/11 通常已自带）
- [Tauri 2 前置依赖](https://v2.tauri.app/start/prerequisites/)（Visual Studio Build Tools、WiX/NSIS 等）

---

## 3. 分阶段实施路径

### 阶段 0：环境验证（0.5–1 天）

```bash
npm create tauri-app@latest
# 选择 React + TypeScript，包管理器按团队习惯
```

- 验证 `tauri dev` 可启动窗口，标题为「WinNav 桌面导航」。
- 实现两个 Rust Command 试跑：`open_url`、`open_path`（中文路径、`D:\`、UNC）。
- 确认 `app.path().app_data_dir()` 可写 `data.json`。

### 阶段 1：MVP（约 1.5–2.5 周）

- 完整 UI：顶栏搜索（含 `Ctrl+F`）、添加条、**默认紧凑卡片网格**（§2.4.1）、导入/导出/清空。
- 卡片：左 32×32 **占位图标** + 单行标题；副文案仅 Tooltip；目标一屏 ≥12 条。
- Rust：`storage`、`path_detector`、`import_export`、对话框。
- 前端：搜索过滤、≥80 条虚拟滚动；调用 Tauri Command。
- Windows 安装包：`tauri build`。

### 阶段 2：体验增强（v0.2～v0.3）

- **v0.2**：删改、右键、复制 + **F-17 识别图标**（`icons/` 缓存、favicon / Shell 图标、`fetch_item_icon`）。
- **v0.3**：分组 Tab、视图密度（紧凑/列表/舒适）、置顶、排序、托盘/热键、暗色（F-16、F-35、F-10、F-12、F-15、F-38、F-40）。

### 阶段 2b：能力与数据（v0.4～v0.7）

- **v0.4**：用户自定义图标（F-41）、拖放、键盘导航（F-19、F-36、F-37）；schema v2 已含 `groups`。
- **v0.5**：指定浏览器、`.lnk`/协议、打开所在文件夹、剪贴板快加、路径失效检测（F-18～F-23、F-39）。
- **v0.6**：自动备份、历史恢复、使用统计、开机自启（F-25、F-26、F-31、F-32）。
- **v0.7**：快速启动面板、加密导出、多配置档、便携模式、修饰键打开（F-24、F-27～F-30）。

### 阶段 2c：系统集成（v0.8）

- 资源管理器右键添加、命令行（F-33、F-34）。
- 完整清单见 [functional-specification.md](./functional-specification.md) §3.1、§10。

### 阶段 3：分发与更新（可选）

- 代码签名（Windows Authenticode）。
- 可选：`tauri-plugin-updater` + 更新源（需自建，可后置）。

---

## 4. 架构（Tauri 2）

```
┌─────────────────────────────────────────────────────────────┐
│              WebView — React (src/)                          │
│  SearchBar │ AddInput │ TagGrid │ Import/Export/Clear        │
│  搜索过滤（内存） │ invoke() 调用 Rust Commands               │
└──────────────────────────┬──────────────────────────────────┘
                           │ Tauri IPC (invoke / events)
┌──────────────────────────▼──────────────────────────────────┐
│              Rust — src-tauri/                                 │
│  commands/   open_item, load_data, save_data, add_item, ...   │
│  storage/    data.json 读写、schema 校验、合并导入            │
│  path/       URL/本地路径识别与规范化、exists 校验            │
│  shell/      open::that(url) / 打开目录                       │
│  dialog/     导入导出文件选择（tauri-plugin-dialog）          │
└──────────────────────────┬──────────────────────────────────┘
                           │
              %APPDATA%\WinNav\data.json
              （Tauri `app_data_dir`，identifier 见 tauri.conf.json）
```

### 4.1 职责划分

| 层 | 职责 |
|----|------|
| **React** | 布局与交互、实时搜索过滤、确认弹窗、错误 Toast、列表展示 |
| **Rust** | 所有文件 IO、路径存在性、URL 规范化、打开系统应用、导入合并逻辑 |
| **Tauri Core** | 窗口生命周期、权限（Capabilities）、打包 |

**原则**：敏感与系统相关逻辑**不放前端**；前端不直接访问 `fs` 或执行 shell。

### 4.2 Rust 模块划分（`src-tauri/src/`）

| 模块 | 文件建议 | 说明 |
|------|----------|------|
| `commands` | `commands/mod.rs` | 对外 `#[tauri::command]` |
| `models` | `models/nav_item.rs` | `NavItem`、`AppData` 与 serde |
| `storage` | `storage.rs` | 加载/保存/备份 `data.json` |
| `path_detect` | `path_detect.rs` | 识别 web/local、规范化、默认 title |
| `icons` | `icons.rs` | F-17：favicon 下载、Windows Shell 图标提取、写入 `icons/` |
| `import_export` | `import_export.rs` | 合并/覆盖策略、校验 version |
| `error` | `error.rs` | 统一 `AppError` → 前端可读字符串 |

### 4.3 安全与权限（Tauri 2 Capabilities）

在 `src-tauri/capabilities/default.json`（或等价配置）中按需声明：

| 能力 | 用途 |
|------|------|
| `core:default` | 基础窗口 |
| `dialog:allow-open` / `dialog:allow-save` | 导入导出选文件 |
| `shell:allow-open` | 打开 URL（需配置 `open` 作用域：`https://**` 等） |
| 自定义 scope | 本地路径仅允许 `open` 用户已保存列表中的 path（Command 内校验） |

- **CSP**：生产构建使用 Tauri 默认 CSP，禁止前端加载任意外部脚本。
- **导入 JSON**：限制文件大小（如 ≤ 2MB）、校验 `items` 数组长度上限（如 2000）。
- **打开本地路径**：Command 内校验 `Path::exists()`，且建议仅打开 `type=local` 且已在数据中的 `path`。

---

## 5. 核心能力实现（Rust）

### 5.1 URL / 本地路径识别

建议在 Rust `path_detect.rs` 实现（前端添加时可 `invoke('parse_input', { text })` 预览，**最终以 Rust 校验为准**）：

```
输入 trim
  ├─ 匹配 ^https?:// 或 ^www\. → 网页（补全 https://）
  ├─ Windows: ^[A-Za-z]:\\ 或 ^\\\\ → 本地
  ├─ file:/// → 转为本地路径（url crate 或手动解析）
  └─ 尝试 Url::parse → 网页；否则 canonicalize + exists → 本地；否则 Err
```

**依赖建议**

- `url` — URL 解析与规范化  
- `std::path::Path` + `std::fs::metadata` — 存在性  
- `dunce`（可选）— 规范化 Windows 路径  

**默认 title**

- **网页**：hostname，去掉 `www.` 前缀。  
- **本地**：`Path::file_name()` 或末级目录名（UTF-8  lossy 处理非 ASCII）。

### 5.2 打开行为

| 类型 | Rust 实现 |
|------|-----------|
| 网页 | `open::that(normalized_url)` 或 `tauri_plugin_shell::ShellExt::open` |
| 本地目录/文件 | `open::that(path)`（Windows 下用系统默认方式打开） |

使用 **`tauri-plugin-shell`** 时须在 `tauri.conf.json` 配置 `shell > open` 的 URL 允许列表；本地路径在自定义 Command 中调用 `open::that`，不暴露任意路径给前端直接调用。

### 5.3 持久化

| 项 | 说明 |
|----|------|
| 目录 | `app.path().app_data_dir()` → 典型为 `%APPDATA%\com.xxx.winnav\` 或配置的 `identifier` |
| 建议子目录 | 统一为应用数据根下的 `WinNav/data.json`（可在启动时 `create_dir_all`） |
| 写入 | 每次 `save_data` 先写临时文件再 `rename`（原子写入） |
| 备份 | 保存前复制 `data.json.bak`（可选） |

`tauri.conf.json` 示例标识：

```json
{
  "productName": "WinNav",
  "identifier": "com.winnav.desktop",
  "version": "0.1.0"
}
```

数据文件内 `"app": "WinNav"`（见 [functional-specification.md](./functional-specification.md)）。

### 5.4 导入 / 导出

- 使用 **`tauri-plugin-dialog`**：`pick_import_file`、`pick_export_file`。
- 导出：Rust 读内存中的 `AppData` → 写入用户选择路径，默认名 `winnav-export-{timestamp}.json`。
- 导入：读文件 → `serde_json::from_str` → 校验 → 合并或覆盖 → `save_data`。

---

## 6. Tauri Commands 契约（与功能规格对齐）

| Command | 参数 | 返回 | 说明 |
|---------|------|------|------|
| `load_data` | — | `AppData` | 启动加载 |
| `save_data` | `AppData` | `()` | 全量保存 |
| `parse_input` | `text: String` | `ParsedInput` | 检测类型、规范化、默认 title（添加前预览） |
| `add_item` | `text: String` | `NavItem` | 解析 + 校验 + 插入 + 保存 |
| `open_item` | `id`, `modifiers?` | `()` | 按 id 打开；可选 ctrl/middle（F-24） |
| `copy_item` | `id` | `()` | F-14 |
| `reveal_in_explorer` | `id` | `()` | F-21 |
| `toggle_pin` | `id` | `NavItem` | F-15 |
| `check_items_health` | — | `string[]` | F-39 |
| `fetch_item_icon` | `id` | `NavItem` | F-17 |
| `set_item_icon` | `id`, `icon` | `NavItem` | F-41 |
| `clear_all` | — | `()` | 清空并保存 |
| `export_data` | — | `Option<String>` | 对话框 + 写文件，返回路径 |
| `import_data` | `mode: String` | `AppData` | `merge` / `replace`，返回最新数据 |
| `path_exists` | `path: String` | `bool` | 添加前校验 |

前端调用示例：

```typescript
import { invoke } from '@tauri-apps/api/core';

const data = await invoke<AppData>('load_data');
await invoke('open_item', { id: item.id });
```

事件（可选）：`storage-error`、`import-done` 通过 `emit` 通知前端 Toast。

---

## 7. 目录结构建议

```
WinNav/
├── package.json
├── vite.config.ts
├── index.html
├── src/                          # React 前端
│   ├── App.tsx
│   ├── components/
│   ├── store/
│   ├── types/
│   └── lib/tauri.ts              # invoke 封装
├── src-tauri/
│   ├── Cargo.toml
│   ├── tauri.conf.json
│   ├── capabilities/
│   │   └── default.json
│   └── src/
│       ├── main.rs
│       ├── lib.rs
│       ├── commands/mod.rs
│       ├── models/
│       ├── storage.rs
│       ├── path_detect.rs
│       └── import_export.rs
├── functional-specification.md
├── technical-path-analysis.md
└── README.md
```

---

## 8. Cargo 依赖清单（MVP）

```toml
[dependencies]
tauri = { version = "2", features = [] }
tauri-plugin-shell = "2"
tauri-plugin-dialog = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
uuid = { version = "1", features = ["v4", "serde"] }
chrono = { version = "0", features = ["serde"] }
url = "2"
open = "5"
thiserror = "1"
```

前端 `package.json`（核心）：

- `@tauri-apps/api`（v2）
- `react`, `react-dom`, `typescript`, `vite`
- `@tauri-apps/plugin-dialog`（若用 JS 侧 dialog，可与 Rust 二选一，**推荐 Rust 侧统一**）

---

## 9. 决策结论

| 问题 | 结论 |
|------|------|
| 技术栈 | **仅 Tauri 2 + Rust + React/TS**，不采用 Electron、WPF、Qt |
| UI 为何仍用 Web | 参考图为现代卡片风；Tauri WebView 足以还原，Rust 负责系统能力 |
| 数据格式 | **JSON 文件**，V1 不用数据库 |
| 数据目录 | Tauri `app_data_dir`，应用名 **WinNav** |
| 预计 MVP 工时 | 熟悉 Rust + 前端：**8–15 个工作日**（含 Tauri 学习与 Windows 打包） |

**下一步**：`npm create tauri-app` 初始化工程 → 实现 `load_data` / `save_data` / `open_item` 闭环 → 再接完整 UI 与导入导出。
