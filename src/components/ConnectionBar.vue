<script setup>
import { inject } from "vue";
import { NSpace, NInput, NButton, NCheckbox, NText, NPopover, useMessage } from "naive-ui";
import { openUrl } from "@tauri-apps/plugin-opener";

const message = useMessage();
const gitlab = inject("gitlab");

async function handleConnect() {
  if (!gitlab.url.value.trim() || !gitlab.token.value.trim()) {
    message.warning("请输入 GitLab URL 和 Token");
    return;
  }
  const result = await gitlab.connect();
  if (!result.success) {
    message.error(result.error || "连接失败");
  }
}

async function handleRefresh() {
  await gitlab.refresh();
}

/** 打开浏览器到 GitLab Personal Access Token 创建页面 */
async function handleCreateToken() {
  if (!gitlab.url.value.trim()) {
    message.warning("请先输入 GitLab URL");
    return;
  }
  const base = gitlab.url.value.trim().replace(/\/+$/, "");
  const tokenUrl = `${base}/-/user_settings/personal_access_tokens?name=GitLab%20Browser&scopes=read_api`;
  try {
    await openUrl(tokenUrl);
    message.info("已打开浏览器，请在 GitLab 页面创建 Token 后粘贴到此处");
  } catch (e) {
    message.error(`无法打开浏览器: ${e}`);
  }
}
</script>

<template>
  <n-space align="center" :wrap="false">
    <n-text depth="3">URL:</n-text>
    <n-input
      v-model:value="gitlab.url.value"
      placeholder="https://gitlab.example.com"
      :style="{ width: '280px' }"
      size="small"
      :disabled="gitlab.isConnecting.value"
    />
    <n-text depth="3">Token:</n-text>
    <n-input
      v-model:value="gitlab.token.value"
      type="password"
      show-password-on="mousedown"
      placeholder="Personal Access Token"
      :disabled="gitlab.isConnecting.value"
      :style="{ width: '200px' }"
      size="small"
    />
    <n-popover trigger="hover">
      <template #trigger>
        <n-button
          size="small"
          quaternary
          :disabled="gitlab.isConnecting.value"
          @click="handleCreateToken"
        >
          🔑
        </n-button>
      </template>
      <span>打开浏览器创建 Token，然后粘贴回来</span>
    </n-popover>
    <n-checkbox
      v-model:checked="gitlab.showToken.value"
      size="small"
    >
      {{ gitlab.showToken.value ? "🙈" : "👁" }}
    </n-checkbox>
    <n-checkbox
      v-model:checked="gitlab.rememberConfig.value"
      size="small"
    >
      记住配置
    </n-checkbox>
    <n-button
      type="primary"
      size="small"
      :loading="gitlab.isConnecting.value"
      @click="handleConnect"
    >
      连接
    </n-button>
    <n-button
      size="small"
      :disabled="gitlab.isConnecting.value"
      @click="handleRefresh"
    >
      刷新
    </n-button>
  </n-space>
</template>