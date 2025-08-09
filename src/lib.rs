use std::{
    collections::HashMap,
    fs::{OpenOptions, read_to_string},
    io::Write,
    path::PathBuf,
    sync::{Arc, RwLock},
    thread,
};

pub mod macros;
pub mod routes;
pub mod util;
use crate::routes::*;
use crate::util::*;
use axum::{
    Router,
    response::Html,
    routing::{get, post},
    serve,
};
use chrono::Local;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use serde_json::from_str;
use std::process;
use tokio::{net::TcpListener, process::Command};
use tower_http::services::ServeDir;
use tray_item::TrayItem;

pub static CONFIG: Lazy<Config> = Lazy::new(|| {
    let str = read_to_string("config.json");
    match str {
        Ok(string) => {
            let cfg: Config = match from_str(&string) {
                Ok(cg) => cg,
                Err(e) => {
                    log_err(&e.to_string());
                    return Config::default();
                }
            };
            return cfg;
        }
        Err(e) => {
            log_err(&e.to_string());
            return Config::default();
        }
    }
});

pub static DIR_MAP: Lazy<Arc<RwLock<HashMap<String, PathBuf>>>> = Lazy::new(|| {
    let str = read_to_string("dir-map.json");
    match str {
        Ok(string) => {
            let cfg: HashMap<String, PathBuf> = match from_str(&string) {
                Ok(cg) => cg,
                Err(e) => {
                    log_err(&e.to_string());
                    return Arc::new(RwLock::new(HashMap::new()));
                }
            };
            return Arc::new(RwLock::new(cfg));
        }
        Err(e) => {
            log_err(&e.to_string());
            return Arc::new(RwLock::new(HashMap::new()));
        }
    }
});

pub fn start_ui() {
    if CONFIG.show {
        let host = format!("http://{}", CONFIG.host.clone());
        thread::spawn(move || {
            std::process::Command::new("cmd")
                .args(["/C", "start", "", &host])
                .spawn()
                .map_err(|err| log_err(&err.to_string()))
                .unwrap();
        });
    }
}

pub fn start_panel() {
    let host = format!("http://{}/manage.html", CONFIG.host.clone());
    thread::spawn(move || {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &host])
            .spawn()
            .map_err(|err| log_err(&err.to_string()))
            .unwrap();
    });
}

pub async fn start_server() {
    let tl = TcpListener::bind(CONFIG.host.clone()).await.unwrap();
    let router = Router::new()
        .fallback_service(ServeDir::new(CONFIG.folder.clone()))
        .route(
            "/tst",
            get(async {
                return Html("<h1>Welcom</h1>");
            }
            .await),
        )
        .nest("/api", get_api_router());
    if let Err(e) = serve(tl, router).await {
        log_err(&e.to_string());
    }
}

pub fn get_api_router() -> Router {
    Router::new()
        .route("/add_dir", post(add_dir))
        .route("/open", get(open))
        .route("/dir_map", get(get_dir_map))
}

#[derive(Serialize, Deserialize)]
pub struct Config {
    host: String,
    folder: PathBuf,
    pub(crate) show: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            host: "localhost:11921".to_string(),
            folder: "static".into(),
            show: true,
        }
    }
}

#[cfg(windows)]
pub fn start_tray() -> TrayItem {
    let icon = tray_item::IconSource::Resource("icon");
    let mut tray = TrayItem::new("Cz Share", icon).unwrap();

    tray.add_menu_item("📂Home", || {
        std::thread::spawn(|| {
            start_ui();
        });
    })
    .ok();
    tray.add_menu_item("💻Panel", || {
        std::thread::spawn(|| {
            start_panel();
        });
    })
    .ok();
    tray.add_menu_item("Quit App", || {
        process::exit(0);
    })
    .ok();
    return tray;
}
