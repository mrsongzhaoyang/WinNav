# WinNav 桌面导航 v1.0.0

桌面快捷导航工具：统一管理**网页链接**与**本地路径**，紧凑卡片 + 站点图标，搜索 / 分组 / 置顶，一键打开。

## 功能概览（已实现）

| 类别 | 功能 |
|------|------|
| 核心 | 添加 / 打开 / 搜索 / 本地 JSON 持久化 / 导入导出 / 清空 |
| 管理 | 删除、重命名、重复检测、右键菜单、复制、置顶 |
| 浏览 | 紧凑 / 列表 / 舒适视图、分组 Tab、暗色主题 |
| 图标 | 网页 favicon、本地彩色字母图标、emoji 自定义 |
| 系统 | 托盘、Ctrl+Shift+W 显示窗口、路径失效检测、备份恢复 |
| 高级 | 多配置档、加密导出、指定浏览器、在资源管理器中显示 |

## 环境要求

- **Node.js** 18+
- **Rust** stable（`cargo` 在 PATH 中）
- **Visual Studio Build Tools**（含 **「使用 C++ 的桌面开发」**，提供 `link.exe`）
- **WebView2**（Win10/11 通常已自带）
- Windows 10/11

> **注意**：只装 VS Code **不够**，必须装 **Visual Studio Build Tools** 或完整 Visual Studio 的 C++ 组件。

### 1. 安装 Rust

```powershell
# 下载并安装：https://rustup.rs/
rustup default stable
# 安装后重开终端，确认：
cargo --version
```

### 2. 安装 C++ 构建工具（解决 `link.exe not found`）

任选其一：

**方式 A（推荐）**：打开 https://visualstudio.microsoft.com/zh-hans/visual-cpp-build-tools/  
勾选 **「使用 C++ 的桌面开发」** → 安装。

**方式 B**：以管理员运行项目脚本：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install-vs-buildtools.ps1
```

安装完成后 **重新打开 PowerShell**，再执行 `npm run tauri:dev`。

## 快速开始

```powershell
cd d:\traexmgl\WinNav

# 首次：生成应用图标
npm run icons

# 安装依赖
npm install

# 开发运行（脚本会自动配置 cargo + MSVC 环境）
npm run tauri:dev

# 若提示 cargo not found，先执行一次（然后重开终端）：
powershell -ExecutionPolicy Bypass -File scripts\setup-path.ps1

# 仅前端（浏览器调试 UI，无 Rust 命令）
npm run dev
```

## 构建安装包

```powershell
npm run tauri:build
```

产物位于 `src-tauri\target\release\bundle\`（`.msi` / `.exe`）。

## 便携版（U 盘 / 解压即用）

```powershell
# 需先完成 tauri:build

# 基础包（约 20MB，对方电脑需已装 WebView2）
npm run pack:portable

# 完整包（约 210MB，自带 WebView2，发给没装运行时的用户）
npm run pack:portable:full
```

生成目录：`release-portable\WinNav-v1.0.0-x64-portable\`，并自动打 zip。

### WebView2 一起打包

| 方式 | 命令 | 体积 | 对方电脑 |
|------|------|------|----------|
| 离线安装包（推荐） | `pack:portable:full` | +约 190MB | 首次用 `Start-WinNav.bat` 会自动静默安装 |
| 固定版运行时 | 见下方 | +约 180MB 解压后 | 无需安装，解压即用 |

完整包内 `redist\MicrosoftEdgeWebView2RuntimeInstallerX64.exe` 为微软官方离线安装包；启动脚本会检测是否已安装，未安装则自动执行 `/silent /install`。

若希望**完全不安装、纯绿色**，从 [WebView2 下载页](https://developer.microsoft.com/microsoft-edge/webview2/) 下载 **Fixed Version x64 .cab**，然后：

```powershell
.\scripts\fetch-webview2.ps1 -Mode fixed -CabPath "D:\Downloads\Microsoft.WebView2.FixedVersionRuntime.*.x64.cab"
npm run pack:portable:full
```

会将 `WebView2Runtime\` 固定版运行时打进便携包（程序启动时自动使用）。

安装包（`.exe` / `.msi`）已配置 `embedBootstrapper`，安装时会附带 WebView2 引导程序。

### 目录结构

```
WinNav-v1.0.0-x64-portable/
├── WinNav.exe
├── Start-WinNav.bat        # 推荐：检测/安装 WebView2 后启动
├── WinNav-portable.cmd
├── README-portable.txt
├── settings.json
├── icons/
├── backups/
├── WebView2Runtime/        # 可选：固定版运行时（pack:full + 已 fetch fixed）
├── redist/                 # 可选：WebView2 离线安装包（pack:portable:full）
│   └── MicrosoftEdgeWebView2RuntimeInstallerX64.exe
└── data.json               # 首次运行后生成
```

数据与配置均在**本文件夹内**，可复制整个文件夹到 U 盘或其它电脑。

## 测试

```powershell
# 前端单元测试
npm test

# Rust 单元测试（需已安装 cargo）
npm run test:rust
```

## 数据位置

| 模式 | 路径 |
|------|------|
| 默认 | `%APPDATA%\com.winnav.desktop\data.json` |
| 便携 | 可执行文件同目录（设置中开启便携模式后重启） |
| 多配置档 | `data-work.json` / `data-personal.json` 等 |

图标缓存：`icons\{id}.png`

## 命令行

```powershell
# 静默添加一条（需先构建 release）
.\winnav.exe add https://chat.deepseek.com
.\winnav.exe add "D:\软件"
```

## 文档

| 文档 | 说明 |
|------|------|
| [functional-specification.md](./functional-specification.md) | 功能规格 F-01～F-41 |
| [technical-path-analysis.md](./technical-path-analysis.md) | 技术架构与模块 |

## 项目结构

```
WinNav/
├── src/                 # React 前端
├── src-tauri/           # Rust + Tauri 2
├── scripts/             # 图标生成等脚本
├── dist/                # 前端构建输出
└── package.json
```

## 快捷键

| 快捷键 | 作用 |
|--------|------|
| Ctrl+F | 聚焦搜索 |
| Ctrl+Shift+W | 显示/聚焦主窗口（全局） |
| Esc | 清空搜索 |
| ↑↓←→ | 键盘选择卡片 |
| Enter | 打开选中项 |
| Delete | 删除选中项 |
