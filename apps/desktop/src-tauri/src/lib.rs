//! Tauri shell: holds the config, exposes typed commands over `ow-core`.

mod commands;
mod session_watch;
mod sync_worker;

use std::sync::Mutex;

use commands::terminal::Attached;
use ow_core::Config;
use sync_worker::SyncQueue;

pub struct AppState {
    pub config: Mutex<Config>,
    pub sync: SyncQueue,
    pub attached: Attached,
}

pub fn run() {
    ow_core::shell_path::adopt_login_path();
    let config = Config::load().unwrap_or_default();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_notification::init())
        .manage(AppState { config: Mutex::new(config), sync: SyncQueue::default(), attached: Attached::default() })
        .setup(|app| {
            sync_worker::spawn(app.handle().clone());
            session_watch::spawn(app.handle().clone());
            Ok(())
        })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running Outerwordy");
}
