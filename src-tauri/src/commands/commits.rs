use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::GitLabCommit;
use std::sync::Mutex;
use tauri::State;

/// Fetch recent commits for a Project.
///
/// Uses the stored client from connect_gitlab instead of creating a new one.
/// Returns up to `per_page` commits on the specified branch.
#[tauri::command]
pub async fn fetch_commits(
    project_id: u64,
    branch: String,
    per_page: Option<usize>,
    state: State<'_, Mutex<Option<GitLabClient>>>,
) -> Result<Vec<GitLabCommit>, String> {
    let client = {
        let locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
        locked.as_ref().ok_or("未连接，请先连接 GitLab")?.clone()
    };
    client
        .fetch_commits(project_id, &branch, per_page.unwrap_or(10))
        .await
}