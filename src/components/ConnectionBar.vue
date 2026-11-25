<script setup>
import { inject } from "vue";
import { NSpace, NInput, NButton, NCheckbox, NText, useMessage } from "naive-ui";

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
</script>

<template>
  <n-space align="center" :wrap="false">
    <!-- GitLab Logo -->
    <svg viewBox="0 0 24 24" width="22" height="22" style="flex-shrink:0">
      <path d="M12 23.17l-3.66-11.26h7.32L12 23.17z" fill="#E24329"/>
      <path d="M12 23.17L5.56 3.38h4.12L12 11.91l2.32-8.53h4.12L12 23.17z" fill="#FC6D26"/>
      <path d="M5.56 3.38L3.24 10.5a.65.65 0 00.1.58L12 23.17 5.56 3.38z" fill="#FCA326"/>
      <path d="M5.56 3.38h4.12L7.88 11.91 5.56 3.38z" fill="#E24329"/>
      <path d="M18.44 3.38L20.76 10.5a.65.65 0 01-.1.58L12 23.17l6.44-19.79z" fill="#FCA326"/>
      <path d="M18.44 3.38h-4.12L16.12 11.91l2.32-8.53z" fill="#E24329"/>
    </svg>
    <n-text depth="1" style="font-weight:700;font-size:14px;margin-right:8px">GitLab</n-text>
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
      :type="gitlab.showToken.value ? 'text' : 'password'"
      placeholder="Personal Access Token"
      :style="{ width: '200px' }"
      size="small"
      :disabled="gitlab.isConnecting.value"
    />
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