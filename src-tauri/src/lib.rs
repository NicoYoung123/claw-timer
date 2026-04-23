/*
 * 文件名: lib.rs
 * 作用: Tauri 应用的核心配置与入口。
 * 基础逻辑: 
 *   1. 注册所有的模块（models, utils, commands, scheduler, tray, server）。
 *   2. 初始化 Tauri Builder，配置插件、系统托盘、后台调度器和 Web Server。
 *   3. 注册前端可调用的 Rust 命令。
 *   4. 处理应用的生命周期事件，特别是窗口关闭时的行为（隐藏而非退出）。
 */

mod models;
mod utils;
mod commands;
mod scheduler;
mod tray;
mod server;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .setup(|app| {
      // 在开发模式下启用日志插件
      if cfg!(debug_assertions) {
        app.handle().plugin(
          tauri_plugin_log::Builder::default()
            .level(log::LevelFilter::Info)
            .build(),
        )?;
      }

      // 1. 系统托盘配置：通过 tray 模块设置右键菜单和托盘图标行为
      tray::setup_tray(app).expect("Failed to setup tray");

      // 2. 启动后台调度器：循环检查 events.yaml 中的任务并触发通知
      let app_handle = app.handle().clone();
      scheduler::start_scheduler(app_handle.clone());

      // 3. 启动 Web 服务器：允许通过局域网 (端口 10980) 远程管理任务
      server::start_server(app_handle);
      
      Ok(())
    })
    // 注入前端可以调用的 Rust 函数
    .invoke_handler(tauri::generate_handler![
        commands::get_events, 
        commands::add_event, 
        commands::delete_event, 
        commands::test_event
    ])
    // 构建应用实例
    .build(tauri::generate_context!())
    .expect("error while building tauri application")
    // 运行应用并处理全局运行事件
    .run(|_app_handle, event| match event {
        // 当收到退出请求（例如所有串口关闭）时，拦截并停止退出，保持程序在后端/托盘运行
        tauri::RunEvent::ExitRequested { api, .. } => {
            api.prevent_exit();
        }
        _ => {}
    });
}
