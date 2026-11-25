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
    <!-- Official GitLab Tanuki icon + wordmark -->
    <svg viewBox="0 0 494 455" height="18" style="flex-shrink:0;margin-right:2px">
      <g transform="translate(-359,-360)">
        <g transform="translate(999.999975,587.666648) scale(1,-1) translate(-999.999975,-587.666648) translate(0,0.999996)">
          <g transform="translate(358.666658,358.666658)">
            <g transform="translate(0.532,0.774933)">
              <path d="M491.999988,194.666662 L464.441322,279.481326 L409.82399,447.578655 C407.014656,456.226655 394.778657,456.226655 391.96799,447.578655 L337.349325,279.481326 L155.982663,279.481326 L101.362664,447.578655 C98.5533309,456.226655 86.3173312,456.226655 83.5066646,447.578655 L28.8893326,279.481326 L1.33199997,194.666662 C-1.18266664,186.930662 1.57199996,178.455996 8.1519998,173.674662 L246.665327,0.385333324 L485.179988,173.674662 C491.759988,178.455996 494.513321,186.930662 491.999988,194.666662" fill="#FC6D26"/>
            </g>
            <g transform="translate(155.197863,1.160267)">
              <path d="M91.9999977,0 L91.9999977,0 L182.683995,279.095993 L1.31599997,279.095993 L91.9999977,0 L91.9999977,0 Z" fill="#E24329"/>
            </g>
            <g transform="translate(28.531199,1.1608)">
              <path d="M218.666661,0 L127.982663,279.09466 L0.890666644,279.09466 L218.666661,0 L218.666661,0 Z" fill="#FC6D26"/>
            </g>
            <g transform="translate(0.088533,0.255867)">
              <path d="M29.3333326,279.999993 L29.3333326,279.999993 L1.77466662,195.185328 C-0.738666648,187.449329 2.01466662,178.974662 8.59599979,174.194662 L247.109327,0.905333311 L29.3333326,279.999993 L29.3333326,279.999993 Z" fill="#FCA326"/>
            </g>
            <g transform="translate(29.421866,280.255593)">
              <path d="M0,0 L127.091997,0 L72.4733315,168.097329 C69.6626649,176.746662 57.4266652,176.746662 54.617332,168.097329 L0,0 L0,0 Z" fill="#E24329"/>
            </g>
            <g transform="translate(247.19786,1.1608)">
              <path d="M0,0 L90.6839977,279.09466 L217.775995,279.09466 L0,0 L0,0 Z" fill="#FC6D26"/>
            </g>
            <g transform="translate(246.307061,0.255867)">
              <path d="M218.666661,279.999993 L218.666661,279.999993 L246.225327,195.185328 C248.73866,187.449329 245.985327,178.974662 239.403994,174.194662 L0.890666644,0.905333311 L218.666661,279.999993 L218.666661,279.999993 Z" fill="#FCA326"/>
            </g>
            <g transform="translate(336.973725,280.255593)">
              <path d="M127.999997,0 L0.907999977,0 L55.5266653,168.097329 C58.3373319,176.746662 70.5733316,176.746662 73.3826648,168.097329 L127.999997,0 L127.999997,0 Z" fill="#E24329"/>
            </g>
          </g>
        </g>
      </g>
    </svg>
    <n-text depth="1" style="font-weight:800;font-size:13px;letter-spacing:0.3px">GitLab</n-text>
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