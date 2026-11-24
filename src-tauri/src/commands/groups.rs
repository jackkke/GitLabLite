use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::GitLabProject;

/// Fetch Projects for a specific Group (lazy-load on expand).
///
/// Returns a flat list of Projects directly under the Group.
#[tauri::command]
pub async fn fetch_group_projects(
    url: String,
    token: String,
    group_id: u64,
) -> Result<Vec<GitLabProject>, String> {
    let client = GitLabClient::connect(&url, &token).await?;
    client.fetch_group_projects(group_id).await
}