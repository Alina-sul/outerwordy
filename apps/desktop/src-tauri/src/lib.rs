//! Tauri shell: holds the config, exposes typed commands over `ow-core`.

mod commands;

use std::sync::Mutex;

use ow_core::Config;

pub struct AppState {
    pub config: Mutex<Config>,
}

pub fn run() {
    ow_core::shell_path::adopt_login_path();
    let config = Config::load().unwrap_or_default();
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(AppState { config: Mutex::new(config) })
        .invoke_handler(commands::handler())
        .run(tauri::generate_context!())
        .expect("error while running Outerwordy");
}
