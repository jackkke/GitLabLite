<script setup>
import { provide, onMounted } from "vue";
import {
  NLayout,
  NLayoutHeader,
  NLayoutContent,
  NLayoutFooter,
  NLayoutSider,
  NTag,
} from "naive-ui";
import ConnectionBar from "./components/ConnectionBar.vue";
import TreePanel from "./components/TreePanel.vue";
import DetailPanel from "./components/DetailPanel.vue";
import { useGitLab } from "./composables/useGitLab.js";

// Create the central state instance
const gitlab = useGitLab();

// Provide to all child components
provide("gitlab", gitlab);

// Load saved config on startup
onMounted(async () => {
  await gitlab.loadSavedConfig();
});
</script>

<template>
  <n-layout class="app-layout">
      <!-- Header: Connection Bar -->
      <n-layout-header bordered>
        <div class="header-content">
          <ConnectionBar />
        </div>
      </n-layout-header>

      <!-- Body: Tree + Detail -->
      <n-layout has-sider position="absolute" class="body-layout">
        <!-- Left: Tree Panel -->
        <n-layout-sider
          bordered
          :width="340"
          :min-width="220"
          :resizable="true"
          content-class="sider-content"
        >
          <TreePanel />
        </n-layout-sider>

        <!-- Right: Detail + Commits -->
        <n-layout-content content-class="content-area">
          <DetailPanel />
        </n-layout-content>
      </n-layout>

      <!-- Footer: Status Bar -->
      <n-layout-footer bordered>
        <div class="footer-content">
          <n-tag size="small" :bordered="false">
            {{ gitlab.statusText.value }}
          </n-tag>
        </div>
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

.app-layout {
  height: 100vh;
}

.header-content {
  padding: 8px 12px;
  display: flex;
  align-items: center;
}

.body-layout {
  flex: 1;
}

.sider-content {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.content-area {
  padding: 0;
  overflow-y: auto;
}

.footer-content {
  padding: 4px 12px;
  display: flex;
  align-items: center;
}
</style>