<script setup>
import { computed, inject, ref, watch } from "vue";
import {
  NCard,
  NDescriptions,
  NDescriptionsItem,
  NButton,
  NSpin,
  NEmpty,
  NList,
  NListItem,
  NCode,
  NText,
  useMessage,
} from "naive-ui";

const gitlab = inject("gitlab");
const message = useMessage();
const commitsError = ref("");
const isLoadingCommits = ref(false);

// ── Derived state ──────────────────────────────────────────────
const node = computed(() => gitlab.selectedNode.value);
const isGroup = computed(() => node.value?.nodeType === "group");
const isProject = computed(() => node.value?.nodeType === "project");

// DEBUG: track node key changes
watch(
  () => node.value?.key,
  (k) => console.log("[tes] DetailPanel node key:", k)
);

const groupFields = computed(() => {
  if (!node.value || !isGroup.value) return [];
  const d = node.value.rawData || {};
  return [
    { label: "名称", value: d.name || "-" },
    { label: "完整路径", value: d.full_path || "-" },
    { label: "可见性", value: d.visibility || "-" },
    { label: "Web URL", value: d.web_url || "-", link: true },
  ];
});

const projectFields = computed(() => {
  if (!node.value || !isProject.value) return [];
  const d = node.value.rawData || {};
  return [
    { label: "名称", value: d.name || "-" },
    { label: "完整路径", value: d.path_with_namespace || "-" },
    { label: "默认分支", value: d.default_branch || "-" },
    { label: "最后活动", value: formatDate(d.last_activity_at) },
    { label: "Web URL", value: d.web_url || "-", link: true },
  ];
});

// ── Commits ────────────────────────────────────────────────────
const commitEntries = ref([]);

async function loadAndShowCommits() {
  if (!isProject.value || !node.value) return;
  isLoadingCommits.value = true;
  commitsError.value = "";

  try {
    const result = await gitlab.loadCommits(node.value);
    if (result && result.error) {
      commitsError.value = result.error;
      commitEntries.value = [];
    } else if (Array.isArray(result)) {
      commitEntries.value = result;
    } else {
      commitEntries.value = [];
    }
  } catch (e) {
    commitsError.value = String(e);
    commitEntries.value = [];
  } finally {
    isLoadingCommits.value = false;
  }
}

watch(
  () => node.value,
  (newNode, oldNode) => {
    if (newNode && newNode.nodeType === "project") {
      if (!oldNode || oldNode.key !== newNode.key) {
        loadAndShowCommits();
      }
    } else {
      commitEntries.value = [];
      commitsError.value = "";
    }
  },
  { immediate: true }
);

// ── Clipboard ──────────────────────────────────────────────────
function copyToClipboard(text) {
  if (!text || text === "-") return;
  navigator.clipboard.writeText(text).then(
    () =>
      message.success(
        `已复制: ${text.length > 50 ? text.slice(0, 50) + "..." : text}`
      ),
    () => message.error("复制失败")
  );
}

function copyCloneUrl(type) {
  if (!node.value || !isProject.value) return;
  const d = node.value.rawData || {};
  const url = type === "ssh" ? d.ssh_url_to_repo : d.http_url_to_repo;
  if (url) {
    const cmd = `git clone ${url}`;
    navigator.clipboard.writeText(cmd).then(
      () => message.success("已复制 clone 命令"),
      () => message.error("复制失败")
    );
  }
}

// ── Helpers ────────────────────────────────────────────────────
function formatDate(isoStr) {
  if (!isoStr) return "-";
  try {
    const d = new Date(isoStr);
    return d.toLocaleString("zh-CN", {
      year: "numeric",
      month: "2-digit",
      day: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
      second: "2-digit",
    });
  } catch {
    return isoStr;
  }
}
</script>

<template>
  <div :key="node?.key || '__empty__'" style="display:flex;flex-direction:column;gap:10px">
    <!-- Group Detail -->
    <n-card v-if="isGroup" title="Group 详情" size="small">
      <n-descriptions label-placement="left" :column="1" size="small">
        <n-descriptions-item
          v-for="field in groupFields"
          :key="field.label"
          :label="field.label"
        >
          <n-text
            v-if="!field.link"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </n-text>
          <n-text
            v-else
            type="info"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </n-text>
        </n-descriptions-item>
      </n-descriptions>
    </n-card>

    <!-- Project Detail -->
    <n-card v-if="isProject" title="Project 详情" size="small">
      <n-descriptions label-placement="left" :column="1" size="small">
        <n-descriptions-item
          v-for="field in projectFields"
          :key="field.label"
          :label="field.label"
        >
          <n-text
            v-if="!field.link"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </n-text>
          <n-text
            v-else
            type="info"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </n-text>
        </n-descriptions-item>
      </n-descriptions>
      <div style="display:flex;gap:8px;margin-top:8px">
        <n-button size="small" @click="copyCloneUrl('http')">
          复制 HTTP
        </n-button>
        <n-button size="small" @click="copyCloneUrl('ssh')">
          复制 SSH
        </n-button>
      </div>
    </n-card>

    <!-- Commits -->
    <n-card v-if="isProject" title="最近提交" size="small">
      <n-spin :show="isLoadingCommits" size="small">
        <n-text v-if="commitsError" type="error">
          ❌ {{ commitsError }}
        </n-text>
        <n-empty
          v-else-if="commitEntries.length === 0"
          description="暂无提交记录"
          size="small"
        />
        <n-list v-else>
          <n-list-item v-for="(c, i) in commitEntries" :key="i">
            <div style="display:flex;flex-direction:column;gap:4px">
              <div style="display:flex;gap:8px;align-items:center">
                <n-code>{{ c.short_id }}</n-code>
                <n-text depth="3">{{ c.author_name }}</n-text>
                <n-text depth="3">{{ formatDate(c.committed_date) }}</n-text>
              </div>
              <n-text>{{ c.title }}</n-text>
            </div>
          </n-list-item>
        </n-list>
      </n-spin>
    </n-card>

    <!-- Empty State -->
    <n-empty
      v-if="!isGroup && !isProject"
      description="选择 Group 或 Project 查看详情"
      size="small"
    />
  </div>
</template>