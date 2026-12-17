use crate::error::AppError;
use crate::gitlab::models::TreeNode;
use crate::persistence::{data_dir, legacy_data_dir, migrate_file_if_needed};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

const CACHE_FILE: &str = "cache.json";

/// Cached data structure persisted to disk.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
pub struct CacheManager {
    cache_path: PathBuf,
}

impl CacheManager {
    /// Create a new CacheManager, migrating a legacy cache file if needed.
    pub fn new() -> Self {
        let dir = data_dir();
        let legacy = legacy_data_dir();
        migrate_file_if_needed(CACHE_FILE, &dir, &legacy);
        CacheManager {
            cache_path: dir.join(CACHE_FILE),
        }
    }

    /// Construct a cache manager at an explicit path (used by tests).
    pub fn with_path(cache_path: PathBuf) -> Self {
        CacheManager { cache_path }
    }

    /// Save cache data to disk.
    pub fn save(
        &self,
        url: &str,
        root_node: &TreeNode,
        loaded_projects: &HashMap<String, Vec<serde_json::Value>>,
        commits: &HashMap<String, Vec<serde_json::Value>>,
    ) -> Result<(), AppError> {
        if let Some(parent) = self.cache_path.parent() {
            fs::create_dir_all(parent).map_err(|e| AppError::Io(e.to_string()))?;
        }

        let cache = CacheData {
            url: url.to_string(),
            groups: serde_json::to_value(root_node).map_err(|e| AppError::Parse(e.to_string()))?,
            loaded_projects: loaded_projects.clone(),
            commits: commits.clone(),
            timestamp: chrono::Utc::now().to_rfc3339(),
        };

        let json = serde_json::to_string_pretty(&cache)
            .map_err(|e| AppError::Parse(e.to_string()))?;
        fs::write(&self.cache_path, json).map_err(|e| AppError::Io(e.to_string()))
    }

    /// Load cache from disk. Returns `None` if the file is missing, corrupt,
    /// or belongs to a different URL.
    pub fn load(&self, url: &str) -> Option<CacheData> {
        if !self.cache_path.exists() {
            return None;
        }
        let json = fs::read_to_string(&self.cache_path).ok()?;
        let cache: CacheData = serde_json::from_str(&json).ok()?;
        if cache.url != url {
            return None;
        }
        Some(cache)
    }

    /// Parse the cached group tree from a CacheData value.
    pub fn parse_root(cache_data: &CacheData) -> Result<TreeNode, AppError> {
        serde_json::from_value(cache_data.groups.clone())
            .map_err(|e| AppError::CacheParse(e.to_string()))
    }

    /// Delete the cache file.
    pub fn clear(&self) -> Result<(), AppError> {
        if self.cache_path.exists() {
            fs::remove_file(&self.cache_path).map_err(|e| AppError::Io(e.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn temp_cache(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("gitlab_lite_cache_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir.join("cache.json")
    }

    #[test]
    fn cache_save_load_clear() {
        let path = temp_cache("basic");
        let mgr = CacheManager::with_path(path);
        let root = TreeNode::root();
        mgr.save(
            "https://gitlab.example.com",
            &root,
            &HashMap::new(),
            &HashMap::new(),
        )
        .unwrap();

        let loaded = mgr.load("https://gitlab.example.com").unwrap();
        assert_eq!(loaded.url, "https://gitlab.example.com");
        assert!(mgr.load("https://other.gitlab.com").is_none());

        mgr.clear().unwrap();
        assert!(mgr.load("https://gitlab.example.com").is_none());
    }

    #[test]
    fn cache_roundtrips_projects_and_commits() {
        let path = temp_cache("roundtrip");
        let mgr = CacheManager::with_path(path);
        let mut root = TreeNode::root();
        let group = TreeNode::group(
            1,
            "group",
            "group",
            serde_json::json!({"id": 1, "name": "group"}),
        );
        root.children.push(group);

        let mut projects = HashMap::new();
        projects.insert(
            "1".to_string(),
            vec![serde_json::json!({"id": 10, "name": "proj"})],
        );
        let mut commits = HashMap::new();
        commits.insert(
            "10".to_string(),
            vec![serde_json::json!({"short_id": "abc1234", "title": "init"})],
        );

        mgr.save("https://gitlab.example.com", &root, &projects, &commits)
            .unwrap();
        let loaded = mgr.load("https://gitlab.example.com").unwrap();
        assert_eq!(loaded.loaded_projects, projects);
        assert_eq!(loaded.commits, commits);
        let parsed_root = CacheManager::parse_root(&loaded).unwrap();
        assert_eq!(parsed_root.children.len(), 1);

        let _ = fs::remove_file(mgr.cache_path);
    }

    #[test]
    fn corrupt_cache_is_treated_as_miss() {
        let path = temp_cache("corrupt");
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "not json").unwrap();
        let mgr = CacheManager::with_path(path);
        assert!(mgr.load("https://gitlab.example.com").is_none());
    }
}
