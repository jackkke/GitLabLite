<script setup>
import { ref, inject, watch, computed, h } from "vue";
import { NTree, NInput, NSpin } from "naive-ui";

const gitlab = inject("gitlab");

// ── Tree lazy-load handler ─────────────────────────────────────
async function handleLoad(node) {
  if (node.nodeType === "group" && !node.childrenLoaded) {
    await gitlab.loadProjects(node);
    return node.children || [];
  }
  return [];
}

// ── Node selection ─────────────────────────────────────────────
function handleSelect(keys, options) {
  if (options && options.length > 0) {
    const node = options[0];
    gitlab.selectNode(node);
  }
}

// ── Render label with icon ─────────────────────────────────────
function renderLabel({ option: node }) {
  const icon = node.nodeType === "group" ? "📁" : "📄";
  return h("span", { style: { fontSize: "13px" } }, `${icon} ${node.label}`);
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
});
</script>

<template>
  <div class="tree-panel">
    <div class="search-bar">
      <n-input
        v-model:value="searchValue"
        placeholder="搜索 Group / Project..."
        size="small"
        clearable
      />
    </div>
    <div class="tree-container">
      <n-spin :show="gitlab.isLoadingProjects.value" size="small">
        <n-tree
          :data="filteredTreeData"
          :on-load="handleLoad"
          :on-update:selected-keys="handleSelect"
          :render-label="renderLabel"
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
    </div>
  </div>
</template>

<style scoped>
.tree-panel {
  display: flex;
  flex-direction: column;
  height: 100%;
}
.search-bar {
  padding: 8px;
  flex-shrink: 0;
}
.tree-container {
  flex: 1;
  overflow-y: auto;
  padding: 0 4px 8px;
}
</style>