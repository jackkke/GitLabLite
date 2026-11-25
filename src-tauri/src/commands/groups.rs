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
    // DEBUG: 加载 Group 下的 Project 日志
    eprintln!("[tes] fetch_group_projects: group_id={}", group_id);

    let client = {
        let locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
        locked.as_ref().ok_or("未连接，请先连接 GitLab")?.clone()
    };

    eprintln!("[tes] fetch_group_projects: 开始请求 group_id={} 的 Project...", group_id);
    let result = client.fetch_group_projects(group_id).await;
    match &result {
        Ok(projects) => eprintln!("[tes] fetch_group_projects: group_id={} 加载完成, 共 {} 个 Project", group_id, projects.len()),
        Err(e) => eprintln!("[tes] fetch_group_projects: group_id={} 加载失败: {}", group_id, e),
    }
    result
}