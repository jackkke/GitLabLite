mod gitlab;
mod commands;
mod persistence;

use std::sync::Mutex;
use commands::connect::{connect_gitlab, init_client};
use commands::groups::fetch_group_projects;
use commands::commits::fetch_commits;
use commands::config_cmds::{
    load_config, save_config, clear_config,
    save_cache, load_cache, clear_cache, update_cache,
};

/// Embedded window icon (GitLab tanuki logo) compiled into the binary.
const WINDOW_ICON_BYTES: &[u8] = include_bytes!("../icons/icon.ico");

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(None::<gitlab::client::GitLabClient>))
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            greet,
            connect_gitlab,
            init_client,
            fetch_group_projects,
            fetch_commits,
            load_config,
            save_config,
            clear_config,
            save_cache,
            load_cache,
            clear_cache,
            update_cache,
        ])
        .setup(|app| {
            // Set the window icon to the GitLab tanuki logo.
            // This is required because the bundle.icon config only affects
            // the executable file icon, not the runtime window icon.
            let icon = tauri::image::Image::from_bytes(WINDOW_ICON_BYTES)
                .expect("failed to parse embedded window icon");
            let window = tauri::Manager::get_webview_window(app, "main")
                .expect("main window not found");
            window.set_icon(icon)?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}