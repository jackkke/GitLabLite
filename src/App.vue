<script setup>
import { ref } from "vue";
import {
  NLayout,
  NLayoutHeader,
  NLayoutContent,
  NLayoutFooter,
  NLayoutSider,
  NSpace,
  NInput,
  NButton,
  NCheckbox,
  NTag,
  NSpin,
  NCard,
  useMessage,
} from "naive-ui";

const message = useMessage();

// Connection state
const gitlabUrl = ref("");
const gitlabToken = ref("");
const rememberConfig = ref(false);
const showToken = ref(false);
const isConnecting = ref(false);

// Status bar
const statusText = ref("就绪 - 请输入 GitLab URL 和 Token");

function onConnect() {
  if (!gitlabUrl.value.trim() || !gitlabToken.value.trim()) {
    message.warning("请输入 GitLab URL 和 Token");
    return;
  }
  isConnecting.value = true;
  statusText.value = "正在连接...";
  // Will be wired to Tauri command later
  setTimeout(() => {
    isConnecting.value = false;
    statusText.value = "连接成功 — 正在加载 Group 层级...";
  }, 1000);
}

function onRefresh() {
  statusText.value = "正在刷新...";
  // Will be wired to Tauri command later
  setTimeout(() => {
    statusText.value = "刷新完成";
  }, 500);
}
</script>

<template>
  <n-layout class="app-layout">
    <!-- Header: Connection Bar -->
    <n-layout-header bordered>
      <div class="header-content">
        <n-space align="center" :wrap="false">
          <span class="header-label">URL:</span>
          <n-input
            v-model:value="gitlabUrl"
            placeholder="https://gitlab.example.com"
            :style="{ width: '280px' }"
            size="small"
          />
          <span class="header-label">Token:</span>
          <n-input
            v-model:value="gitlabToken"
            :type="showToken ? 'text' : 'password'"
            placeholder="Personal Access Token"
            :style="{ width: '200px' }"
            size="small"
          />
          <n-checkbox v-model:checked="showToken" size="small">
            {{ showToken ? "🙈" : "👁" }}
          </n-checkbox>
          <n-checkbox v-model:checked="rememberConfig" size="small">
            记住配置
          </n-checkbox>
          <n-button
            type="primary"
            size="small"
            :loading="isConnecting"
            @click="onConnect"
          >
            连接
          </n-button>
          <n-button size="small" @click="onRefresh">
            刷新
          </n-button>
        </n-space>
      </div>
    </n-layout-header>

    <!-- Body: Tree + Detail -->
    <n-layout has-sider position="absolute" class="body-layout">
      <!-- Left: Tree Panel -->
      <n-layout-sider
        bordered
        :width="320"
        :min-width="200"
        :resizable="true"
        content-class="sider-content"
      >
        <div class="panel-header">
          <n-input
            placeholder="搜索 Group / Project..."
            size="small"
            clearable
          />
        </div>
        <div class="tree-container">
          <n-spin :show="false">
            <div class="tree-placeholder">
              <n-tag type="info" size="small">连接后显示 Group 层级</n-tag>
            </div>
          </n-spin>
        </div>
      </n-layout-sider>

      <!-- Right: Detail + Commits -->
      <n-layout-content content-class="content-area">
        <div class="detail-section">
          <!-- Group Detail -->
          <n-card title="Group 详情" size="small" class="detail-card">
            <div class="empty-hint">选择 Group 查看详情</div>
          </n-card>

          <!-- Project Detail -->
          <n-card title="Project 详情" size="small" class="detail-card">
            <div class="empty-hint">选择 Project 查看详情</div>
          </n-card>

          <!-- Commits -->
          <n-card title="最近提交" size="small" class="detail-card commits-card">
            <div class="empty-hint">选择 Project 查看提交记录</div>
          </n-card>
        </div>
      </n-layout-content>
    </n-layout>

    <!-- Footer: Status Bar -->
    <n-layout-footer bordered>
      <div class="footer-content">
        <n-tag size="small" :bordered="false">
          {{ statusText }}
        </n-tag>
      </div>
    </n-layout-footer>
  </n-layout>
</template>

<style>
html, body, #app {
  margin: 0;
  padding: 0;
  height: 100%;
  overflow: hidden;
}

.app-layout {
  height: 100vh;
}

.header-content {
  padding: 8px 12px;
  display: flex;
  align-items: center;
}

.header-label {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
  color: var(--n-text-color);
}

.body-layout {
  flex: 1;
}

.sider-content {
  display: flex;
  flex-direction: column;
  height: 100%;
}

.panel-header {
  padding: 8px;
}

.tree-container {
  flex: 1;
  overflow-y: auto;
  padding: 8px;
}

.tree-placeholder {
  display: flex;
  justify-content: center;
  padding: 40px 0;
}

.content-area {
  padding: 12px;
  overflow-y: auto;
}

.detail-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.detail-card {
  flex-shrink: 0;
}

.commits-card {
  flex: 1;
}

.empty-hint {
  color: var(--n-text-color-disabled, #999);
  font-size: 13px;
  text-align: center;
  padding: 16px 0;
}

.footer-content {
  padding: 4px 12px;
  display: flex;
  align-items: center;
}
</style>