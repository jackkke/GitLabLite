<script setup>
import { ref, inject, watch, computed, h } from "vue";
import { NTree, NInput, NSpin, NIcon, NDropdown } from "naive-ui";
import {
  Folder,
  FolderOpenOutline,
  FileTrayFullOutline,
} from "@vicons/ionicons5";

const gitlab = inject("gitlab");

const expandedKeys = ref([]);

// ── Helpers ────────────────────────────────────────────────────

/** Find a node by key in the tree (searches original tree data). */
function findNodeByKey(nodes, key) {
  for (const node of nodes) {
    if (node.key === key) return node;
    if (node.children) {
      const found = findNodeByKey(node.children, key);
      if (found) return found;
    }
  }
  return null;
}

function collectDescendantKeys(node) {
  const keys = [];
  function walk(n) {
    if (n.children) {
      for (const child of n.children) {
        keys.push(child.key);
        walk(child);
      }
    }
  }
  walk(node);
  return keys;
}

// ── Tree lazy-load handler ─────────────────────────────────────
async function handleLoad(node) {
  if (node.nodeType !== "group" || node.childrenLoaded) return;
  // During search, skip loading to avoid mutating filtered copies
  if (searchValue.value.trim()) return;
  await gitlab.loadProjects(node);
}

// ── Node selection ─────────────────────────────────────────────
function handleSelect(_keys, options) {
  if (options && options.length > 0 && options[0]) {
    gitlab.selectNode(options[0]);
  } else {
    gitlab.selectNode(null);
  }
}

// ── Expand/collapse (unified recursive collapse) ───────────────
function collapseRecursive(key) {
  const node = findNodeByKey(gitlab.treeData.value, key);
  if (!node) return;
  const removeSet = new Set([key, ...collectDescendantKeys(node)]);
  expandedKeys.value = expandedKeys.value.filter((k) => !removeSet.has(k));
}

function handleDblclick(node) {
  const key = node.key;
  if (expandedKeys.value.includes(key)) {
    collapseRecursive(key);
  } else {
    expandedKeys.value.push(key);
  }
}

/** Intercept arrow clicks: when a key is removed, also remove descendants. */
function handleExpandedKeysChange(keys) {
  const removed = expandedKeys.value.filter((k) => !keys.includes(k));
  if (removed.length > 0) {
    let result = [...keys];
    for (const key of removed) {
      const node = findNodeByKey(gitlab.treeData.value, key);
      if (node) {
        const descendantKeys = collectDescendantKeys(node);
        result = result.filter((k) => !descendantKeys.includes(k));
      }
    }
    expandedKeys.value = result;
  } else {
    expandedKeys.value = keys;
  }
}

// ── Context menu ───────────────────────────────────────────────
const contextMenuNode = ref(null);
const contextMenuX = ref(0);
const contextMenuY = ref(0);
const showContextMenu = ref(false);

const contextMenuOptions = computed(() => [
  {
    label: "递归加载所有子 Group 的 Project",
    key: "load-all",
    disabled: !contextMenuNode.value || contextMenuNode.value.nodeType !== "group",
  },
]);

async function handleContextMenuSelect(key) {
  showContextMenu.value = false;
  if (key === "load-all" && contextMenuNode.value) {
    // Always operate on the original tree node, not a search-filtered copy
    const original = findNodeByKey(gitlab.treeData.value, contextMenuNode.value.key) || contextMenuNode.value;
    await gitlab.loadAllLeafProjects(original);
  }
}

// ── Node rendering: icons ──────────────────────────────────────
function nodeProps(info) {
  return {
    ondblclick: () => handleDblclick(info.option),
    oncontextmenu: (e) => {
      e.preventDefault();
      contextMenuNode.value = info.option;
      contextMenuX.value = e.clientX;
      contextMenuY.value = e.clientY;
      showContextMenu.value = true;
    },
  };
}

function renderPrefix(info) {
  const { option } = info;
  const isExpanded = expandedKeys.value.includes(option.key);

  if (option.nodeType === "project") {
    return h(NIcon, { size: 16, style: "margin-right:4px" }, { default: () => h(FileTrayFullOutline) });
  }

  if (isExpanded) {
    return h(NIcon, { size: 16, style: "margin-right:4px;color:var(--n-color-target)" }, { default: () => h(FolderOpenOutline) });
  }

  return h(NIcon, { size: 16, style: "margin-right:4px" }, { default: () => h(Folder) });
}

// ── Search / filter ────────────────────────────────────────────
const searchValue = ref("");

const filteredTreeData = computed(() => {
  if (!searchValue.value.trim()) {
    return gitlab.treeData.value;
  }
  return filterTree(
    gitlab.treeData.value,
    searchValue.value.trim().toLowerCase()
  );
});

function filterTree(nodes, keyword) {
  const result = [];
  for (const node of nodes) {
    const nameMatch = node.label.toLowerCase().includes(keyword);
    const pathMatch = (node.fullPath || "").toLowerCase().includes(keyword);
    let filteredChildren = [];
    if (node.children && node.children.length > 0) {
      filteredChildren = filterTree(node.children, keyword);
    }
    const childMatches = filteredChildren.length > 0;
    if (nameMatch || pathMatch || childMatches) {
      result.push({
        ...node,
        children: childMatches ? filteredChildren : node.children || [],
      });
    }
  }
  return result;
}

watch(searchValue, (val) => {
  gitlab.searchKeyword.value = val;
  if (val.trim()) {
    const keyword = val.trim().toLowerCase();
    const ancestorKeys = findAncestorKeysOfMatches(gitlab.treeData.value, keyword);
    expandedKeys.value = [...new Set([...expandedKeys.value, ...ancestorKeys])];
  } else {
    // Clear search → collapse all
    expandedKeys.value = [];
  }
});

function findAncestorKeysOfMatches(nodes, keyword) {
  const keys = [];

  function walk(list, ancestors) {
    for (const node of list) {
      const matches =
        node.label.toLowerCase().includes(keyword) ||
        (node.fullPath || "").toLowerCase().includes(keyword);

      if (matches) {
        for (const ak of ancestors) {
          if (!keys.includes(ak)) keys.push(ak);
        }
        // Also expand the matching group itself to show its children
        if (node.children && node.children.length > 0) {
          if (!keys.includes(node.key)) keys.push(node.key);
        }
      }

      if (node.children && node.children.length > 0) {
        walk(node.children, [...ancestors, node.key]);
      }
    }
  }

  walk(nodes, []);
  return keys;
}
</script>

<template>
  <div style="display:flex;flex-direction:column;height:100%;gap:4px">
    <n-input
      v-model:value="searchValue"
      placeholder="搜索 Group / Project..."
      size="small"
      clearable
      style="flex-shrink:0"
    />
    <n-spin :show="gitlab.isLoadingProjects.value" size="small" style="flex:1;min-height:0">
      <n-tree
        :data="filteredTreeData"
        :expanded-keys="expandedKeys"
        :on-load="handleLoad"
        :on-update:selected-keys="handleSelect"
        :on-update:expanded-keys="handleExpandedKeysChange"
        :node-props="nodeProps"
        :render-prefix="renderPrefix"
        :selected-keys="
          gitlab.selectedNode.value ? [gitlab.selectedNode.value.key] : []
        "
        virtual-scroll
        block-line
        selectable
        key-field="key"
        label-field="label"
        children-field="children"
      />
    </n-spin>

    <!-- Context menu -->
    <n-dropdown
      trigger="manual"
      :show="showContextMenu"
      :options="contextMenuOptions"
      :x="contextMenuX"
      :y="contextMenuY"
      @select="handleContextMenuSelect"
      @clickoutside="showContextMenu = false"
    />
  </div>
</template>