use crate::persistence::config::ConfigManager;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Response from load_config: pre-populated URL and Token if saved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConfig {
    pub url: String,
    pub token: String,
}

/// Response from load_cache: root TreeNode + loaded project data.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheResponse {
    pub root_node: crate::gitlab::models::TreeNode,
    #[serde(default)]
    pub loaded_projects: HashMap<String, Vec<serde_json::Value>>,
}

/// Load saved GitLab credentials (URL + Token) from the config file.
/// Returns null/error if no saved config exists.
#[tauri::command]
pub fn load_config() -> Result<SavedConfig, String> {
    let mgr = ConfigManager::new();
    let (url, token) = mgr.load()?;
    Ok(SavedConfig { url, token })
}

/// Save GitLab credentials to the config file.
/// Token is base64-encoded for lightweight obfuscation.
#[tauri::command]
pub fn save_config(url: String, token: String) -> Result<(), String> {
    let mgr = ConfigManager::new();
    mgr.save(&url, &token)
}

/// Clear saved credentials (config file).
#[tauri::command]
pub fn clear_config() -> Result<(), String> {
    let mgr = ConfigManager::new();
    mgr.clear()
}

/// Save the current tree hierarchy and loaded projects to the disk cache.
#[tauri::command]
pub fn save_cache(
    url: String,
    root_node: crate::gitlab::models::TreeNode,
    loaded_projects: HashMap<String, Vec<serde_json::Value>>,
) -> Result<(), String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    mgr.save(&url, &root_node, &loaded_projects, &HashMap::new())
}

/// Try to restore hierarchy and loaded projects from disk cache for the given URL.
#[tauri::command]
pub fn load_cache(url: String) -> Result<CacheResponse, String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    match mgr.load(&url) {
        Some(cache_data) => {
            let root_node: crate::gitlab::models::TreeNode =
                serde_json::from_value(cache_data.groups)
                    .map_err(|e| format!("解析缓存数据失败: {}", e))?;
            Ok(CacheResponse {
                root_node,
                loaded_projects: cache_data.loaded_projects,
            })
        }
        None => Err("没有可用的缓存".to_string()),
    }
}

/// Incrementally update loaded projects in the cache.
/// Reads existing cache, updates projects map, writes back.
#[tauri::command]
pub fn update_cache(
    url: String,
    loaded_projects: HashMap<String, Vec<serde_json::Value>>,
) -> Result<(), String> {
    let mgr = crate::persistence::cache::CacheManager::new();

    // Load existing cache
    let mut cache = match mgr.load(&url) {
        Some(c) => c,
        None => {
            return Err("没有可用的缓存".to_string());
        }
    };

    // Merge projects
    for (key, projects) in loaded_projects {
        cache.loaded_projects.insert(key, projects);
    }

    // Save back
    let root_node: crate::gitlab::models::TreeNode =
        serde_json::from_value(cache.groups)
            .map_err(|e| format!("解析缓存数据失败: {}", e))?;

    mgr.save(&url, &root_node, &cache.loaded_projects, &cache.commits)
}

/// Delete the disk cache.
#[tauri::command]
pub fn clear_cache() -> Result<(), String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    mgr.clear()
}