use serde::{Deserialize, Serialize};

/// Raw GitLab Group from API response (GET /groups)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabGroup {
    pub id: u64,
    pub name: String,
    pub full_path: String,
    pub path: String,
    pub parent_id: Option<u64>,
    pub visibility: String,
    pub web_url: String,
    #[serde(default)]
    pub description: Option<String>,
}

/// Raw GitLab Project from API response (GET /groups/:id/projects)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabProject {
    pub id: u64,
    pub name: String,
    pub name_with_namespace: String,
    pub path: String,
    pub path_with_namespace: String,
    #[serde(default)]
    pub default_branch: Option<String>,
    #[serde(default)]
    pub last_activity_at: Option<String>,
    pub http_url_to_repo: String,
    #[serde(default)]
    pub ssh_url_to_repo: Option<String>,
    pub web_url: String,
    #[serde(default)]
    pub visibility: Option<String>,
    #[serde(default)]
    pub namespace: Option<GitLabNamespace>,
}

/// Namespace info within a Project
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabNamespace {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub full_path: Option<String>,
}

/// GitLab Commit from API response (GET /projects/:id/repository/commits)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabCommit {
    pub short_id: String,
    pub title: String,
    pub author_name: String,
    #[serde(default)]
    pub committed_date: Option<String>,
    #[serde(default)]
    pub web_url: Option<String>,
}

/// Tree node sent to the Vue frontend via Tauri command.
/// Represents a Group or Project in the hierarchy tree.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    /// Unique key for NTree (format: "group-123" or "project-456")
    pub key: String,
    /// Display label
    pub label: String,
    /// "group" or "project"
    pub node_type: String,
    /// Full path for display/search
    pub full_path: String,
    /// Whether this node is a leaf (no children). Groups are never leaf
    /// because they can have projects loaded on expand.
    pub is_leaf: bool,
    /// For groups: whether Projects have been loaded
    #[serde(default)]
    pub children_loaded: bool,
    /// Child tree nodes (subgroups or loaded projects)
    #[serde(default)]
    pub children: Vec<TreeNode>,
    /// Raw API data for detail display — serialized as JSON value
    #[serde(default)]
    pub raw_data: serde_json::Value,
}

#[allow(dead_code)]
impl TreeNode {
    /// Create a Group node (not a leaf — can expand to load Projects)
    pub fn group(id: u64, name: &str, full_path: &str, raw_data: serde_json::Value) -> Self {
        TreeNode {
            key: format!("group-{}", id),
            label: name.to_string(),
            node_type: "group".to_string(),
            full_path: full_path.to_string(),
            is_leaf: false, // Groups can always be expanded to load Projects
            children_loaded: false,
            children: vec![],
            raw_data,
        }
    }

    /// Create a Project node (always a leaf)
    pub fn project(id: u64, name: &str, full_path: &str, raw_data: serde_json::Value) -> Self {
        TreeNode {
            key: format!("project-{}", id),
            label: name.to_string(),
            node_type: "project".to_string(),
            full_path: full_path.to_string(),
            is_leaf: true,
            children_loaded: false,
            children: vec![],
            raw_data,
        }
    }
}