<script setup>
import { provide, onMounted } from "vue";
import {
  NLayout,
  NLayoutHeader,
  NLayoutContent,
  NLayoutFooter,
  NLayoutSider,
} from "naive-ui";
import ConnectionBar from "./components/ConnectionBar.vue";
import TreePanel from "./components/TreePanel.vue";
import DetailPanel from "./components/DetailPanel.vue";
import { useGitLab } from "./composables/useGitLab.js";

const gitlab = useGitLab();
provide("gitlab", gitlab);

onMounted(async () => {
  await gitlab.loadSavedConfig();
});
</script>

<template>
  <n-layout class="root-layout">
    <n-layout-header bordered class="app-header">
      <ConnectionBar />
    </n-layout-header>

    <n-layout has-sider class="app-body">
      <n-layout-sider bordered :width="340" :min-width="220">
        <TreePanel />
      </n-layout-sider>
      <n-layout-content class="app-content">
        <DetailPanel />
      </n-layout-content>
    </n-layout>

    <n-layout-footer bordered class="app-footer">
      {{ gitlab.statusText.value }}
    </n-layout-footer>
  </n-layout>
</template>

<style>
html,
body,
#app {
  margin: 0;
  padding: 0;
  height: 100%;
  overflow: hidden;
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto,
    "Helvetica Neue", Arial, sans-serif;
}
</style>

<style scoped>
.root-layout {
  height: 100vh;
  display: flex;
  flex-direction: column;
}

.app-header {
  flex-shrink: 0;
  padding: 8px 12px;
  overflow-x: auto;
}

.app-body {
  flex: 1;
  min-height: 0;
}

.app-content {
  padding: 12px;
  overflow-y: auto;
}

.app-footer {
  flex-shrink: 0;
  padding: 4px 12px;
  font-size: 13px;
  color: var(--n-text-color);
}
</style>