use crate::gitlab::client::GitLabClient;
use crate::gitlab::models::TreeNode;
use std::sync::Mutex;
use tauri::State;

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
    // DEBUG: 连接日志
    eprintln!("[tes] connect_gitlab: 开始连接 URL={}", url);

    let client = GitLabClient::connect(&url, &token).await?;
    eprintln!("[tes] connect_gitlab: Token 验证通过");

    eprintln!("[tes] connect_gitlab: 开始加载所有 Group...");
    let groups = client.fetch_all_groups().await?;
    eprintln!("[tes] connect_gitlab: 加载完成, 共 {} 个 Group", groups.len());

    eprintln!("[tes] connect_gitlab: 开始构建 Group 层级树...");
    let root = client.build_group_tree(&groups);
    eprintln!("[tes] connect_gitlab: 层级树构建完成, 根节点子节点数={}", root.children.len());

    // Store client for reuse by subsequent commands
    let mut locked = state.lock().map_err(|e| format!("状态锁获取失败: {}", e))?;
    *locked = Some(client);
    eprintln!("[tes] connect_gitlab: Client 已存入 managed state");

    Ok(root)
}