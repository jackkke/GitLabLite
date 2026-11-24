use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::TreeNode;

/// Connect to a GitLab instance and load the Group hierarchy.
///
/// Returns the root TreeNode with all Groups nested by parent-child relationships.
/// Projects are NOT loaded — they will be lazy-loaded on expand.
#[tauri::command]
pub async fn connect_gitlab(url: String, token: String) -> Result<TreeNode, String> {
    let client = GitLabClient::connect(&url, &token).await?;
    let groups = client.fetch_all_groups().await?;
    let root = client.build_group_tree(&groups);
    Ok(root)
}