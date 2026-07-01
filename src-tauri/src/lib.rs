mod bookmarks;
mod commands;
mod crypto;
mod error;
mod icons;
mod import_export;
mod models;
mod open_util;
mod path_detect;
mod secrets;
mod state;
mod storage;
mod v2_commands;

use std::sync::Arc;

use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, RunEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use state::AppState;

fn portable_from_args() -> bool {
    std::env::args().any(|a| a == "--portable")
        || std::env::var("WINNAV_PORTABLE").ok().as_deref() == Some("1")
}

/// 便携目录内的 WebView2 固定版运行时（与 exe 同级的 WebView2Runtime 文件夹）
#[cfg(windows)]
fn setup_bundled_webview2() {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let Some(dir) = exe.parent() else {
        return;
    };
    let runtime = dir.join("WebView2Runtime");
    if runtime.join("msedgewebview2.exe").exists() {
        std::env::set_var("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER", &runtime);
    }
}

pub fn run() {
    #[cfg(windows)]
    setup_bundled_webview2();

    let portable = portable_from_args();
    let profile = std::env::var("WINNAV_PROFILE").unwrap_or_else(|_| "default".to_string());

    // CLI: winnav add "url"
    let args: Vec<String> = std::env::args().collect();
    if args.len() >= 3 && args[1] == "add" {
        if let Ok(state) = AppState::new(portable, &profile) {
            let text = args[2..].join(" ");
            let _ = commands::add_item_cli(&state, &text);
        }
        return;
    }

    let app_state = Arc::new(
        AppState::new(portable, &profile).expect("failed to init app state"),
    );

    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .manage(app_state)
        .setup(|app| {
            setup_tray(app)?;
            setup_shortcuts(app)?;
            setup_window_chrome(app)?;
            let state = app.state::<state::SharedState>();
            if let Err(e) = v2_commands::apply_widget_mode_from_settings(app.handle().clone(), state.inner()) {
                eprintln!("widget mode: {e}");
            }
            commands::backfill_missing_icons(state.inner(), app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::load_data,
            commands::save_data_cmd,
            commands::parse_input_cmd,
            commands::add_item,
            commands::open_item,
            commands::remove_item,
            commands::update_item,
            commands::clear_all,
            commands::export_data,
            commands::import_data,
            commands::path_exists,
            commands::copy_item,
            commands::reveal_in_explorer_cmd,
            commands::toggle_pin,
            commands::set_item_group,
            commands::check_items_health,
            commands::fetch_item_icon_cmd,
            commands::set_item_icon,
            commands::get_settings,
            commands::save_settings_cmd,
            commands::list_backups_cmd,
            commands::delete_backup_cmd,
            commands::restore_backup_cmd,
            commands::switch_profile,
            commands::add_group,
            commands::rename_group,
            commands::remove_group,
            commands::get_icon_path,
            commands::get_icon_display,
            commands::set_open_with,
            v2_commands::batch_remove_items,
            v2_commands::batch_set_group,
            v2_commands::batch_set_icon,
            v2_commands::update_remote_item,
            v2_commands::import_chrome_bookmarks,
            v2_commands::pick_icon_file,
            v2_commands::import_icon_from_clipboard_cmd,
            v2_commands::get_usage_stats,
            v2_commands::save_notes,
            v2_commands::apply_widget_mode,
        ])
        .build(tauri::generate_context!())
        .expect("error building tauri application")
        .run(|app, event| {
            if let RunEvent::ExitRequested { api, .. } = event {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.hide();
                    api.prevent_exit();
                }
            }
        });
}

fn setup_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let show = MenuItem::with_id(app, "show", "显示 WinNav", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show, &quit])?;

    let _tray = TrayIconBuilder::new()
        .menu(&menu)
        .tooltip("WinNav 桌面导航")
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn show_main(app: &tauri::AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.set_focus();
    }
}

fn setup_window_chrome(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::Theme;

    if let Some(window) = app.get_webview_window("main") {
        let _ = window.set_theme(Some(Theme::Dark));
    }
    Ok(())
}

fn setup_shortcuts(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let handle = app.handle().clone();
    let gs = app.global_shortcut();
    let _ = gs.on_shortcut("Ctrl+Shift+W", move |_app, _shortcut, event| {
        if event.state == ShortcutState::Pressed {
            show_main(&handle);
        }
    });
    Ok(())
}
