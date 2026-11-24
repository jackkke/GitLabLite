import { reactive, ref, readonly } from "vue";
import { invoke } from "@tauri-apps/api/core";

/**
 * Central composable for GitLab browser state management.
 *
 * Manages: connection state, tree data, selected node, commits cache,
 * search keyword, loading flags. Uses Vue 3 Composition API with
 * reactive state. Designed to be provided/injected to child components.
 */

// ── State ──────────────────────────────────────────────────────

const url = ref("");
const token = ref("");
const rememberConfig = ref(false);
const showToken = ref(false);
const statusText = ref("就绪 - 请输入 GitLab URL 和 Token");

const isConnecting = ref(false);
const isLoadingProjects = ref(false);

// Tree data: array of top-level tree nodes (NTree format)
const treeData = ref([]);

// Currently selected node (raw from Rust)
const selectedNode = ref(null);

// Commit cache: projectId → commits[]
const commitsCache = reactive({});
const isLoadingCommits = ref(false);

// Search
const searchKeyword = ref("");

// Stats
const groupCount = ref(0);
const projectCount = ref(0);

// ── Helpers ────────────────────────────────────────────────────

/** Convert a Rust TreeNode to NTree-compatible format. */
function toTreeOption(node) {
  const option = {
    key: node.key,
    label: node.label,
    nodeType: node.nodeType,
    fullPath: node.full_path,
    isLeaf: node.is_leaf,
    childrenLoaded: node.children_loaded || false,
    rawData: node.raw_data,
  };

  if (node.children && node.children.length > 0) {
    option.children = node.children.map(toTreeOption);
  }

  return option;
}

/** Recursively count nodes in tree. */
function countNodes(nodes) {
  let groups = 0;
  let projects = 0;

  function walk(list) {
    for (const n of list) {
      if (n.nodeType === "group") groups++;
      else if (n.nodeType === "project") projects++;
      if (n.children) walk(n.children);
    }
  }
  walk(nodes);

  return { groups, projects };
}

// ── Actions ────────────────────────────────────────────────────

/** Connect to GitLab and load Group hierarchy. */
async function connect() {
  if (!url.value.trim() || !token.value.trim()) {
    statusText.value = "请输入 GitLab URL 和 Token";
    return { success: false, error: "请输入 GitLab URL 和 Token" };
  }

  isConnecting.value = true;
  statusText.value = "正在连接 GitLab...";

  try {
    // First try cache
    let rootNode = null;
    try {
      statusText.value = "正在检查缓存...";
      rootNode = await invoke("load_cache", { url: url.value.trim() });
      statusText.value = "正在从缓存恢复...";
    } catch {
      // No cache, fetch from API
    }

    if (!rootNode) {
      statusText.value = "正在加载 Group 层级...";
      rootNode = await invoke("connect_gitlab", {
        url: url.value.trim(),
        token: token.value.trim(),
      });
    }

    // Convert to tree options
    const children = (rootNode.children || []).map(toTreeOption);
    treeData.value = children;

    const stats = countNodes(children);
    groupCount.value = stats.groups;
    projectCount.value = stats.projects;

    // Save cache
    try {
      await invoke("save_cache", {
        url: url.value.trim(),
        rootNode: rootNode,
      });
    } catch {
      // Cache save is non-critical
    }

    // Save credentials if requested
    if (rememberConfig.value) {
      try {
        await invoke("save_config", {
          url: url.value.trim(),
          token: token.value.trim(),
        });
      } catch {
        // Config save is non-critical
      }
    } else {
      try {
        await invoke("clear_config");
      } catch {
        // Ignore
      }
    }

    const now = new Date().toLocaleTimeString("zh-CN", { hour12: false });
    statusText.value = `✅ ${stats.groups} 个 Group | 展开节点以加载 Project | ${now}`;
    isConnecting.value = false;
    return { success: true };
  } catch (error) {
    isConnecting.value = false;
    statusText.value = `❌ ${error}`;
    return { success: false, error: String(error) };
  }
}

/** Refresh: clear cache and re-fetch. */
async function refresh() {
  if (!url.value.trim() || !token.value.trim()) return;

  isConnecting.value = true;
  statusText.value = "正在刷新...";
  selectedNode.value = null;
  // Clear reactive commitsCache in place (cannot reassign const)
  Object.keys(commitsCache).forEach((k) => delete commitsCache[k]);
  treeData.value = [];

  try {
    await invoke("clear_cache");
  } catch {
    // Ignore
  }

  await connect();
}

/** Load projects for a Group (called by NTree on-load).
 *  Also auto-loads leaf subgroups (groups with no subgroups of their own). */
async function loadProjects(node) {
  if (node.childrenLoaded || node.nodeType !== "group") return;

  isLoadingProjects.value = true;
  statusText.value = `正在加载 ${node.label} 下的 Project...`;

  try {
    const projects = await invoke("fetch_group_projects", {
      url: url.value.trim(),
      token: token.value.trim(),
      groupId: extractId(node.key),
    });

    // Build project child nodes
    const projectNodes = projects.map((p) => ({
      key: `project-${p.id}`,
      label: p.name,
      nodeType: "project",
      fullPath: p.path_with_namespace,
      isLeaf: true,
      childrenLoaded: false,
      rawData: p,
    }));

    // Save existing subgroups before replacing children.
    // Leaf subgroup = a group whose children array has no group-typed nodes.
    const existingSubgroups = (node.children || []).filter(
      (c) => c.nodeType === "group"
    );
    const leafSubgroups = existingSubgroups.filter(
      (sg) =>
        !sg.children ||
        !sg.children.some((c) => c.nodeType === "group")
    );

    // Preserve subgroups, append projects after them
    node.children = [...existingSubgroups, ...projectNodes];
    node.childrenLoaded = true;

    // Auto-load leaf subgroups (cascading — a leaf's own leaf subgroups
    // are loaded recursively inside loadProjects itself).
    if (leafSubgroups.length > 0) {
      statusText.value =
        `${node.label}: 加载完成，继续加载 ${leafSubgroups.length} 个叶子 Group...`;
      for (const leaf of leafSubgroups) {
        if (!leaf.childrenLoaded) {
          await loadProjects(leaf);
        }
      }
    }

    // Update stats
    const stats = countNodes(treeData.value);
    groupCount.value = stats.groups;
    projectCount.value = stats.projects;

    const now = new Date().toLocaleTimeString("zh-CN", { hour12: false });
    statusText.value = `✅ ${stats.groups} 个 Group, ${stats.projects} 个 Project | ${now}`;
  } catch (error) {
    statusText.value = `❌ 加载失败: ${error}`;
  } finally {
    isLoadingProjects.value = false;
  }
}

/** Handle node selection in tree. */
function selectNode(node) {
  selectedNode.value = node;
}

/** Load commits for a Project. */
async function loadCommits(node) {
  if (!node || node.nodeType !== "project") return null;

  const pid = extractId(node.key);
  if (commitsCache[pid]) return commitsCache[pid];

  const branch =
    (node.rawData && node.rawData.default_branch) || "main";
  isLoadingCommits.value = true;

  try {
    const commits = await invoke("fetch_commits", {
      url: url.value.trim(),
      token: token.value.trim(),
      projectId: pid,
      branch: branch,
      perPage: 10,
    });
    commitsCache[pid] = commits;
    return commits;
  } catch (error) {
    console.error("Failed to load commits:", error);
    return { error: String(error) };
  } finally {
    isLoadingCommits.value = false;
  }
}

/** Load saved credentials on startup. */
async function loadSavedConfig() {
  try {
    const saved = await invoke("load_config");
    url.value = saved.url;
    token.value = saved.token;
    rememberConfig.value = true;
    return true;
  } catch {
    return false;
  }
}

// ── Helpers ────────────────────────────────────────────────────

/** Extract numeric ID from a key like "group-123" or "project-456". */
function extractId(key) {
  const parts = String(key).split("-");
  return parseInt(parts[parts.length - 1], 10);
}

// ── Export ─────────────────────────────────────────────────────

export function useGitLab() {
  return {
    // State (reactive)
    url,
    token,
    rememberConfig,
    showToken,
    statusText,
    isConnecting,
    isLoadingProjects,
    isLoadingCommits,
    treeData,
    selectedNode,
    commitsCache,
    searchKeyword,
    groupCount: readonly(groupCount),
    projectCount: readonly(projectCount),

    // Actions
    connect,
    refresh,
    loadProjects,
    selectNode,
    loadCommits,
    loadSavedConfig,
    toTreeOption,
  };
}