use serde::{Deserialize, Serialize};
use serde_json::Value;

// Macro msg_err 记录错误日志返回错误msg
#[macro_export]
macro_rules! msg_err {
    ($err:expr) => {{
        log(LogKind::Error, &$err.to_string()).ok();
        return Json(Msg {
            kind: MsgKind::Err,
            data: serde_json::json!($err.to_string()),
        });
    }};
}

#[macro_export]
macro_rules! msg_success {
    () => {
        return Json(Msg {
            kind: MsgKind::Ok,
            data: serde_json::json!(null), // 或改成 json!({})
        });
    };
    ($value:expr) => {
        return Json(Msg {
            kind: MsgKind::Ok,
            data: serde_json::json!($value),
        })
    };
}

#[derive(Serialize, Deserialize)]
pub enum MsgKind {
    Ok,
    Err,
}

// Msg 结构体
#[derive(Serialize, Deserialize)]
pub struct Msg {
    pub(crate) kind: MsgKind,
    pub(crate) data: Value,
}
