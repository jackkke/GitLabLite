use crate::gitlab::models::TreeNode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// Cached data structure persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheData {
    pub url: String,
    /// Serialized Group hierarchy (root TreeNode)
    pub groups: serde_json::Value,
    /// Group ID → list of Project dicts (as JSON values)
    #[serde(default)]
    pub loaded_projects: HashMap<String, Vec<serde_json::Value>>,
    /// Project ID → list of commit dicts (as JSON values)
    #[serde(default)]
    pub commits: HashMap<String, Vec<serde_json::Value>>,
    /// ISO-8601 timestamp of when the cache was saved
    #[serde(default)]
    pub timestamp: String,
}

/// Cache manager for persisting loaded GitLab hierarchy data.
///
/// Saves Group/Project/Commit data as JSON in the OS config directory.
/// On reconnect with the same URL, data can be restored from cache
/// instead of re-fetching from the API.
pub struct CacheManager {
    cache_path: PathBuf,
}

impl CacheManager {
    /// Create a new CacheManager.
    ///
    /// Cache file: `<config_dir>/tes/cache.json`
    pub fn new() -> Self {
        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("tes");

        CacheManager {
            cache_path: config_dir.join("cache.json"),
        }
    }

    /// Save cache data to disk.
    pub fn save(
        &self,
        url: &str,
        root_node: &TreeNode,
        loaded_projects: &HashMap<String, Vec<serde_json::Value>>,
        commits: &HashMap<String, Vec<serde_json::Value>>,
    ) -> Result<(), String> {
        // Ensure parent directory exists
        if let Some(parent) = self.cache_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("创建缓存目录失败: {}", e))?;
        }

        let cache = CacheData {
            url: url.to_string(),
            groups: serde_json::to_value(root_node).unwrap_or(serde_json::Value::Null),
            loaded_projects: loaded_projects.clone(),
            commits: commits.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let json = serde_json::to_string_pretty(&cache)
            .map_err(|e| format!("序列化缓存失败: {}", e))?;
        fs::write(&self.cache_path, json)
            .map_err(|e| format!("写入缓存文件失败: {}", e))?;

        Ok(())
    }

    /// Load cache from disk.
    ///
    /// Returns `None` if the cache file doesn't exist, is corrupt, or belongs
    /// to a different URL.
    pub fn load(&self, url: &str) -> Option<CacheData> {
        if !self.cache_path.exists() {
            return None;
        }

        let json = fs::read_to_string(&self.cache_path).ok()?;
        let cache: CacheData = serde_json::from_str(&json).ok()?;

        // URL must match
        if cache.url != url {
            return None;
        }

        Some(cache)
    }

    /// Delete the cache file.
    pub fn clear(&self) -> Result<(), String> {
        if self.cache_path.exists() {
            fs::remove_file(&self.cache_path)
                .map_err(|e| format!("删除缓存文件失败: {}", e))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cache_save_and_load() {
        let tmp = std::env::temp_dir().join("tes_test_cache");
        let mgr = CacheManager {
            cache_path: tmp.join("cache.json"),
        };
        let _ = fs::remove_file(&mgr.cache_path);

        let root = TreeNode {
            key: "root".to_string(),
            label: "root".to_string(),
            node_type: "root".to_string(),
            full_path: String::new(),
            is_leaf: false,
            children_loaded: false,
            children: vec![],
            raw_data: serde_json::Value::Null,
        };

        mgr.save(
            "https://gitlab.example.com",
            &root,
            &HashMap::new(),
            &HashMap::new(),
        )
        .unwrap();

        let loaded = mgr.load("https://gitlab.example.com").unwrap();
        assert_eq!(loaded.url, "https://gitlab.example.com");

        // Different URL → should return None
        assert!(mgr.load("https://other.gitlab.com").is_none());

        // Clear
        mgr.clear().unwrap();
        assert!(mgr.load("https://gitlab.example.com").is_none());
    }
}