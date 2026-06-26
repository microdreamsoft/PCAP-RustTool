<script setup lang="ts">
import { computed } from "vue";
import type { FileInfo, TsharkInfo } from "../types";

const props = defineProps<{
  fileInfo: FileInfo | null;
  tsharkInfo: TsharkInfo | null;
  loading: boolean;
}>();

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  if (bytes < 1024 * 1024 * 1024) return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
  return `${(bytes / (1024 * 1024 * 1024)).toFixed(2)} GB`;
}

function formatDuration(seconds: number): string {
  if (seconds < 1) return `${(seconds * 1000).toFixed(0)} ms`;
  if (seconds < 60) return `${seconds.toFixed(2)} s`;
  const m = Math.floor(seconds / 60);
  const s = (seconds % 60).toFixed(0);
  return `${m}m ${s}s`;
}

const display = computed(() => {
  if (!props.fileInfo) return null;
  const f = props.fileInfo;
  return {
    filename: f.filename,
    size: formatBytes(f.size),
    count: f.packet_count,
    min: f.min_size,
    max: f.max_size,
    avg: f.avg_size.toFixed(1),
    total: formatBytes(f.total_bytes),
    duration: formatDuration(f.duration),
  };
});
</script>

<template>
  <div class="status-bar">
    <template v-if="loading">
      <el-icon class="is-loading"><Loading /></el-icon>
      <span>加载中...</span>
    </template>
    <template v-else-if="display">
      <span class="status-item">
        <strong>文件:</strong> {{ display.filename }} ({{ display.size }})
      </span>
      <el-divider direction="vertical" />
      <span class="status-item">
        <strong>数据包:</strong> {{ display.count }}
      </span>
      <el-divider direction="vertical" />
      <span class="status-item">
        <strong>大小:</strong> 最小 {{ display.min }}B · 最大 {{ display.max }}B · 平均 {{ display.avg }}B
      </span>
      <el-divider direction="vertical" />
      <span class="status-item">
        <strong>总流量:</strong> {{ display.total }}
      </span>
      <el-divider direction="vertical" />
      <span class="status-item">
        <strong>持续时间:</strong> {{ display.duration }}
      </span>
    </template>
    <template v-else>
      <span class="status-item muted">未打开文件</span>
    </template>

    <span class="spacer" />

    <span class="status-item muted" v-if="tsharkInfo?.found">
      tshark: {{ tsharkInfo.version }}
    </span>
    <span class="status-item error" v-else>
      tshark 未检测到
    </span>
  </div>
</template>

<style scoped>
.status-bar {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 6px 12px;
  background: #fff;
  border-top: 1px solid #e4e7ed;
  font-size: 12px;
  color: #606266;
  flex-shrink: 0;
  overflow: hidden;
  white-space: nowrap;
}

.status-item {
  display: inline-flex;
  align-items: center;
  gap: 2px;
}

.status-item strong {
  color: #303133;
}

.muted {
  color: #909399;
}

.error {
  color: #f56c6c;
}

.spacer {
  flex: 1;
}

.el-divider--vertical {
  margin: 0 4px;
}
</style>
