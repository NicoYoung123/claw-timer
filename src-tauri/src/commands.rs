/*
 * 文件名: commands.rs
 * 作用: 定义前端调用的 IPC 命令接口。
 * 基础逻辑: 
 *   1. get/add/delete_event: 对应的 CRUD 操作，直接读写 events.yaml 文件。
 *   2. test_event: 即时测试某个提醒，支持解析 #cmd 前缀执行系统命令并捕获输出返回前端显示。
 */

use crate::models::{Event, Config};
use crate::utils::get_config_path;
use std::fs;
use tauri::Manager;

/// 获取所有任务列表
#[tauri::command]
pub fn get_events() -> Result<Vec<Event>, String> {
    let path = get_config_path();
    let content = fs::read_to_string(&path).unwrap_or_else(|_| "tasks: []\n".to_string());
    let config: Config = serde_yaml::from_str(&content).map_err(|e| e.to_string())?;
    Ok(config.tasks)
}

/// 添加一个新任务
#[tauri::command]
pub fn add_event(time: String, message: String, app_handle: tauri::AppHandle) -> Result<(), String> {
    let path = get_config_path();
    let content = fs::read_to_string(&path).unwrap_or_else(|_| "tasks:\n".to_string());
    let mut config: Config = serde_yaml::from_str(&content).map_err(|e| e.to_string())?;
    config.tasks.push(Event { time, message });
    let new_content = serde_yaml::to_string(&config).map_err(|e| e.to_string())?;
    fs::write(&path, new_content).map_err(|e| e.to_string())?;
    
    // 通知调度器重新加载
    use tauri::Emitter;
    let _ = app_handle.emit("reload_scheduler", ());
    Ok(())
}

/// 删除一个任务（基于索引）
#[tauri::command]
pub fn delete_event(index: usize, app_handle: tauri::AppHandle) -> Result<(), String> {
    let path = get_config_path();
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let mut config: Config = serde_yaml::from_str(&content).map_err(|e| e.to_string())?;
    if index < config.tasks.len() {
        config.tasks.remove(index);
        let new_content = serde_yaml::to_string(&config).map_err(|e| e.to_string())?;
        fs::write(&path, new_content).map_err(|e| e.to_string())?;
        
        // 通知调度器重新加载
        use tauri::Emitter;
        let _ = app_handle.emit("reload_scheduler", ());
    }
    Ok(())
}

/// 测试特定消息的触发效果（支持测试 #cmd 命令）
#[tauri::command]
pub fn test_event(message: String, app_handle: tauri::AppHandle) -> Result<(), String> {
    use tauri::Emitter;
    let mut display_msg = message.clone();
    
    // 如果消息以 #cmd 开头，则尝试执行系统命令
    if message.trim().starts_with("#cmd") {
        let cmd_str = message.trim()[4..].trim().trim_matches(|c| c == '"' || c == '\'');
        println!("[测试] 自动执行系统命令: {}", cmd_str);
        
        #[cfg(target_os = "windows")]
        let output = std::process::Command::new("cmd")
            .args(["/C", cmd_str])
            .output();
            
        #[cfg(target_os = "windows")]
        if let Ok(out) = output {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            // 组装要在 UI 显示的信息
            display_msg = format!("[命令]\n{}\n\n[输出]\n{}", cmd_str, stdout.trim());
            if !stderr.trim().is_empty() {
                display_msg.push_str(&format!("\n\n[错误]\n{}", stderr.trim()));
            }
            println!("[终端输出]\n{}", display_msg);
        } else {
            display_msg = format!("系统命令执行失败：{}", cmd_str);
        }
        println!("\n[温馨提示 - 测试] 触发了系统命令: {}", cmd_str);
    } else {
        println!("\n[温馨提示 - 测试] {}", display_msg);
    }
    
    // 发送事件通知前端显示弹窗
    let _ = app_handle.emit("show-event", display_msg);
    
    // 强制呼出并聚焦主窗口
    crate::utils::show_main_window_if_not_exist(&app_handle);
    Ok(())
}
