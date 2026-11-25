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
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}