/*
 * 文件名: models.rs
 * 作用: 定义应用的数据模型。
 * 基础逻辑: 映射 YAML 格式的任务配置文件到 Rust 结构体，用于序列化（写文件）和反序列化（读文件）。
 */

use serde::{Deserialize, Serialize};

/// 单个提醒任务的模型
#[derive(Debug, Deserialize, Serialize)]
pub struct Event {
    pub time: String,    // 触发时间，格式如 "HH:MM" 或 "HH:MM:SS"
    pub message: String, // 提醒内容（如果是 #cmd 开头则视为系统命令）
}

/// 顶级配置模型，对应 events.yaml 的结构
#[derive(Debug, Deserialize, Serialize)]
pub struct Config {
    pub tasks: Vec<Event>, // 任务列表
}
