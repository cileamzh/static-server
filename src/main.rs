#[cfg(windows)]
use static_server::start_tray;
use static_server::{start_server, start_ui};

#[tokio::main]
async fn main() {
    #[cfg(windows)]
    let _tray = start_tray();
    start_ui();
    start_server().await;
}
