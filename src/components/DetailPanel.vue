<script setup>
import { computed, inject, ref } from "vue";
import { NCard, NDescriptions, NDescriptionsItem, NButton, NSpace, NSpin, useMessage } from "naive-ui";

const gitlab = inject("gitlab");
const message = useMessage();
const commits = ref(null);
const commitsError = ref("");
const isLoadingCommits = ref(false);

// ── Derived state ──────────────────────────────────────────────
const node = computed(() => gitlab.selectedNode.value);
const isGroup = computed(() => node.value?.nodeType === "group");
const isProject = computed(() => node.value?.nodeType === "project");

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

// Watch for project selection → load commits
import { watch } from "vue";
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
    () => message.success(`已复制: ${text.length > 50 ? text.slice(0, 50) + "..." : text}`),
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
      () => message.success(`已复制 clone 命令`),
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
  <div class="detail-section">
    <!-- Group Detail -->
    <n-card v-if="isGroup" title="Group 详情" size="small" class="detail-card">
      <n-descriptions label-placement="left" :column="1" size="small">
        <n-descriptions-item
          v-for="field in groupFields"
          :key="field.label"
          :label="field.label"
        >
          <span
            class="detail-value"
            :class="{ link: field.link }"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </span>
        </n-descriptions-item>
      </n-descriptions>
    </n-card>

    <!-- Project Detail -->
    <n-card v-if="isProject" title="Project 详情" size="small" class="detail-card">
      <n-descriptions label-placement="left" :column="1" size="small">
        <n-descriptions-item
          v-for="field in projectFields"
          :key="field.label"
          :label="field.label"
        >
          <span
            class="detail-value"
            :class="{ link: field.link }"
            @dblclick="copyToClipboard(field.value)"
          >
            {{ field.value }}
          </span>
        </n-descriptions-item>
      </n-descriptions>
      <n-space style="margin-top: 8px">
        <n-button size="small" @click="copyCloneUrl('http')">
          复制 HTTP
        </n-button>
        <n-button size="small" @click="copyCloneUrl('ssh')">
          复制 SSH
        </n-button>
      </n-space>
    </n-card>

    <!-- Commits -->
    <n-card
      v-if="isProject"
      title="最近提交"
      size="small"
      class="detail-card commits-card"
    >
      <n-spin :show="isLoadingCommits" size="small">
        <div v-if="commitsError" class="empty-hint error">
          ❌ {{ commitsError }}
        </div>
        <div v-else-if="commitEntries.length === 0" class="empty-hint">
          暂无提交记录
        </div>
        <div v-else class="commits-list">
          <div
            v-for="(c, i) in commitEntries"
            :key="i"
            class="commit-item"
          >
            <div class="commit-header">
              <code class="commit-sha">{{ c.short_id }}</code>
              <span class="commit-author">{{ c.author_name }}</span>
              <span class="commit-date">{{
                formatDate(c.committed_date)
              }}</span>
            </div>
            <div class="commit-title">{{ c.title }}</div>
          </div>
        </div>
      </n-spin>
    </n-card>

    <!-- Empty State -->
    <div
      v-if="!isGroup && !isProject"
      class="empty-hint"
    >
      选择 Group 或 Project 查看详情
    </div>
  </div>
</template>

<style scoped>
.detail-section {
  display: flex;
  flex-direction: column;
  gap: 10px;
  height: 100%;
}
.detail-card {
  flex-shrink: 0;
}
.commits-card {
  flex: 1;
  overflow-y: auto;
}
.detail-value {
  cursor: default;
  font-size: 13px;
}
.detail-value.link {
  color: var(--n-color-target, #2080f0);
}
.empty-hint {
  color: var(--n-text-color-disabled, #999);
  font-size: 13px;
  text-align: center;
  padding: 20px 0;
}
.empty-hint.error {
  color: var(--n-color-error, #d03050);
}
.commits-list {
  max-height: 300px;
  overflow-y: auto;
}
.commit-item {
  padding: 6px 0;
  border-bottom: 1px solid var(--n-border-color, #eee);
}
.commit-item:last-child {
  border-bottom: none;
}
.commit-header {
  display: flex;
  gap: 8px;
  font-size: 12px;
  align-items: center;
  flex-wrap: wrap;
}
.commit-sha {
  background: var(--n-color-embedded, #f0f0f0);
  padding: 1px 5px;
  border-radius: 3px;
  font-size: 12px;
}
.commit-author {
  color: var(--n-text-color-secondary, #666);
}
.commit-date {
  color: var(--n-text-color-disabled, #999);
  margin-left: auto;
}
.commit-title {
  font-size: 13px;
  margin-top: 2px;
  color: var(--n-text-color, #333);
}
</style>