/*
 * 文件名: utils.rs
 * 作用: 工具函数集合。
 * 基础逻辑: 
 *   1. 管理配置文件 (events.yaml) 的路径查找逻辑。
 *   2. 管理 Tauri 主窗口的显示逻辑（如果窗口不存在则创建，存在则拉回前台显示）。
 */

use std::path::PathBuf;
use tauri::{AppHandle, Manager, WebviewWindowBuilder, WebviewUrl};

/// 获取任务配置文件的绝对路径
/// 目前逻辑：定位到当前运行目录的上级目录下的 events.yaml
pub fn get_config_path() -> PathBuf {
    let mut config_path = std::env::current_dir().unwrap();
    config_path.pop(); // 回退一级到项目根目录 (d:\Programfile\claw_with_crond)
    config_path.push("events.yaml");
    config_path
}

/// 确保主窗口可见：如果窗口已存在，则取消最小化并置顶显示；如果不存在，则重新创建一个。
pub fn show_main_window_if_not_exist(app_handle: &AppHandle) {
    if let Some(window) = app_handle.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        // 强制置顶一次再取消，可以实现在 Windows 下弹窗效果
        let _ = window.set_always_on_top(true);
        let _ = window.set_always_on_top(false);
    } else {
        // 窗口丢失（例如被手动完全销毁）时，根据 index.html 重新构建
        let _ = WebviewWindowBuilder::new(
            app_handle,
            "main",
            WebviewUrl::App("index.html".into())
        )
        .title("claw_with_crond")
        .inner_size(600.0, 400.0)
        .resizable(true)
        .visible(true)
        .build();
    }
}
