use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::GitLabProject;
use std::sync::Mutex;
use tauri::State;

/// Fetch Projects for a specific Group (lazy-load on expand).
///
/// Uses the stored client from connect_gitlab instead of creating a new one.
/// Returns a flat list of Projects directly under the Group.
#[tauri::command]
pub async fn fetch_group_projects(
    group_id: u64,
    state: State<'_, Mutex<Option<GitLabClient>>>,
) -> Result<Vec<GitLabProject>, String> {
    let client = {
        let locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
        locked.as_ref().ok_or("未连接，请先连接 GitLab")?.clone()
    };
    client.fetch_group_projects(group_id).await
}