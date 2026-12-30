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

/// Result of re-fetching a single Project (metadata + recent commits).
#[derive(Clone)]
pub struct ProjectRefreshOutcome {
    pub project: GitLabProject,
    /// `None` when the Project has no default branch. A commit fetch error
    /// does not discard the freshly fetched Project metadata.
    pub commits: Option<Result<Vec<GitLabCommit>, AppError>>,
}

/// Authenticate and load the group hierarchy.
///
/// When `use_cache` is true, a valid on-disk cache for this URL is restored
/// instead of fetching the hierarchy. A forced refresh passes `false` so the
/// hierarchy is always fetched from the GitLab API.
pub async fn connect_and_load(
    url: &str,
    token: &str,
    use_cache: bool,
) -> Result<ConnectOutcome, AppError> {
    let url = url.trim();
    let token = token.trim();
    if url.is_empty() || token.is_empty() {
        return Err(AppError::EmptyCredentials);
    }

    let client = GitLabClient::connect(url, token).await?;
    let cache_mgr = CacheManager::new();

    if use_cache {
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
    }

    let groups = client.fetch_all_groups().await?;
    let root = client.build_group_tree(&groups);

    Ok(ConnectOutcome {
        client,
        root,
        loaded_projects: HashMap::new(),
        commits: HashMap::new(),
        from_cache: false,
    })
}

/// Re-fetch a single Project and, when it has a default branch, its recent
/// commits.
pub async fn refresh_project(
    client: GitLabClient,
    project_id: u64,
) -> Result<ProjectRefreshOutcome, AppError> {
    let project = client.fetch_project(project_id).await?;
    let branch = project
        .default_branch
        .as_deref()
        .map(str::trim)
        .filter(|branch| !branch.is_empty())
        .map(str::to_string);
    let commits = match branch {
        Some(branch) => Some(client.fetch_commits(project_id, &branch, 10).await),
        None => None,
    };
    Ok(ProjectRefreshOutcome { project, commits })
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
        let err = connect_and_load("", "token", false).await.err().unwrap();
        assert_eq!(err, AppError::EmptyCredentials);
        let err = connect_and_load("http://localhost", "  ", false)
            .await
            .err()
            .unwrap();
        assert_eq!(err, AppError::EmptyCredentials);
    }

    #[tokio::test]
    async fn connect_returns_structured_network_error() {
        // Port 1 on localhost is almost certainly closed → connection refused.
        let err = connect_and_load("http://127.0.0.1:1", "token", false)
            .await
            .err()
            .unwrap();
        assert!(matches!(
            err,
            AppError::Network(_) | AppError::NetworkTimeout | AppError::Http(_)
        ));
    }
}
