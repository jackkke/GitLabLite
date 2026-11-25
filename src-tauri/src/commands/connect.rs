use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::TreeNode;
use std::sync::Mutex;
use tauri::State;

/// Authenticate with GitLab and store the client in managed state.
///
/// Does NOT fetch groups — use this when the tree is already loaded from cache
/// but the managed state needs a valid client for subsequent API calls
/// (e.g. fetch_group_projects, fetch_commits).
#[tauri::command]
pub async fn init_client(
    url: String,
    token: String,
    state: State<'_, Mutex<Option<GitLabClient>>>,
) -> Result<(), String> {
    let client = GitLabClient::connect(&url, &token).await?;
    let mut locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
    *locked = Some(client);
    Ok(())
}

/// Connect to a GitLab instance and load the Group hierarchy.
///
/// Returns the root TreeNode with all Groups nested by parent-child relationships.
/// Projects are NOT loaded — they will be lazy-loaded on expand.
/// The authenticated client is stored in Tauri managed state for reuse.
#[tauri::command]
pub async fn connect_gitlab(
    url: String,
    token: String,
    state: State<'_, Mutex<Option<GitLabClient>>>,
) -> Result<TreeNode, String> {
    let client = GitLabClient::connect(&url, &token).await?;
    let groups = client.fetch_all_groups().await?;
    let root = client.build_group_tree(&groups);

    // Store client for reuse by subsequent commands
    let mut locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
    *locked = Some(client);

    Ok(root)
}