/*
 * 文件名: server.rs
 * 作用: 内置 Web 服务器 (局域网 API)。
 * 基础逻辑: 
 *   1. 使用 axum 框架启动一个 HTTP 服务器。
 *   2. 绑定 10980 端口，支持 IPv4/IPv6 双栈。
 *   3. 暴露与前端同等的 API（获取、添加、删除、测试任务），以便通过局域网其它设备管理。
 *   4. 代理并提供 ui 文件夹下的静态页面服务。
 */

use axum::{
    extract::{State},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use std::net::SocketAddr;
use tauri::AppHandle;
use tower_http::services::ServeDir;

use crate::models::Event;
use crate::commands::{get_events, add_event, delete_event, test_event};

/// 服务器全局共享状态，包含 Tauri 的应用句柄以调用 Rust 命令
#[derive(Clone)]
struct AppState {
    app_handle: AppHandle,
}

// 定义各种 API 请求的 JSON 格式
#[derive(Deserialize)]
struct AddEventReq {
    time: String,
    message: String,
}

#[derive(Deserialize)]
struct DeleteEventReq {
    index: usize,
}

#[derive(Deserialize)]
struct TestEventReq {
    message: String,
}

// --- API 处理函数 ---

async fn api_get_events() -> Json<Vec<Event>> {
    let events = get_events().unwrap_or_default();
    Json(events)
}

async fn api_add_event(State(state): State<AppState>, Json(payload): Json<AddEventReq>) -> &'static str {
    if add_event(payload.time, payload.message, state.app_handle).is_ok() {
        "ok"
    } else {
        "error"
    }
}

async fn api_delete_event(State(state): State<AppState>, Json(payload): Json<DeleteEventReq>) -> &'static str {
    if delete_event(payload.index, state.app_handle).is_ok() {
        "ok"
    } else {
        "error"
    }
}

async fn api_test_event(State(state): State<AppState>, Json(payload): Json<TestEventReq>) -> &'static str {
    if test_event(payload.message, state.app_handle).is_ok() {
        "ok"
    } else {
        "error"
    }
}

/// 启动内置 Web 服务器
pub fn start_server(app_handle: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let state = AppState { app_handle };

        // 动态定位 UI 文件夹路径
        let ui_path = {
            let mut p = std::env::current_dir().unwrap_or_default();
            p.pop(); // 回退到项目根目录 (通常在开发或运行环境下)
            p.push("ui");
            if !p.exists() {
                // 如果上级没有 ui，尝试在同级寻找 (portable 模式)
                p = std::path::PathBuf::from("ui");
            }
            p
        };

        // 配置路由：挂载 API 接口和静态文件服务
        let app = Router::new()
            .route("/api/get_events", get(api_get_events).post(api_get_events))
            .route("/api/add_event", post(api_add_event))
            .route("/api/delete_event", post(api_delete_event))
            .route("/api/test_event", post(api_test_event))
            .fallback_service(ServeDir::new(ui_path)) // 任何未匹配的路径都服务于 ui 目录
            .with_state(state);

        // 监听所有网络接口上的 10980 端口
        let addr = "[::]:10980".parse::<SocketAddr>().unwrap_or_else(|_| "0.0.0.0:10980".parse().unwrap());
        
        println!("[Web Server] 正在启动，可以通过局域网访问: http://{}", addr);
        
        let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
        axum::serve(listener, app).await.unwrap();
    });
}
