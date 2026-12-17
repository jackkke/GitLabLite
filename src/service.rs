use crate::error::AppError;
use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::{GitLabCommit, GitLabProject, TreeNode};
use crate::persistence::cache::CacheManager;
use crate::persistence::config::{ConfigManager, SavedConfig};
use serde_json::Value;
use std::collections::HashMap;

/// Result of establishing a GitLab session.
#[derive(Clone)]
pub struct ConnectOutcome {
    pub client: GitLabClient,
    pub root: TreeNode,
    pub loaded_projects: HashMap<String, Vec<Value>>,
    pub commits: HashMap<String, Vec<Value>>,
    pub from_cache: bool,
}

/// Authenticate and load the group hierarchy, restoring from disk cache when
/// a valid cache for this URL exists.
pub async fn connect_and_load(url: &str, token: &str) -> Result<ConnectOutcome, AppError> {
    let url = url.trim();
    let token = token.trim();
    if url.is_empty() || token.is_empty() {
        return Err(AppError::EmptyCredentials);
    }

    let client = GitLabClient::connect(url, token).await?;
    let cache_mgr = CacheManager::new();

    if let Some(cache) = cache_mgr.load(url) {
        if let Ok(root) = CacheManager::parse_root(&cache) {
            return Ok(ConnectOutcome {
                client,
                root,
                loaded_projects: cache.loaded_projects,
                commits: cache.commits,
                from_cache: true,
            });
        }
        // Corrupt cache is treated as a miss and replaced below.
    }

    let groups = client.fetch_all_groups().await?;
    let root = client.build_group_tree(&groups);
    let _ = cache_mgr.save(url, &root, &HashMap::new(), &HashMap::new());

    Ok(ConnectOutcome {
        client,
        root,
        loaded_projects: HashMap::new(),
        commits: HashMap::new(),
        from_cache: false,
    })
}

/// Fetch direct projects for a group using an existing client.
pub async fn fetch_group_projects(
    client: GitLabClient,
    group_id: u64,
) -> Result<Vec<GitLabProject>, AppError> {
    client.fetch_group_projects(group_id).await
}

/// Fetch recent commits for a project using an existing client.
pub async fn fetch_commits(
    client: GitLabClient,
    project_id: u64,
    branch: String,
    per_page: usize,
) -> Result<Vec<GitLabCommit>, AppError> {
    client.fetch_commits(project_id, &branch, per_page).await
}

/// Load saved credentials and preferences from disk.
pub fn load_saved_config() -> Result<Option<SavedConfig>, AppError> {
    ConfigManager::new().load_optional()
}

/// Save credentials (keyring-first, base64 fallback).
pub fn save_credentials(url: &str, token: &str) -> Result<(), AppError> {
    ConfigManager::new().save_credentials(url, token)
}

/// Clear saved credentials.
pub fn clear_credentials() -> Result<(), AppError> {
    ConfigManager::new().clear()
}

/// Persist theme and language preferences.
pub fn save_preferences(theme: &str, language: &str) -> Result<(), AppError> {
    ConfigManager::new().save_preferences(theme, language)
}

/// Clear the disk cache.
pub fn clear_cache() -> Result<(), AppError> {
    CacheManager::new().clear()
}

/// Write the current session snapshot to the disk cache.
pub fn save_cache(
    url: &str,
    root: &TreeNode,
    loaded_projects: &HashMap<String, Vec<Value>>,
    commits: &HashMap<String, Vec<Value>>,
) -> Result<(), AppError> {
    CacheManager::new().save(url, root, loaded_projects, commits)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn connect_rejects_empty_input() {
        let err = connect_and_load("", "token").await.err().unwrap();
        assert_eq!(err, AppError::EmptyCredentials);
        let err = connect_and_load("http://localhost", "  ").await.err().unwrap();
        assert_eq!(err, AppError::EmptyCredentials);
    }

    #[tokio::test]
    async fn connect_returns_structured_network_error() {
        // Port 1 on localhost is almost certainly closed → connection refused.
        let err = connect_and_load("http://127.0.0.1:1", "token")
            .await
            .err()
            .unwrap();
        assert!(matches!(
            err,
            AppError::Network(_) | AppError::NetworkTimeout | AppError::Http(_)
        ));
    }
}
