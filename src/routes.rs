use std::path::{Path, PathBuf};

use crate::macros::*;
use crate::*;
use axum::Json;
use axum::body::Body;
use axum::extract::Query;
use axum::http::{HeaderValue, Response, StatusCode, header};
use axum::response::IntoResponse;
use mime_guess::from_path;
use serde::{Deserialize, Serialize};
use tokio::fs::{File, read_dir};
use tokio_util::io::ReaderStream;

// POST
// 上传一个 文件夹路由
#[derive(Serialize, Deserialize)]
pub struct AddDirPayload {
    key: String,
    path: PathBuf,
}
pub async fn add_dir(Json(payload): Json<AddDirPayload>) -> Json<Msg> {
    {
        DIR_MAP.write().unwrap().insert(payload.key, payload.path);
    }
    let dir_map = DIR_MAP.read().unwrap().clone();
    match write_json(&dir_map, "dir-map.json").await {
        Ok(()) => {
            msg_success!("Success to add a dir router")
        }
        Err(e) => {
            msg_err!(e)
        }
    }
}

// GET
#[derive(Deserialize)]
pub struct OpenPayload {
    key: String,
    path: PathBuf,
}

// 定义用于JSON响应的数据结构
#[derive(Serialize)]
pub enum EntryType {
    File,
    Directory,
}

#[derive(Serialize)]
pub struct DirEntry {
    name: String,
    path: String,
    entry_type: EntryType,
}

#[derive(Serialize)]
pub struct DirContent {
    entries: Vec<DirEntry>,
}

pub async fn open(payload: Query<OpenPayload>) -> Result<Response<Body>, StatusCode> {
    let dirs = { DIR_MAP.read().unwrap().clone() };
    if let Some(par_path) = dirs.get(&payload.key) {
        let full_path = par_path.join(&payload.path);

        // --- 修复路径穿越漏洞的核心代码 ---
        let base_path_canonical = match par_path.canonicalize() {
            Ok(p) => p,
            Err(_) => return Err(StatusCode::INTERNAL_SERVER_ERROR),
        };
        let canonical_path = match full_path.canonicalize() {
            Ok(p) => p,
            Err(_) => {
                log_err("open: Path not found or invalid");
                return Err(StatusCode::NOT_FOUND);
            }
        };

        // 检查规范化后的路径是否仍在基础路径内
        if !canonical_path.starts_with(&base_path_canonical) {
            log_err("open: Path traversal attempt detected");
            return Err(StatusCode::FORBIDDEN);
        }
        // --- 漏洞修复结束 ---

        // 检查路径是否存在
        if !full_path.exists() {
            log_err("open: Path not found");
            return Err(StatusCode::NOT_FOUND);
        }

        log_suc(&full_path.to_string_lossy().to_string());

        let ctb = from_path(&full_path).first_or_text_plain();

        if full_path.is_file() {
            // 3. 异步打开文件
            let file = match File::open(&full_path).await {
                Ok(file) => file,
                Err(e) => {
                    log_err(&pre_err("open", e));
                    return Err(StatusCode::INTERNAL_SERVER_ERROR);
                }
            };
            let rs = ReaderStream::new(file);
            return Ok(Response::builder()
                .header(
                    header::CONTENT_TYPE,
                    HeaderValue::from_str(&ctb.to_string()).unwrap(),
                )
                .body(Body::from_stream(rs))
                .map_err(|e| log_err(&e.to_string()))
                .unwrap());
        }

        if full_path.is_dir() {
            let mut entries = Vec::new();
            let mut rdir = match read_dir(&full_path).await {
                Ok(rdir) => rdir,
                Err(e) => {
                    log_err(&pre_err("open", e));
                    return Err(StatusCode::INTERNAL_SERVER_ERROR);
                }
            };

            while let Ok(Some(entry)) = rdir.next_entry().await {
                let file_name = entry.file_name().to_string_lossy().to_string();
                let file_type = entry.file_type().await;

                let entry_type = match file_type {
                    Ok(ft) => {
                        if ft.is_dir() {
                            EntryType::Directory
                        } else {
                            EntryType::File
                        }
                    }
                    Err(_) => continue, // 如果无法获取文件类型，跳过此条目
                };

                let mut relative_path = payload.path.clone();
                relative_path.push(Path::new(&file_name));

                entries.push(DirEntry {
                    name: file_name,
                    path: relative_path.to_string_lossy().to_string(),
                    entry_type,
                });
            }

            let content = DirContent { entries };
            return Ok(Json(content).into_response());
        }

        log_err("open: Not Found Such Path (is not file or dir)");
        return Err(StatusCode::NOT_FOUND);
    }

    log_err("open: Not Found Key");
    Err(StatusCode::NOT_FOUND)
}

// GET
// 获取所有已保存的路由映射
pub async fn get_dir_map() -> Json<Msg> {
    let dir_map = { DIR_MAP.read().unwrap().clone() };

    let mut entries = Vec::new();
    for (key, path) in dir_map.iter() {
        entries.push(DirEntry {
            name: key.clone(),
            path: path.to_string_lossy().to_string(),
            entry_type: EntryType::Directory,
        });
    }

    let content = DirContent { entries };
    return Json(Msg {
        kind: MsgKind::Ok,
        data: serde_json::json!(content),
    });
}
