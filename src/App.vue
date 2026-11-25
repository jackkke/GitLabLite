<script setup>
import { provide, onMounted } from "vue";
import {
  NLayout,
  NLayoutHeader,
  NLayoutSider,
  NLayoutContent,
  NLayoutFooter,
} from "naive-ui";
import { useGitLab } from "./composables/useGitLab.js";
import ConnectionBar from "./components/ConnectionBar.vue";
import TreePanel from "./components/TreePanel.vue";
import DetailPanel from "./components/DetailPanel.vue";

const gitlab = useGitLab();
provide("gitlab", gitlab);

onMounted(async () => {
  const hasConfig = await gitlab.loadSavedConfig();
  if (hasConfig) {
    await gitlab.connect();
  }
});
</script>

<template>
  <n-layout position="absolute">
    <n-layout-header bordered style="height: 50px; padding: 12px">
      <ConnectionBar />
    </n-layout-header>
    <n-layout has-sider position="absolute" style="top: 50px; bottom: 50px">
        <n-layout-sider bordered :style="{ width: 'min(600px, max(300px, 50%))', maxWidth: '600px' }" content-style="padding: 12px;">
          <TreePanel />
        </n-layout-sider>
        <n-layout-content content-style="padding: 12px;">
          <DetailPanel :key="gitlab.selectedNode.value?.key || '__empty__'" />
        </n-layout-content>
      </n-layout>
    <n-layout-footer bordered position="absolute" style="height: 50px; padding: 12px">
      {{ gitlab.statusText.value }}
    </n-layout-footer>
  </n-layout>
</template>