use crate::gitlab::models::{GitLabCommit, GitLabGroup, GitLabProject, TreeNode};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use serde_json::Value;
use std::collections::HashMap;

/// GitLab API client wrapping an async HTTP client with authentication headers.
#[derive(Clone)]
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
        // DEBUG: 加载所有 Group 日志
        eprintln!("[tes] client::fetch_all_groups: 开始请求 {}", self.base_url);
        let url = format!(
            "{}/api/v4/groups?all_available=true&per_page=100",
            self.base_url
        );
        let result = self.fetch_all_pages::<GitLabGroup>(&url).await;
        match &result {
            Ok(groups) => eprintln!("[tes] client::fetch_all_groups: 完成, 共 {} 个 Group", groups.len()),
            Err(e) => eprintln!("[tes] client::fetch_all_groups: 失败: {}", e),
        }
        result
    }

    /// Build a Group hierarchy tree from the flat group list.
    pub fn build_group_tree(&self, groups: &[GitLabGroup]) -> TreeNode {
        // DEBUG: 构建 Group 层级树日志
        eprintln!("[tes] client::build_group_tree: 输入 {} 个 Group, 开始构建...", groups.len());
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

        // Sort groups by path depth DESCENDING (deepest first).
        // Children must be processed before their parents because
        // group_map.remove() takes the node out of the map — when the
        // child looks up its parent, the parent must still be present.
        let mut sorted: Vec<&GitLabGroup> = groups.iter().collect();
        sorted.sort_by_key(|g| std::cmp::Reverse(g.full_path.matches('/').count()));

        for g in sorted {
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

        // DEBUG: 构建完成日志
        let root_child_count = root.children.len();
        eprintln!("[tes] client::build_group_tree: 完成, 根节点下有 {} 个顶层 Group, 剩余未挂载到 parent 的 Group: {} 个", root_child_count, group_map.len());
        root
    }

    /// Fetch all Projects directly under a Group.
    pub async fn fetch_group_projects(
        &self,
        group_id: u64,
    ) -> Result<Vec<GitLabProject>, String> {
        // DEBUG: 加载 Group 下 Project 日志
        eprintln!("[tes] client::fetch_group_projects: group_id={}", group_id);
        let url = format!(
            "{}/api/v4/groups/{}/projects?per_page=100&include_subgroups=false",
            self.base_url, group_id
        );
        eprintln!("[tes] client::fetch_group_projects: URL={}", url);
        let result = self.fetch_all_pages::<GitLabProject>(&url).await;
        match &result {
            Ok(projects) => eprintln!("[tes] client::fetch_group_projects: group_id={} 完成, 共 {} 个 Project", group_id, projects.len()),
            Err(e) => eprintln!("[tes] client::fetch_group_projects: group_id={} 失败: {}", group_id, e),
        }
        result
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
        // DEBUG: 分页请求日志
        eprintln!("[tes] client::fetch_all_pages: 开始分页请求 base_url={}", url);
        let mut all: Vec<T> = vec![];
        let mut page = 1;

        loop {
            let paged_url = format!("{}&page={}", url, page);
            eprintln!("[tes] client::fetch_all_pages: 请求第 {} 页...", page);
            let resp = self.http.get(&paged_url).send().await.map_err(|e| {
                if e.is_timeout() {
                    "网络超时：GitLab API 请求超时".to_string()
                } else {
                    format!("网络错误: {}", e)
                }
            })?;

            let status = resp.status().as_u16();
            eprintln!("[tes] client::fetch_all_pages: 第 {} 页 HTTP {}", page, status);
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
            let count = items.len();
            all.extend(items);
            eprintln!("[tes] client::fetch_all_pages: 第 {} 页解析 {} 条, 累计 {} 条, 共 {} 页", page, count, all.len(), total_pages);

            if page >= total_pages {
                break;
            }
            page += 1;
        }

        eprintln!("[tes] client::fetch_all_pages: 分页完成, 总计 {} 条", all.len());
        Ok(all)
    }
}