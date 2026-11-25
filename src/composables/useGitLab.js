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

// Loaded projects cache: groupId (string) → projects[]
const loadedProjects = reactive({});

// Prevent concurrent loadProjects calls for the same group (anti-reentry guard)
const loadingGroupIds = new Set();

// ── Helpers ────────────────────────────────────────────────────

/** Convert a Rust TreeNode to NTree-compatible format. */
function toTreeOption(node, depth = 0) {
  const option = {
    key: node.key,
    label: node.label,
    nodeType: node.nodeType,
    fullPath: node.fullPath,
    isLeaf: node.isLeaf,
    childrenLoaded: node.childrenLoaded || false,
    rawData: node.rawData,
    depth,
  };

  if (node.children && node.children.length > 0) {
    option.children = node.children.map((c) => toTreeOption(c, depth + 1));
    sortNodes(option.children);
  }

  return option;
}

/** Case-insensitive sort: groups first (alphabetical), then projects (alphabetical). */
function sortNodes(nodes) {
  if (!nodes) return;
  nodes.sort((a, b) => {
    if (a.nodeType !== b.nodeType) {
      return a.nodeType === "group" ? -1 : 1;
    }
    return (a.label || "").localeCompare(b.label || "", undefined, { sensitivity: "base" });
  });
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

/** Walk tree nodes and restore cached project children for a group. */
function restoreProjectChildren(nodes, groupId, projects) {
  for (const node of nodes) {
    if (node.key === `group-${groupId}`) {
      const projectNodes = projects.map((p) => ({
        key: `project-${p.id}`,
        label: p.name,
        nodeType: "project",
        fullPath: p.path_with_namespace,
        isLeaf: true,
        childrenLoaded: false,
        depth: (node.depth || 0) + 1,
        rawData: p,
      }));
      const existingSubgroups = (node.children || []).filter(
        (c) => c.nodeType === "group"
      );
      node.children = [...existingSubgroups, ...projectNodes];
      sortNodes(node.children);
      node.childrenLoaded = true;
      return true;
    }
    if (node.children) {
      if (restoreProjectChildren(node.children, groupId, projects)) return true;
    }
  }
  return false;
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
      const cached = await invoke("load_cache", { url: url.value.trim() });
      rootNode = cached.root_node;
      // Restore loaded projects
      if (cached.loaded_projects) {
        Object.assign(loadedProjects, cached.loaded_projects);
      }
      statusText.value = "正在从缓存恢复...";
    } catch {
      // No cache, fetch from API
    }

    if (rootNode) {
      // Cache hit: authenticate to populate managed state for subsequent API calls
      statusText.value = "正在验证 Token...";
      try {
        await invoke("init_client", {
          url: url.value.trim(),
          token: token.value.trim(),
        });
      } catch (authErr) {
        // Token invalid or network error — still show cached tree but warn
        statusText.value = `⚠️ 使用缓存数据 | Token 验证失败: ${authErr}`;
        isConnecting.value = false;
        // Still proceed to show cached tree
      }
    } else {
      // No cache: full connect (authenticate + fetch groups + store client)
      statusText.value = "正在加载 Group 层级...";
      rootNode = await invoke("connect_gitlab", {
        url: url.value.trim(),
        token: token.value.trim(),
      });
    }

    // Convert to tree options
    const children = (rootNode.children || []).map(toTreeOption);

    // Restore project children from cache
    for (const [groupId, projects] of Object.entries(loadedProjects)) {
      if (Array.isArray(projects) && projects.length > 0) {
        restoreProjectChildren(children, groupId, projects);
      }
    }

    treeData.value = children;

    const stats = countNodes(children);
    groupCount.value = stats.groups;
    projectCount.value = stats.projects;

    // Save cache with loaded projects
    try {
      await invoke("save_cache", {
        url: url.value.trim(),
        rootNode: rootNode,
        loadedProjects: { ...loadedProjects },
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
  // Clear reactive caches in place (cannot reassign const)
  Object.keys(commitsCache).forEach((k) => delete commitsCache[k]);
  Object.keys(loadedProjects).forEach((k) => delete loadedProjects[k]);
  treeData.value = [];

  try {
    await invoke("clear_cache");
  } catch {
    // Ignore
  }

  await connect();
}

/** Load projects for a Group (called by NTree on-load).
 *  Only loads the current group's direct projects — no cascading. */

/** Core loading logic without UI state management. */
async function loadProjectsCore(node) {
  const gid = extractId(node.key);

  if (node.childrenLoaded || node.nodeType !== "group" || loadingGroupIds.has(gid)) {
    return null;
  }

  loadingGroupIds.add(gid);

  try {
    const projects = await invoke("fetch_group_projects", { groupId: gid });

    const projectNodes = projects.map((p) => ({
      key: `project-${p.id}`,
      label: p.name,
      nodeType: "project",
      fullPath: p.path_with_namespace,
      isLeaf: true,
      childrenLoaded: false,
      depth: (node.depth || 0) + 1,
      rawData: p,
    }));

    const existingSubgroups = (node.children || []).filter(
      (c) => c.nodeType === "group"
    );

    node.children = [...existingSubgroups, ...projectNodes];
    sortNodes(node.children);
    node.childrenLoaded = true;

    // Persist to cache incrementally
    const gidStr = String(gid);
    loadedProjects[gidStr] = projects;
    try {
      await invoke("update_cache", {
        url: url.value.trim(),
        loadedProjects: { [gidStr]: projects },
      });
    } catch {
      // Cache update is non-critical
    }

    return projects;
  } catch (error) {
    node.childrenLoaded = true;
    throw error;
  } finally {
    loadingGroupIds.delete(gid);
  }
}

async function loadProjects(node) {
  const gid = extractId(node.key);
  if (node.childrenLoaded || node.nodeType !== "group" || loadingGroupIds.has(gid)) return;

  isLoadingProjects.value = true;
  statusText.value = `正在加载 ${node.label} 下的 Project...`;

  try {
    await loadProjectsCore(node);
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

/** Collect all leaf group nodes under a node (groups with no subgroup children). */
function collectLeafGroups(node) {
  const leaves = [];
  function walk(n) {
    if (n.nodeType !== "group") return;
    const subgroups = (n.children || []).filter((c) => c.nodeType === "group");
    if (subgroups.length === 0) {
      leaves.push(n);
    } else {
      for (const child of subgroups) {
        walk(child);
      }
    }
  }
  walk(node);
  return leaves;
}

/** Recursively load projects for all leaf groups under a node, in parallel. */
async function loadAllLeafProjects(rootNode) {
  const leaves = collectLeafGroups(rootNode);
  const toLoad = leaves.filter(
    (n) => !n.childrenLoaded && !loadingGroupIds.has(extractId(n.key))
  );

  if (toLoad.length === 0) {
    statusText.value = "所有子 Group 的 Project 已加载";
    return;
  }

  isLoadingProjects.value = true;
  statusText.value = `正在并行加载 ${toLoad.length} 个 Group 的 Project...`;

  let ok = 0;
  let fail = 0;
  const results = await Promise.allSettled(
    toLoad.map((n) => loadProjectsCore(n))
  );
  for (const r of results) {
    if (r.status === "fulfilled") ok++;
    else fail++;
  }

  const stats = countNodes(treeData.value);
  groupCount.value = stats.groups;
  projectCount.value = stats.projects;
  const now = new Date().toLocaleTimeString("zh-CN", { hour12: false });
  const msg = fail > 0
    ? `✅ ${ok} 个成功, ❌ ${fail} 个失败 | ${stats.groups} 个 Group, ${stats.projects} 个 Project | ${now}`
    : `✅ ${ok} 个 Group 全部加载完成 | ${stats.groups} 个 Group, ${stats.projects} 个 Project | ${now}`;
  statusText.value = msg;
  isLoadingProjects.value = false;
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
      projectId: pid,
      branch: branch,
      perPage: 10,
    });
    commitsCache[pid] = commits;
    return commits;
  } catch (error) {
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
    loadedProjects: readonly(loadedProjects),

    // Actions
    connect,
    refresh,
    loadProjects,
    loadAllLeafProjects,
    selectNode,
    loadCommits,
    loadSavedConfig,
    toTreeOption,
  };
}