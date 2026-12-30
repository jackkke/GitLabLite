use crate::error::AppError;
use crate::gitlab::models::{
    GitLabCommit, GitLabGroup, GitLabProject, TreeNode, sort_nodes,
};
use reqwest::header::{HeaderMap, HeaderValue, ACCEPT, USER_AGENT};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Duration;

/// GitLab API client wrapping an async HTTP client with authentication headers.
#[derive(Clone)]
pub struct GitLabClient {
    http: reqwest::Client,
    base_url: String,
}

/// Map a GitLab HTTP status code to a localized-error code.
pub fn map_status(status: u16) -> AppError {
    match status {
        401 => AppError::AuthFailed,
        403 => AppError::Forbidden,
        other => AppError::Http(other),
    }
}

/// Map a reqwest transport error to a structured application error.
pub fn map_reqwest_error(err: reqwest::Error) -> AppError {
    if err.is_timeout() {
        AppError::NetworkTimeout
    } else {
        AppError::Network(err.to_string())
    }
}

impl GitLabClient {
    /// Create a new client and verify authentication.
    ///
    /// Makes a test call to `/api/v4/user` to validate the token.
    pub async fn connect(url: &str, token: &str) -> Result<Self, AppError> {
        Self::connect_with_timeout(url, token, Duration::from_secs(30)).await
    }

    pub(crate) async fn connect_with_timeout(
        url: &str,
        token: &str,
        timeout: Duration,
    ) -> Result<Self, AppError> {
        let base_url = url.trim().trim_end_matches('/').to_string();
        if base_url.is_empty() || token.is_empty() {
            return Err(AppError::EmptyCredentials);
        }

        let mut headers = HeaderMap::new();
        headers.insert(
            "PRIVATE-TOKEN",
            HeaderValue::from_str(token)
                .map_err(|e| AppError::InvalidTokenFormat(e.to_string()))?,
        );
        headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
        headers.insert(
            USER_AGENT,
            HeaderValue::from_static("gitlab-browser-pure-rust/0.1.0"),
        );

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(timeout)
            .build()
            .map_err(map_reqwest_error)?;

        // Verify token by fetching user info
        let verify_url = format!("{}/api/v4/user", base_url);
        let resp = http
            .get(&verify_url)
            .send()
            .await
            .map_err(map_reqwest_error)?;

        let status = resp.status().as_u16();
        if status != 200 {
            return Err(map_status(status));
        }

        Ok(GitLabClient { http, base_url })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Fetch all visible Groups using pagination.
    pub async fn fetch_all_groups(&self) -> Result<Vec<GitLabGroup>, AppError> {
        let url = format!(
            "{}/api/v4/groups?all_available=true&per_page=100",
            self.base_url
        );
        self.fetch_all_pages::<GitLabGroup>(&url).await
    }

    /// Build a Group hierarchy tree from the flat group list.
    pub fn build_group_tree(&self, groups: &[GitLabGroup]) -> TreeNode {
        let mut root = TreeNode::root();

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
            if let Some(node) = group_map.remove(&g.id) {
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
        }

        sort_nodes(&mut root.children);
        root
    }

    /// Fetch all Projects directly under a Group.
    pub async fn fetch_group_projects(
        &self,
        group_id: u64,
    ) -> Result<Vec<GitLabProject>, AppError> {
        let url = format!(
            "{}/api/v4/groups/{}/projects?per_page=100&include_subgroups=false",
            self.base_url, group_id
        );
        self.fetch_all_pages::<GitLabProject>(&url).await
    }

    /// Fetch a single Project's current metadata.
    pub async fn fetch_project(&self, project_id: u64) -> Result<GitLabProject, AppError> {
        let url = format!("{}/api/v4/projects/{}", self.base_url, project_id);
        let resp = self
            .http
            .get(&url)
            .send()
            .await
            .map_err(map_reqwest_error)?;

        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(map_status(status));
        }

        resp.json::<GitLabProject>()
            .await
            .map_err(|e| AppError::Parse(e.to_string()))
    }

    /// Fetch recent commits for a Project on a given branch.
    pub async fn fetch_commits(
        &self,
        project_id: u64,
        branch: &str,
        per_page: usize,
    ) -> Result<Vec<GitLabCommit>, AppError> {
        let url = format!(
            "{}/api/v4/projects/{}/repository/commits",
            self.base_url, project_id
        );
        let resp = self
            .http
            .get(&url)
            .query(&[
                ("ref_name", branch.to_string()),
                ("per_page", per_page.to_string()),
            ])
            .send()
            .await
            .map_err(map_reqwest_error)?;

        let status = resp.status().as_u16();
        if !(200..300).contains(&status) {
            return Err(map_status(status));
        }

        resp.json::<Vec<GitLabCommit>>()
            .await
            .map_err(|e| AppError::Parse(e.to_string()))
    }

    // ── Helpers ──────────────────────────────────────────────────

    async fn fetch_all_pages<T: serde::de::DeserializeOwned>(
        &self,
        url: &str,
    ) -> Result<Vec<T>, AppError> {
        let mut all: Vec<T> = vec![];
        let mut page = 1;

        loop {
            let paged_url = format!("{}&page={}", url, page);
            let resp = self
                .http
                .get(&paged_url)
                .send()
                .await
                .map_err(map_reqwest_error)?;

            let status = resp.status().as_u16();
            if !(200..300).contains(&status) {
                return Err(map_status(status));
            }

            let total_pages: usize = resp
                .headers()
                .get("x-total-pages")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(1);

            let items: Vec<T> = resp
                .json()
                .await
                .map_err(|e| AppError::Parse(e.to_string()))?;
            all.extend(items);

            if page >= total_pages {
                break;
            }
            page += 1;
        }

        Ok(all)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gitlab::models::sort_nodes;

    fn group(id: u64, name: &str, full_path: &str, parent_id: Option<u64>) -> GitLabGroup {
        GitLabGroup {
            id,
            name: name.to_string(),
            full_path: full_path.to_string(),
            path: name.to_string(),
            parent_id,
            visibility: "private".to_string(),
            web_url: format!("https://gitlab.example.com/groups/{}", full_path),
            description: None,
        }
    }

    #[test]
    fn build_group_tree_nests_children_correctly() {
        let client = GitLabClient {
            http: reqwest::Client::new(),
            base_url: "https://gitlab.example.com".to_string(),
        };
        let groups = vec![
            group(1, "zeta", "zeta", None),
            group(2, "Alpha", "zeta/Alpha", Some(1)),
            group(3, "beta", "zeta/beta", Some(1)),
            group(4, "root", "root", None),
        ];
        let tree = client.build_group_tree(&groups);
        assert_eq!(tree.node_type, "root");
        let labels: Vec<&str> = tree.children.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(labels, vec!["root", "zeta"]);
        let zeta = tree.children.iter().find(|n| n.key == "group-1").unwrap();
        let child_labels: Vec<&str> = zeta.children.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(child_labels, vec!["Alpha", "beta"]);
        assert!(!zeta.children_loaded);
        assert!(zeta.children.iter().all(|n| n.node_type == "group"));
    }

    #[test]
    fn build_group_tree_puts_orphans_at_root() {
        let client = GitLabClient {
            http: reqwest::Client::new(),
            base_url: "https://gitlab.example.com".to_string(),
        };
        let groups = vec![group(5, "orphan", "orphan", Some(999))];
        let tree = client.build_group_tree(&groups);
        assert_eq!(tree.children.len(), 1);
        assert_eq!(tree.children[0].key, "group-5");
    }

    #[test]
    fn sort_nodes_orders_groups_first_then_alphabetical_case_insensitive() {
        let mut nodes = vec![
            TreeNode::project(1, "zeta", "g/zeta", Value::Null),
            TreeNode::group(2, "beta", "beta", Value::Null),
            TreeNode::project(3, "Alpha", "g/Alpha", Value::Null),
            TreeNode::group(4, "alpha", "alpha", Value::Null),
        ];
        sort_nodes(&mut nodes);
        let labels: Vec<&str> = nodes.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(labels, vec!["alpha", "beta", "Alpha", "zeta"]);
    }

    #[test]
    fn status_mapping_covers_auth_forbidden_and_generic() {
        assert_eq!(map_status(401), AppError::AuthFailed);
        assert_eq!(map_status(403), AppError::Forbidden);
        assert_eq!(map_status(500), AppError::Http(500));
    }

    async fn spawn_status_server(status_line: &'static str) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((mut socket, _)) = listener.accept().await else {
                    break;
                };
                tokio::spawn(async move {
                    let mut buf = [0u8; 1024];
                    let _ = tokio::io::AsyncReadExt::read(&mut socket, &mut buf).await;
                    let response = format!(
                        "HTTP/1.1 {status_line}\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n[]"
                    );
                    let _ = tokio::io::AsyncWriteExt::write_all(&mut socket, response.as_bytes()).await;
                });
            }
        });
        format!("http://{}", addr)
    }

    #[tokio::test]
    async fn connect_maps_401_and_403() {
        let base = spawn_status_server("401 Unauthorized").await;
        let err = GitLabClient::connect(&base, "bad-token").await.err().unwrap();
        assert_eq!(err, AppError::AuthFailed);

        let base = spawn_status_server("403 Forbidden").await;
        let err = GitLabClient::connect(&base, "bad-token").await.err().unwrap();
        assert_eq!(err, AppError::Forbidden);
    }

    #[tokio::test]
    async fn connect_maps_generic_http_error() {
        let base = spawn_status_server("500 Internal Server Error").await;
        let err = GitLabClient::connect(&base, "token").await.err().unwrap();
        assert_eq!(err, AppError::Http(500));
    }

    #[tokio::test]
    async fn connect_maps_timeout() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            loop {
                let Ok((_socket, _)) = listener.accept().await else {
                    break;
                };
                // Keep socket open without responding to trigger a timeout.
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        });
        let base = format!("http://{}", addr);
        let err = GitLabClient::connect_with_timeout(&base, "token", Duration::from_millis(50))
            .await
            .err()
            .unwrap();
        assert_eq!(err, AppError::NetworkTimeout);
    }

    #[tokio::test]
    async fn connect_requires_url_and_token() {
        assert_eq!(
            GitLabClient::connect("", "token").await.err().unwrap(),
            AppError::EmptyCredentials
        );
        assert_eq!(
            GitLabClient::connect("http://localhost", "").await.err().unwrap(),
            AppError::EmptyCredentials
        );
    }

    #[tokio::test]
    async fn fetch_commits_maps_forbidden() {
        let base = spawn_status_server("403 Forbidden").await;
        let http = reqwest::Client::builder()
            .default_headers({
                let mut h = HeaderMap::new();
                h.insert("PRIVATE-TOKEN", HeaderValue::from_static("token"));
                h
            })
            .build()
            .unwrap();
        let client = GitLabClient {
            http,
            base_url: base,
        };
        let err = client.fetch_commits(1, "main", 10).await.err().unwrap();
        assert_eq!(err, AppError::Forbidden);
    }
}
