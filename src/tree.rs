use crate::gitlab::models::{GitLabProject, TreeNode, sort_nodes};
use serde_json::Value;
use std::collections::{HashMap, HashSet};

/// A flattened row ready for virtualized tree rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct TreeRow {
    pub key: String,
    pub label: String,
    pub full_path: String,
    pub node_type: String,
    pub depth: usize,
    pub has_children: bool,
    pub expanded: bool,
    pub loading: bool,
}

/// Extract the numeric ID from keys like "group-123" or "project-456".
pub fn extract_id(key: &str) -> Option<u64> {
    key.rsplit('-').next()?.parse::<u64>().ok()
}

/// Find a node by key anywhere in the tree (including the root itself).
pub fn find_node<'a>(node: &'a TreeNode, key: &str) -> Option<&'a TreeNode> {
    if node.key == key {
        return Some(node);
    }
    for child in &node.children {
        if let Some(found) = find_node(child, key) {
            return Some(found);
        }
    }
    None
}

/// Mutable variant of [`find_node`].
pub fn find_node_mut<'a>(node: &'a mut TreeNode, key: &str) -> Option<&'a mut TreeNode> {
    if node.key == key {
        return Some(node);
    }
    for child in &mut node.children {
        if let Some(found) = find_node_mut(child, key) {
            return Some(found);
        }
    }
    None
}

/// Collect keys of all descendants (not including `node` itself).
pub fn collect_descendant_keys(node: &TreeNode) -> Vec<String> {
    let mut keys = Vec::new();
    fn walk(node: &TreeNode, keys: &mut Vec<String>) {
        for child in &node.children {
            keys.push(child.key.clone());
            walk(child, keys);
        }
    }
    walk(node, &mut keys);
    keys
}

/// Recursively collapse a node: remove its key and all descendant keys from `expanded`.
pub fn collapse_recursive(root: &TreeNode, key: &str, expanded: &mut HashSet<String>) {
    expanded.remove(key);
    if let Some(node) = find_node(root, key) {
        for descendant in collect_descendant_keys(node) {
            expanded.remove(&descendant);
        }
    }
}

/// Collect all leaf Group nodes under `node` (groups with no subgroup children).
pub fn collect_leaf_groups<'a>(node: &'a TreeNode) -> Vec<&'a TreeNode> {
    fn walk<'a>(node: &'a TreeNode, leaves: &mut Vec<&'a TreeNode>) {
        if node.node_type == "root" {
            for child in &node.children {
                if child.is_group() {
                    walk(child, leaves);
                }
            }
            return;
        }
        if !node.is_group() {
            return;
        }
        let subgroups: Vec<&TreeNode> = node.children.iter().filter(|c| c.is_group()).collect();
        if subgroups.is_empty() {
            leaves.push(node);
        } else {
            for subgroup in subgroups {
                walk(subgroup, leaves);
            }
        }
    }
    let mut leaves = Vec::new();
    walk(node, &mut leaves);
    leaves
}

/// Recursively count groups and projects in a list of nodes.
pub fn count_nodes(nodes: &[TreeNode]) -> (usize, usize) {
    let mut groups = 0;
    let mut projects = 0;
    fn walk(nodes: &[TreeNode], groups: &mut usize, projects: &mut usize) {
        for n in nodes {
            if n.is_group() {
                *groups += 1;
            } else if n.is_project() {
                *projects += 1;
            }
            walk(&n.children, groups, projects);
        }
    }
    walk(nodes, &mut groups, &mut projects);
    (groups, projects)
}

/// Filter the tree by keyword (case-insensitive substring of label or full path),
/// keeping ancestors of matching nodes. Matches the previous UI behavior:
/// a matching node with no matching children keeps its original children.
pub fn filter_tree(nodes: &[TreeNode], keyword: &str) -> Vec<TreeNode> {
    let kw = keyword.trim().to_lowercase();
    if kw.is_empty() {
        return nodes.to_vec();
    }
    let mut result = Vec::new();
    for node in nodes {
        let name_match = node.label.to_lowercase().contains(&kw);
        let path_match = node.full_path.to_lowercase().contains(&kw);
        let filtered_children = if node.children.is_empty() {
            Vec::new()
        } else {
            filter_tree(&node.children, &kw)
        };
        let child_matches = !filtered_children.is_empty();
        if name_match || path_match || child_matches {
            let mut copy = node.clone();
            copy.children = if child_matches {
                filtered_children
            } else {
                node.children.clone()
            };
            result.push(copy);
        }
    }
    result
}

/// Collect ancestor keys for every node matching `keyword` (plus matching
/// groups themselves when they have children) so search can auto-expand paths.
pub fn find_ancestor_keys_of_matches(nodes: &[TreeNode], keyword: &str) -> Vec<String> {
    let kw = keyword.trim().to_lowercase();
    if kw.is_empty() {
        return Vec::new();
    }
    let mut keys: Vec<String> = Vec::new();
    fn walk(nodes: &[TreeNode], keyword: &str, ancestors: &[String], keys: &mut Vec<String>) {
        for node in nodes {
            let matches = node.label.to_lowercase().contains(keyword)
                || node.full_path.to_lowercase().contains(keyword);
            if matches {
                for ancestor in ancestors {
                    if !keys.contains(ancestor) {
                        keys.push(ancestor.clone());
                    }
                }
                if !node.children.is_empty() && !keys.contains(&node.key) {
                    keys.push(node.key.clone());
                }
            }
            if !node.children.is_empty() {
                let mut next = ancestors.to_vec();
                next.push(node.key.clone());
                walk(&node.children, keyword, &next, keys);
            }
        }
    }
    walk(nodes, &kw, &[], &mut keys);
    keys
}

/// Compute the visible rows for the tree, honoring expansion state and search.
pub fn visible_rows(
    root: &TreeNode,
    expanded: &HashSet<String>,
    search: &str,
    loading_groups: &HashSet<u64>,
    loading_projects: &HashSet<u64>,
) -> Vec<TreeRow> {
    let mut rows = Vec::new();
    let keyword = search.trim();
    if !keyword.is_empty() {
        let filtered = filter_tree(&root.children, keyword);
        fn walk_filtered(
            nodes: &[TreeNode],
            depth: usize,
            loading_groups: &HashSet<u64>,
            loading_projects: &HashSet<u64>,
            rows: &mut Vec<TreeRow>,
        ) {
            for node in nodes {
                let has_children = !node.children.is_empty();
                let id = extract_id(&node.key);
                let is_loading = if node.is_group() {
                    id.map(|id| loading_groups.contains(&id)).unwrap_or(false)
                } else {
                    id.map(|id| loading_projects.contains(&id)).unwrap_or(false)
                };
                rows.push(TreeRow {
                    key: node.key.clone(),
                    label: node.label.clone(),
                    full_path: node.full_path.clone(),
                    node_type: node.node_type.clone(),
                    depth,
                    has_children,
                    expanded: true,
                    loading: is_loading,
                });
                walk_filtered(
                    &node.children,
                    depth + 1,
                    loading_groups,
                    loading_projects,
                    rows,
                );
            }
        }
        walk_filtered(
            &filtered,
            0,
            loading_groups,
            loading_projects,
            &mut rows,
        );
        return rows;
    }

    fn walk(
        nodes: &[TreeNode],
        depth: usize,
        expanded: &HashSet<String>,
        loading_groups: &HashSet<u64>,
        loading_projects: &HashSet<u64>,
        rows: &mut Vec<TreeRow>,
    ) {
        for node in nodes {
            let is_expanded = expanded.contains(&node.key);
            let has_children = node.is_group() || !node.children.is_empty();
            let id = extract_id(&node.key);
            let is_loading = if node.is_group() {
                id.map(|id| loading_groups.contains(&id)).unwrap_or(false)
            } else {
                id.map(|id| loading_projects.contains(&id)).unwrap_or(false)
            };
            rows.push(TreeRow {
                key: node.key.clone(),
                label: node.label.clone(),
                full_path: node.full_path.clone(),
                node_type: node.node_type.clone(),
                depth,
                has_children,
                expanded: is_expanded,
                loading: is_loading,
            });
            if is_expanded {
                walk(
                    &node.children,
                    depth + 1,
                    expanded,
                    loading_groups,
                    loading_projects,
                    rows,
                );
            }
        }
    }
    walk(
        &root.children,
        0,
        expanded,
        loading_groups,
        loading_projects,
        &mut rows,
    );
    rows
}

/// Restore loaded Project children from cached data into matching Group nodes.
pub fn restore_project_children(
    root: &mut TreeNode,
    loaded_projects: &HashMap<String, Vec<Value>>,
) {
    for (group_id, projects) in loaded_projects {
        let key = format!("group-{}", group_id);
        if let Some(group) = find_node_mut(root, &key) {
            let project_nodes: Vec<TreeNode> = projects
                .iter()
                .filter_map(|value| serde_json::from_value::<GitLabProject>(value.clone()).ok())
                .map(|p| {
                    let raw = serde_json::to_value(&p).unwrap_or(Value::Null);
                    TreeNode::project(p.id, &p.name, &p.path_with_namespace, raw)
                })
                .collect();
            let loaded_keys: HashSet<&str> =
                project_nodes.iter().map(|n| n.key.as_str()).collect();
            group
                .children
                .retain(|c| c.is_group() || !loaded_keys.contains(c.key.as_str()));
            group.children.extend(project_nodes);
            sort_nodes(&mut group.children);
            group.children_loaded = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gitlab::models::TreeNode;

    fn node(kind: &str, id: u64, label: &str, full_path: &str, children: Vec<TreeNode>) -> TreeNode {
        let mut n = if kind == "group" {
            TreeNode::group(id, label, full_path, Value::Null)
        } else {
            TreeNode::project(id, label, full_path, Value::Null)
        };
        n.children = children;
        n.children_loaded = true;
        n
    }

    fn sample_tree() -> TreeNode {
        let backend = node("project", 30, "Backend", "alpha/Backend", vec![]);
        let subgroup = node("group", 2, "Team", "alpha/team", vec![backend]);
        let alpha = node("group", 1, "Alpha", "alpha", vec![subgroup]);
        let beta = node("project", 40, "BetaTool", "beta/BetaTool", vec![]);
        let mut root = TreeNode::root();
        root.children = vec![alpha, beta];
        root
    }

    #[test]
    fn filter_keeps_ancestors_and_matches_case_insensitively() {
        let root = sample_tree();
        let filtered = filter_tree(&root.children, "backend");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].key, "group-1");
        assert_eq!(filtered[0].children[0].key, "group-2");
        assert_eq!(filtered[0].children[0].children[0].key, "project-30");

        let by_path = filter_tree(&root.children, "BETA/BETATOOL");
        assert_eq!(by_path.len(), 1);
        assert_eq!(by_path[0].key, "project-40");

        assert!(filter_tree(&root.children, "nothing-matches").is_empty());
    }

    #[test]
    fn filter_keeps_original_children_when_group_itself_matches() {
        let root = sample_tree();
        let filtered = filter_tree(&root.children, "alpha");
        assert_eq!(filtered.len(), 1);
        assert_eq!(filtered[0].children.len(), 1);
        assert_eq!(filtered[0].children[0].key, "group-2");
    }

    #[test]
    fn visible_rows_honors_expansion_and_loading() {
        let root = sample_tree();
        let expanded = HashSet::new();
        let rows = visible_rows(&root, &expanded, "", &HashSet::new(), &HashSet::new());
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, vec!["group-1", "project-40"]);

        let mut expanded = HashSet::new();
        expanded.insert("group-1".to_string());
        expanded.insert("group-2".to_string());
        let mut loading = HashSet::new();
        loading.insert(2u64);
        let mut loading_projects = HashSet::new();
        loading_projects.insert(30u64);
        let rows = visible_rows(&root, &expanded, "", &loading, &loading_projects);
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, vec!["group-1", "group-2", "project-30", "project-40"]);
        assert!(rows[1].loading);
        assert!(rows[2].loading);
        assert!(!rows[3].loading);
        assert_eq!(rows[2].depth, 2);
        assert!(!rows[2].has_children);
    }

    #[test]
    fn visible_rows_during_search_expands_filtered_matches() {
        let root = sample_tree();
        let rows = visible_rows(
            &root,
            &HashSet::new(),
            "backend",
            &HashSet::new(),
            &HashSet::new(),
        );
        let keys: Vec<&str> = rows.iter().map(|r| r.key.as_str()).collect();
        assert_eq!(keys, vec!["group-1", "group-2", "project-30"]);
        assert_eq!(rows[2].depth, 2);
    }

    #[test]
    fn collapse_recursive_removes_descendants() {
        let root = sample_tree();
        let mut expanded: HashSet<String> = ["group-1", "group-2", "project-30"]
            .into_iter()
            .map(String::from)
            .collect();
        collapse_recursive(&root, "group-1", &mut expanded);
        assert!(expanded.is_empty());
    }

    #[test]
    fn collect_leaf_groups_returns_groups_without_subgroups() {
        let root = sample_tree();
        let alpha = find_node(&root, "group-1").unwrap();
        let leaves: Vec<&str> = collect_leaf_groups(alpha)
            .iter()
            .map(|n| n.key.as_str())
            .collect();
        assert_eq!(leaves, vec!["group-2"]);
    }

    #[test]
    fn count_nodes_counts_all_groups_and_projects() {
        let root = sample_tree();
        assert_eq!(count_nodes(&root.children), (2, 2));
    }

    #[test]
    fn restore_project_children_inserts_and_sorts_projects() {
        let mut root = sample_tree();
        let mut loaded = HashMap::new();
        loaded.insert(
            "2".to_string(),
            vec![serde_json::json!({
                "id": 31,
                "name": "Analytics",
                "name_with_namespace": "Alpha / Team / Analytics",
                "path": "analytics",
                "path_with_namespace": "alpha/team/analytics",
                "http_url_to_repo": "https://gitlab.example.com/alpha/team/analytics.git",
                "web_url": "https://gitlab.example.com/alpha/team/analytics"
            })],
        );
        restore_project_children(&mut root, &loaded);
        let team = find_node(&root, "group-2").unwrap();
        assert!(team.children_loaded);
        let labels: Vec<&str> = team.children.iter().map(|n| n.label.as_str()).collect();
        assert_eq!(labels, vec!["Analytics", "Backend"]);
    }

    #[test]
    fn find_node_mut_updates_in_place() {
        let mut root = sample_tree();
        find_node_mut(&mut root, "project-30").unwrap().children_loaded = false;
        assert!(!find_node(&root, "project-30").unwrap().children_loaded);
    }

    #[test]
    fn ancestor_keys_include_paths_and_matching_groups() {
        let root = sample_tree();
        let keys = find_ancestor_keys_of_matches(&root.children, "backend");
        assert_eq!(keys, vec!["group-1", "group-2"]);
        let keys = find_ancestor_keys_of_matches(&root.children, "alpha");
        assert_eq!(keys, vec!["group-1", "group-2"]);
        assert!(find_ancestor_keys_of_matches(&root.children, "").is_empty());
    }

    #[test]
    fn extract_id_parses_trailing_number() {
        assert_eq!(extract_id("group-123"), Some(123));
        assert_eq!(extract_id("project-456"), Some(456));
        assert_eq!(extract_id("bad"), None);
    }
}
