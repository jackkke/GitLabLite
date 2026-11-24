use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::GitLabCommit;

/// Fetch recent commits for a Project.
///
/// Returns up to `per_page` commits on the specified branch.
#[tauri::command]
pub async fn fetch_commits(
    url: String,
    token: String,
    project_id: u64,
    branch: String,
    per_page: Option<usize>,
) -> Result<Vec<GitLabCommit>, String> {
    let client = GitLabClient::connect(&url, &token).await?;
    client
        .fetch_commits(project_id, &branch, per_page.unwrap_or(10))
        .await
}