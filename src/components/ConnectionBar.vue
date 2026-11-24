<script setup>
import { inject } from "vue";
import { NSpace, NInput, NButton, NCheckbox, useMessage } from "naive-ui";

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
    <span class="header-label">URL:</span>
    <n-input
      v-model:value="gitlab.url.value"
      placeholder="https://gitlab.example.com"
      :style="{ width: '280px' }"
      size="small"
      :disabled="gitlab.isConnecting.value"
    />
    <span class="header-label">Token:</span>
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

<style scoped>
.header-label {
  font-size: 13px;
  font-weight: 500;
  white-space: nowrap;
}

:deep(.n-checkbox__label) {
  white-space: nowrap;
}
</style>