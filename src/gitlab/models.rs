use serde::{Deserialize, Serialize};

/// Raw GitLab Group from API response (GET /groups)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GitLabNamespace {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub full_path: Option<String>,
}

/// GitLab Commit from API response (GET /projects/:id/repository/commits)
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GitLabCommit {
    pub short_id: String,
    pub title: String,
    pub author_name: String,
    #[serde(default)]
    pub committed_date: Option<String>,
    #[serde(default)]
    pub web_url: Option<String>,
}

/// Tree node used by the UI and the disk cache.
/// Represents a Group or Project in the hierarchy tree.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TreeNode {
    /// Unique key (format: "group-123" or "project-456")
    pub key: String,
    /// Display label
    pub label: String,
    /// "group" or "project" (or "root" for the synthetic root)
    pub node_type: String,
    /// Full path for display/search
    pub full_path: String,
    /// Whether this node is a leaf. Groups are never leaf because they can
    /// load projects on expand.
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

impl TreeNode {
    /// Synthetic root node holding the top-level Groups.
    pub fn root() -> Self {
        TreeNode {
            key: "root".to_string(),
            label: "root".to_string(),
            node_type: "root".to_string(),
            full_path: String::new(),
            is_leaf: false,
            children_loaded: true,
            children: vec![],
            raw_data: serde_json::Value::Null,
        }
    }

    /// Create a Group node (not a leaf — can expand to load Projects)
    pub fn group(id: u64, name: &str, full_path: &str, raw_data: serde_json::Value) -> Self {
        TreeNode {
            key: format!("group-{}", id),
            label: name.to_string(),
            node_type: "group".to_string(),
            full_path: full_path.to_string(),
            is_leaf: false,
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

    pub fn is_group(&self) -> bool {
        self.node_type == "group"
    }

    pub fn is_project(&self) -> bool {
        self.node_type == "project"
    }
}

/// Sort tree children recursively: groups first, then projects, each
/// alphabetically and case-insensitively by label.
pub fn sort_nodes(nodes: &mut [TreeNode]) {
    nodes.sort_by(|a, b| {
        let a_group = a.node_type == "group";
        let b_group = b.node_type == "group";
        if a_group != b_group {
            return if a_group {
                std::cmp::Ordering::Less
            } else {
                std::cmp::Ordering::Greater
            };
        }
        a.label
            .to_lowercase()
            .cmp(&b.label.to_lowercase())
            .then_with(|| a.label.cmp(&b.label))
    });
    for node in nodes.iter_mut() {
        sort_nodes(&mut node.children);
    }
}
