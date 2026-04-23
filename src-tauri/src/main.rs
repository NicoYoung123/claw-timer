/*
 * 文件名: main.rs
 * 作用: 程序的启动入口。
 * 基础逻辑: 负责在 Windows 系统下处理窗口子系统的配置，并调用 lib.rs 中的 run 函数启动 Tauri 应用。
 */

// 防止发布版本在 Windows 上出现额外的控制台窗口
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
  // 调用核心业务库入口
  app_lib::run();
}
