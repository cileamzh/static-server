use crate::*;

use std::{fs::create_dir_all, io, path::Path};

use serde::{Deserialize, Serialize};
use tokio::{fs::OpenOptions as OpenOptionAsync, io::AsyncWriteExt};

/// 定义日志的类型
#[derive(Debug, Serialize, Deserialize)]
pub enum LogKind {
    Info,
    Success,
    Error,
}

/// 定义日志条目的数据结构
#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    date: String,
    kind: LogKind,
    info: String,
}

// 记录日志
pub fn log(kind: LogKind, info: &str) -> io::Result<()> {
    let parent_path = CONFIG.folder.join("logs");
    if !parent_path.is_dir() {
        create_dir_all(&parent_path).ok();
    }
    // 拼接日志文件的路径
    let path = parent_path.join("log.json");

    // 配置 OpenOptions，以追加模式打开文件。
    // .write(true) 允许写入
    // .create(true) 如果文件不存在则创建
    // .append(true) 确保新内容被追加到文件末尾，而不是覆盖原有内容
    let mut file = OpenOptions::new()
        .write(true)
        .create(true)
        .append(true)
        .open(path)?;

    // 获取当前本地时间
    let current_time = Local::now().format("%Y/%m/%d %H:%M:%S");

    // 创建日志条目
    let entry = LogEntry {
        date: current_time.to_string(),
        kind,
        info: info.to_string(),
    };

    // 将日志条目序列化为 JSON 字符串
    let json_string = serde_json::to_string(&entry)?;

    // 将 JSON 字符串写入文件，并在末尾添加一个换行符
    file.write(json_string.as_bytes())?;
    file.write(b"\r\n")?;

    Ok(())
}

// 打印 错误时调用
pub fn log_err(info: &str) {
    log(LogKind::Error, info).ok();
}

// 打印 成功时调用
pub fn log_suc(info: &str) {
    log(LogKind::Success, info).ok();
}

// 删去第一个路径
pub fn remove_first_segment(path: &str) -> &str {
    match path.find('\\') {
        Some(index) => &path[index + 1..],
        None => "", // 没有 `/`，说明只有一个元素，直接返回空
    }
}

// 创建文件夹 文件夹不存在
pub async fn mkdir_unexist<T: AsRef<Path>>(path: T) -> Result<(), std::io::Error> {
    let path = path.as_ref();
    if !path.exists() {
        return create_dir_all(path);
    }
    return Ok(());
}

pub async fn start_frp() {
    Command::new("frpc.exe").args(["-c"]);
}

/// 将可序列化的数据异步写入JSON文件。
///
/// `data`: 任何实现了 `serde::Serialize` 的数据结构。
/// `file_path`: 要写入的文件路径。
pub async fn write_json<T: Serialize>(
    data: &T,
    file_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // 1. 将数据结构序列化为格式化的 JSON 字符串
    let json_string = serde_json::to_string_pretty(data)?;

    // 2. 异步地打开文件以进行写入，如果文件不存在则创建它
    let mut file = OpenOptionAsync::new()
        .create(true)
        .write(true)
        .open(file_path)
        .await?;

    // 3. 将 JSON 字符串异步写入文件
    file.write_all(json_string.as_bytes()).await?;
    Ok(())
}

pub fn pre_err<T: ToString, E: ToString>(func: T, e: E) -> String {
    return format!("{}:{}", func.to_string(), e.to_string());
}
