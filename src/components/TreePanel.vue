<script setup>
import { ref, inject, watch, computed, h } from "vue";
import { NTree, NInput, NSpin, NSpace, NIcon, NDropdown } from "naive-ui";
import {
  Folder,
  FolderOpenOutline,
  FileTrayFullOutline,
} from "@vicons/ionicons5";

const gitlab = inject("gitlab");

const expandedKeys = ref([]);

// ── Tree lazy-load handler ─────────────────────────────────────
async function handleLoad(node) {
  if (node.nodeType === "group" && !node.childrenLoaded) {
    await gitlab.loadProjects(node);
  }
}

// ── Node selection ─────────────────────────────────────────────
function handleSelect(_keys, options) {
  if (options && options.length > 0 && options[0]) {
    gitlab.selectNode(options[0]);
  } else {
    gitlab.selectNode(null);
  }
}

// ── Recursive key collection ───────────────────────────────────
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

// ── Double-click toggle expand/collapse (recursive collapse) ───
function handleDblclick(node) {
  const key = node.key;
  const idx = expandedKeys.value.indexOf(key);
  if (idx >= 0) {
    // Collapse: remove this key and all descendants
    const removeSet = new Set([key, ...collectDescendantKeys(node)]);
    expandedKeys.value = expandedKeys.value.filter((k) => !removeSet.has(k));
  } else {
    expandedKeys.value.push(key);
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
    await gitlab.loadAllLeafProjects(contextMenuNode.value);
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
    // Auto-expand ancestors so matching nodes are visible
    const keyword = val.trim().toLowerCase();
    const ancestorKeys = findAncestorKeysOfMatches(gitlab.treeData.value, keyword);
    expandedKeys.value = [...new Set([...expandedKeys.value, ...ancestorKeys])];
  }
});

/** Find all ancestor keys that need expanding to reveal search matches. */
function findAncestorKeysOfMatches(nodes, keyword) {
  const keys = [];

  function walk(list, ancestors) {
    for (const node of list) {
      const matches =
        node.label.toLowerCase().includes(keyword) ||
        (node.fullPath || "").toLowerCase().includes(keyword);

      if (matches) {
        // All ancestors of a matching node must be expanded
        for (const ak of ancestors) {
          if (!keys.includes(ak)) keys.push(ak);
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
  <n-space vertical :size="4">
    <n-input
      v-model:value="searchValue"
      placeholder="搜索 Group / Project..."
      size="small"
      clearable
    />
    <n-spin :show="gitlab.isLoadingProjects.value" size="small">
      <n-tree
        :data="filteredTreeData"
        :expanded-keys="expandedKeys"
        :on-load="handleLoad"
        :on-update:selected-keys="handleSelect"
        :on-update:expanded-keys="(keys) => expandedKeys = keys"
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
  </n-space>
</template>