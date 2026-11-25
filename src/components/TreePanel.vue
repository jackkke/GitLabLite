<script setup>
import { ref, inject, watch, computed } from "vue";
import { NTree, NInput, NSpin, NSpace } from "naive-ui";

const gitlab = inject("gitlab");

const expandedKeys = ref([]);

// ── Tree lazy-load handler ─────────────────────────────────────
async function handleLoad(node) {
  if (node.nodeType === "group" && !node.childrenLoaded) {
    await gitlab.loadProjects(node);
  }
}

// ── Node selection ─────────────────────────────────────────────
function handleSelect(keys, options) {
  if (options && options.length > 0 && options[0]) {
    gitlab.selectNode(options[0]);
  } else {
    gitlab.selectNode(null);
  }
}

// ── Double-click toggle expand/collapse ────────────────────────
function handleDblclick(node) {
  const key = node.key;
  const idx = expandedKeys.value.indexOf(key);
  if (idx >= 0) {
    expandedKeys.value.splice(idx, 1);
  } else {
    expandedKeys.value.push(key);
  }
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
        :node-props="(info) => ({ ondblclick: () => handleDblclick(info.option) })"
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
  </n-space>
</template>