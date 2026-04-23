/*
 * 文件名: tray.rs
 * 作用: 系统托盘集成。
 * 基础逻辑: 
 *   1. 创建系统托盘图标。
 *   2. 配置托盘右键菜单（显示提醒、显示控制台、退出程序）。
 *   3. 处理托盘图标的左键点击和菜单项点击事件。
 */

use tauri::{App, Manager, Emitter};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{TrayIconBuilder, TrayIconEvent, MouseButton, MouseButtonState};
use crate::utils::show_main_window_if_not_exist;

/// 初始化并配置系统托盘
pub fn setup_tray(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // 定义菜单项
    let quit_i = MenuItem::with_id(app, "quit", "退出程序", true, None::<&str>)?;
    let show_i = MenuItem::with_id(app, "show", "显示提醒框", true, None::<&str>)?;
    let console_i = MenuItem::with_id(app, "console", "显示控制台", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_i, &console_i, &quit_i])?;

    let _tray = TrayIconBuilder::new()
        .icon(app.default_window_icon().unwrap().clone())
        .menu(&menu)
        .show_menu_on_left_click(true) // 左键点击也可以弹出菜单
        .on_menu_event(|app, event| match event.id.as_ref() {
            "quit" => {
                // 彻底退出进程
                std::process::exit(0);
            }
            "show" => {
                // 显示主界面
                show_main_window_if_not_exist(app.app_handle());
                let _ = app.emit("switch-to-reminder", ());
            }
            "console" => {
                // 显示控制台列表界面
                show_main_window_if_not_exist(app.app_handle());
                let _ = app.emit("switch-to-console", ());
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            // 点击托盘图标时（默认为左键），打开应用主页面
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window_if_not_exist(tray.app_handle());
                let _ = tray.app_handle().emit("switch-to-reminder", ());
            }
        })
        .build(app)?;

    Ok(())
}
