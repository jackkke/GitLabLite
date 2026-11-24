use crate::gitlab::models::{GitLabCommit, GitLabGroup, GitLabProject, TreeNode};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use serde_json::Value;
use std::collections::HashMap;

/// GitLab API client wrapping an async HTTP client with authentication headers.
pub struct GitLabClient {
    http: reqwest::Client,
    base_url: String,
}

impl GitLabClient {
    /// Create a new client and verify authentication.
    ///
    /// Makes a test call to `/api/v4/user` to validate the token.
    pub async fn connect(url: &str, token: &str) -> Result<Self, String> {
        let base_url = url.trim_end_matches('/').to_string();
        if base_url.is_empty() || token.is_empty() {
            return Err("GitLab URL 和 Token 不能为空".to_string());
        }

        let mut headers = HeaderMap::new();
        headers.insert(
            "PRIVATE-TOKEN",
            HeaderValue::from_str(token).map_err(|e| format!("无效的 Token: {}", e))?,
        );
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("gitlab-browser-tauri/0.1.0"),
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .map_err(|e| format!("创建 HTTP 客户端失败: {}", e))?;

        // Verify token by fetching user info
        let verify_url = format!("{}/api/v4/user", base_url);
        let resp = http.get(&verify_url).send().await.map_err(|e| {
            if e.is_timeout() {
                "网络超时：无法连接到 GitLab，请检查地址和网络".to_string()
            } else if e.is_connect() {
                format!("网络错误：无法连接 {}，请检查地址是否正确", base_url)
            } else {
                format!("网络错误: {}", e)
            }
        })?;

        match resp.status().as_u16() {
            200 => {} // success
            401 => return Err("认证失败：请检查 Token 是否有效且具有 read_api 权限".to_string()),
            403 => return Err("权限不足：Token 需要至少 read_api 权限".to_string()),
            s => return Err(format!("连接失败: HTTP {}", s)),
        }

        Ok(GitLabClient { http, base_url })
    }

    /// Fetch all visible Groups using pagination.
    pub async fn fetch_all_groups(&self) -> Result<Vec<GitLabGroup>, String> {
        let url = format!(
            "{}/api/v4/groups?all_available=true&per_page=100",
            self.base_url
        );
        self.fetch_all_pages::<GitLabGroup>(&url).await
    }

    /// Build a Group hierarchy tree from the flat group list.
    pub fn build_group_tree(&self, groups: &[GitLabGroup]) -> TreeNode {
        let mut root = TreeNode {
            key: "root".to_string(),
            label: "root".to_string(),
            node_type: "root".to_string(),
            full_path: String::new(),
            is_leaf: false,
            children_loaded: false,
            children: vec![],
            raw_data: Value::Null,
        };

        let mut group_map: HashMap<u64, TreeNode> = HashMap::new();
        for g in groups {
            let raw = serde_json::to_value(g).unwrap_or(Value::Null);
            let node = TreeNode::group(g.id, &g.name, &g.full_path, raw);
            group_map.insert(g.id, node);
        }

        for g in groups {
            let node = group_map.remove(&g.id).unwrap();
            if let Some(parent_id) = g.parent_id {
                if let Some(parent) = group_map.get_mut(&parent_id) {
                    parent.children.push(node);
                } else {
                    root.children.push(node);
                }
            } else {
                root.children.push(node);
            }
        }

        root
    }

    /// Fetch all Projects directly under a Group.
    pub async fn fetch_group_projects(
        &self,
        group_id: u64,
    ) -> Result<Vec<GitLabProject>, String> {
        let url = format!(
            "{}/api/v4/groups/{}/projects?per_page=100&include_subgroups=false",
            self.base_url, group_id
        );
        self.fetch_all_pages::<GitLabProject>(&url).await
    }

    /// Fetch recent commits for a Project on a given branch.
    pub async fn fetch_commits(
        &self,
        project_id: u64,
        branch: &str,
        per_page: usize,
    ) -> Result<Vec<GitLabCommit>, String> {
        let url = format!(
            "{}/api/v4/projects/{}/repository/commits?ref_name={}&per_page={}",
            self.base_url, project_id, branch, per_page
        );
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(|e| format!("网络错误: {}", e))?;

        if !resp.status().is_success() {
            return Err(format!("获取提交记录失败: HTTP {}", resp.status()));
        }

        let commits: Vec<GitLabCommit> = resp
            .json()
            .await
            .map_err(|e| format!("解析提交记录失败: {}", e))?;
        Ok(commits)
    }

    // ── Helpers ──────────────────────────────────────────────────

    async fn fetch_all_pages<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
    ) -> Result<Vec<T>, String> {
        let mut all: Vec<T> = vec![];
        let mut page = 1;

        loop {
            let paged_url = format!("{}&page={}", url, page);
            let resp = self.http.get(&paged_url).send().await.map_err(|e| {
                if e.is_timeout() {
                    "网络超时：GitLab API 请求超时".to_string()
                } else {
                    format!("网络错误: {}", e)
                }
            })?;

            let status = resp.status().as_u16();
            if status == 401 {
                return Err("认证失败：Token 可能已过期".to_string());
            }
            if status == 403 {
                return Err("权限不足：Token 缺少必要的访问权限".to_string());
            }
            if !resp.status().is_success() {
                return Err(format!("API 请求失败: HTTP {}", status));
            }

            let total_pages: usize = resp
                .headers()
                .get("x-total-pages")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);

            let items: Vec<T> = resp.json().await.map_err(|e| format!("解析数据失败: {}", e))?;
            all.extend(items);

            if page >= total_pages {
                break;
            }
            page += 1;
        }

        Ok(all)
    }

    /// Count groups and projects in the tree recursively.
    pub fn count_stats(root: &TreeNode) -> (usize, usize) {
        let mut groups = 0;
        let mut projects = 0;
        Self::count_recursive(root, &mut groups, &mut projects);
        (groups, projects)
    }

    fn count_recursive(node: &TreeNode, groups: &mut usize, projects: &mut usize) {
        match node.node_type.as_str() {
            "group" => *groups += 1,
            "project" => *projects += 1,
            _ => {}
        }
        for child in &node.children {
            Self::count_recursive(child, groups, projects);
        }
    }
}