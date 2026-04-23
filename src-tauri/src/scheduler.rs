/*
 * 文件名: scheduler.rs
 * 作用: 核心任务调度引擎。
 * 基础逻辑: 
 *   1. 宏观调度器：每分钟苏醒一次，读取 events.yaml，筛选出本分钟需要执行的所有任务。
 *   2. 微观调度器：为每个匹配到的任务启动一个异步计时器，通过 tokio::time::sleep 精确等待到指定的秒数后触发。
 *   3. 触发操作：执行系统命令（如果是 #cmd）或直接通知前端弹窗，并确保主窗口在触发时处于可见状态。
 */

use crate::models::Config;
use crate::utils::get_config_path;
use std::fs;
use tauri::{AppHandle, Emitter, Listener};
use tokio::sync::mpsc;
use std::collections::HashSet;

/// 启动全局调度任务
pub fn start_scheduler(app_handle: AppHandle) {
    let (tx, mut rx) = mpsc::channel::<()>(10);
    let tx_clone = tx.clone();
    
    // 监听重新扫描事件：当用户添加或删除任务时，前端会发送此事件，调度器会立刻强制苏醒重新扫描
    app_handle.listen("reload_scheduler", move |_| {
        let _ = tx_clone.try_send(());
    });

    tauri::async_runtime::spawn(async move {
        // 用于记录本分钟已经派发的任务，防止重复触发
        let mut dispatched_this_minute = HashSet::new();
        let mut last_dispatched_minute = chrono::Local::now().format("%M").to_string();

        loop {
            let now = chrono::Local::now();
            let current_minute = now.format("%M").to_string();
            
            // 分钟切换时，重置派发记录
            if current_minute != last_dispatched_minute {
                dispatched_this_minute.clear();
                last_dispatched_minute = current_minute.clone();
            }

            println!("\n==============================================");
            println!("[宏观调度器] ⏰ 主线程苏醒！当前时间: {}", now.format("%H:%M:%S"));
            println!("[宏观调度器] 正在读取 events.yaml ...");
            
            let config_path = get_config_path();

            if let Ok(config_content) = fs::read_to_string(&config_path) {
                if let Ok(config) = serde_yaml::from_str::<Config>(&config_content) {
                    println!("[宏观调度器] 成功加载 {} 个任务。开始匹配正在此分钟内的微任务...", config.tasks.len());
                    let current_hour = now.format("%H").to_string();
                    
                    for task in config.tasks {
                        let parts: Vec<&str> = task.time.split(':').collect();
                        if parts.len() >= 2 {
                            let h = parts[0];
                            let m = parts[1];
                            let s = if parts.len() == 3 { parts[2] } else { "00" };
    
                            // 如果时、分匹配当前时间
                            if h == current_hour && m == current_minute {
                                let task_key = format!("{}:{}:{}", h, m, task.message);
                                
                                // 检查去重
                                if dispatched_this_minute.contains(&task_key) {
                                    continue;
                                }

                                let target_second: u64 = s.parse().unwrap_or(0);
                                let current_second = now.timestamp() % 60;
                                
                                // 如果设定的秒数还没到（或正是现在）
                                if target_second >= current_second as u64 {
                                    dispatched_this_minute.insert(task_key);
                                    let wait_secs = target_second - current_second as u64;
                                    println!("[微任务派发] 📋 识别本分钟任务: [{}]. 预计 {} 秒后发射！", task.message, wait_secs);
                                    
                                    let app_handle_clone = app_handle.clone();
                                    let msg = task.message.clone();
                                    
                                    // 为每个任务开启独立的微观等待线程
                                    tauri::async_runtime::spawn(async move {
                                        if wait_secs > 0 {
                                            tokio::time::sleep(tokio::time::Duration::from_secs(wait_secs)).await;
                                        }
                                        
                                        let mut display_msg = msg.clone();
                                        
                                        // 处理 #cmd 命令逻辑
                                        if msg.trim().starts_with("#cmd") {
                                            let cmd_str = msg.trim()[4..].trim().trim_matches(|c| c == '"' || c == '\'');
                                            println!("[微任务执行] 🚀 自动执行系统命令: {}", cmd_str);
                                            
                                            #[cfg(target_os = "windows")]
                                            let output = std::process::Command::new("cmd")
                                                .args(["/C", cmd_str])
                                                .output();
                                                
                                            #[cfg(target_os = "windows")]
                                            if let Ok(out) = output {
                                                let stdout = String::from_utf8_lossy(&out.stdout);
                                                let stderr = String::from_utf8_lossy(&out.stderr);
                                                display_msg = format!("[命令]\n{}\n\n[输出]\n{}", cmd_str, stdout.trim());
                                                if !stderr.trim().is_empty() {
                                                    display_msg.push_str(&format!("\n\n[错误]\n{}", stderr.trim()));
                                                }
                                                println!("[终端输出]\n{}", display_msg);
                                            } else {
                                                display_msg = format!("系统命令执行失败：{}", cmd_str);
                                            }
                                            println!("\n[温馨提示] 任务时间到！执行了命令：{}", cmd_str);
                                        } else {
                                            println!("[微任务执行] 🚀 时间到! 弹出 GUI 界面 => {}", msg);
                                            println!("\n[温馨提示] 任务时间到！{}", msg);
                                        }
                                        
                                        // 唤醒主窗口并发送通知事件
                                        crate::utils::show_main_window_if_not_exist(&app_handle_clone);
                                        // 稍微延迟确保窗口已初始化
                                        tokio::time::sleep(tokio::time::Duration::from_millis(500)).await;
                                        let _ = app_handle_clone.emit("show-event", display_msg);
                                    });
                                } else {
                                    println!("[微任务派发] ⚠️ 任务 [{}] 设定在此秒数前，跳过。", task.message);
                                }
                            }
                        }
                    }
                } else {
                    println!("[宏观调度器] ❌ events.yaml 解析失败，请检查格式！");
                }
            } else {
                println!("[宏观调度器] ❌ 找不到 events.yaml，路径：{}", config_path.display());
            }
            
            // 计算距离下一分钟开始还有多少秒
            let current_sec = chrono::Local::now().timestamp() % 60;
            let seconds_until_next_minute = 60 - current_sec;
            println!("[宏观调度器] 💤 本轮扫描完毕。主线程进入深度休眠，倒计时 {} 秒...", seconds_until_next_minute);
            
            // 等待直到下一分钟，或者直到收到 reload 信号
            tokio::select! {
                _ = tokio::time::sleep(tokio::time::Duration::from_secs(seconds_until_next_minute as u64)) => {}
                _ = rx.recv() => {
                    println!("[宏观调度器] ⚡ 收到任务变更信号，立刻唤醒重新扫描！");
                    tokio::time::sleep(tokio::time::Duration::from_millis(200)).await;
                }
            }
        }
    });
}
