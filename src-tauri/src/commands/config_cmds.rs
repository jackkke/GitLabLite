use crate::persistence::config::ConfigManager;
use serde::{Deserialize, Serialize};

/// Response from load_config: pre-populated URL and Token if saved.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedConfig {
    pub url: String,
    pub token: String,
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

/// Save the current tree hierarchy to the disk cache.
#[tauri::command]
pub fn save_cache(
    url: String,
    root_node: crate::gitlab::models::TreeNode,
) -> Result<(), String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    mgr.save(&url, &root_node, &std::collections::HashMap::new(), &std::collections::HashMap::new())
}

/// Try to restore hierarchy from disk cache for the given URL.
/// Returns the root TreeNode if cache exists and URL matches.
#[tauri::command]
pub fn load_cache(url: String) -> Result<crate::gitlab::models::TreeNode, String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    match mgr.load(&url) {
        Some(cache_data) => {
            let root: crate::gitlab::models::TreeNode =
                serde_json::from_value(cache_data.groups)
                    .map_err(|e| format!("解析缓存数据失败: {}", e))?;
            Ok(root)
        }
        None => Err("没有可用的缓存".to_string()),
    }
}

/// Delete the disk cache.
#[tauri::command]
pub fn clear_cache() -> Result<(), String> {
    let mgr = crate::persistence::cache::CacheManager::new();
    mgr.clear()
}