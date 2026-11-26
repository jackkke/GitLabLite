<script setup>
import { inject } from "vue";
import { NForm, NFormItem, NSpace, NInput, NButton, NCheckbox, NTooltip, useMessage } from "naive-ui";
import { KeyOutline, OpenOutline } from "@vicons/ionicons5";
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

/** 在浏览器中打开当前 GitLab URL */
async function handleOpenUrl() {
  if (!gitlab.url.value.trim()) {
    message.warning("请先输入 GitLab URL");
    return;
  }
  try {
    await openUrl(gitlab.url.value.trim());
  } catch (e) {
    message.error(`无法打开浏览器: ${e}`);
  }
}
</script>

<template>
  <n-form inline label-placement="left" label-width="auto" size="small">
    <n-tooltip>
      <template #trigger>
        <n-button size="small" quaternary :disabled="gitlab.isConnecting.value" @click="handleCreateToken">
          <template #icon>
            <KeyOutline />
          </template>
        </n-button>
      </template>
      打开浏览器创建 Token
    </n-tooltip>
    <n-form-item :show-feedback="false">
      <template #label>
        URL
        <n-tooltip>
          <template #trigger>
            <n-button size="tiny" text :disabled="gitlab.isConnecting.value" @click="handleOpenUrl">
              <template #icon>
                <OpenOutline />
              </template>
            </n-button>
          </template>
          在浏览器中打开
        </n-tooltip>
      </template>
      <n-input
        v-model:value="gitlab.url.value"
        placeholder="https://gitlab.example.com"
        :style="{ width: '240px' }"
        :disabled="gitlab.isConnecting.value"
      />
    </n-form-item>
    <n-form-item label="Token" :show-feedback="false">
      <n-input
        v-model:value="gitlab.token.value"
        type="password"
        show-password-on="click"
        placeholder="Personal Access Token"
        :style="{ width: '180px' }"
        :disabled="gitlab.isConnecting.value"
      />
    </n-form-item>
    <n-form-item :show-feedback="false">
      <n-space :size="8" align="center">
        <n-checkbox v-model:checked="gitlab.rememberConfig.value" size="small">
          记住配置
        </n-checkbox>
        <n-button type="primary" size="small" :loading="gitlab.isConnecting.value" @click="handleConnect">
          连接
        </n-button>
        <n-button size="small" :disabled="gitlab.isConnecting.value" @click="handleRefresh">
          刷新
        </n-button>
      </n-space>
    </n-form-item>
  </n-form>
</template>