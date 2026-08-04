<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick } from "vue";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import * as api from "../api";
import type { ProtocolHierarchyNode } from "../types";
import { exportCsv } from "../export";

const tree = ref<ProtocolHierarchyNode[]>([]);
const loading = ref(false);
const treemapRef = ref<HTMLElement | null>(null);
let treemapChart: echarts.ECharts | null = null;

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function flattenTree(nodes: ProtocolHierarchyNode[], depth: number = 0): { depth: number; node: ProtocolHierarchyNode }[] {
  let result: { depth: number; node: ProtocolHierarchyNode }[] = [];
  for (const n of nodes) {
    result.push({ depth, node: n });
    if (n.children.length > 0) {
      result = result.concat(flattenTree(n.children, depth + 1));
    }
  }
  return result;
}

async function handleExport() {
  const flat = flattenTree(tree.value);
  const headers = ["协议", "数据包数", "数据量", "占比"];
  const rows = flat.map(({ depth, node: n }) => [
    "\u00A0\u00A0".repeat(depth) + n.protocol,
    n.count,
    n.bytes,
    n.percent.toFixed(2) + "%",
  ]);
  exportCsv(headers, rows);
}

function textFilter(value: string, row: any, field: string): boolean {
  if (!value) return true;
  return String(row[field]).toLowerCase().includes(value.toLowerCase());
}

onMounted(async () => {
  loading.value = true;
  try {
    tree.value = await api.getProtocolHierarchy();
    await nextTick();
    renderTreemap();
  } catch (e: any) {
    ElMessage.error(`获取协议层次统计失败: ${e}`);
  } finally {
    loading.value = false;
  }
});

function handleResize() {
  treemapChart?.resize();
}

onUnmounted(() => {
  window.removeEventListener("resize", handleResize);
  treemapChart?.dispose();
});

function toTreemapData(nodes: ProtocolHierarchyNode[]): any[] {
  return nodes.map((n) => ({
    name: n.protocol,
    value: n.bytes,
    count: n.count,
    children: n.children.length ? toTreemapData(n.children) : undefined,
  }));
}

function renderTreemap() {
  if (!treemapRef.value || tree.value.length === 0) return;
  treemapChart?.dispose();
  treemapChart = echarts.init(treemapRef.value);
  treemapChart.setOption({
    title: { text: "协议层次流量分布", left: "center", textStyle: { fontSize: 14 } },
    tooltip: {
      formatter: (p: any) => {
        const count = p.data.count ?? 0;
        return `${p.name}<br/>数据包: ${count}<br/>数据量: ${formatBytes(p.value)}`;
      },
    },
    series: [
      {
        type: "treemap",
        roam: false,
        nodeClick: "zoomToNode",
        top: 40,
        bottom: 8,
        left: 8,
        right: 8,
        label: {
          show: true,
          formatter: (p: any) => `${p.name}\n${formatBytes(p.value)}`,
          fontSize: 11,
        },
        upperLabel: { show: true, height: 22 },
        levels: [
          { itemStyle: { borderColor: "#fff", borderWidth: 0, gapWidth: 1 } },
          { itemStyle: { borderColor: "#fff", borderWidth: 2, gapWidth: 2 } },
          { colorSaturation: [0.35, 0.5], itemStyle: { borderColor: "#fff", borderWidth: 1, gapWidth: 1 } },
          { colorSaturation: [0.3, 0.5] },
        ],
        data: toTreemapData(tree.value),
      },
    ],
  });
  window.addEventListener("resize", handleResize);
}
</script>

<template>
  <div class="hierarchy-container" v-loading="loading">
    <template v-if="tree.length > 0">
      <!-- 矩形树图 -->
      <div class="chart-wrapper">
        <div ref="treemapRef" class="treemap-chart"></div>
      </div>

      <!-- 协议层次树表 -->
      <div class="tree-section">
        <h4>协议层次结构</h4>
        <el-button size="small" class="export-btn" @click="handleExport">导出</el-button>
        <el-table
          :data="tree"
          row-key="id"
          border
          size="small"
          default-expand-all
          :tree-props="{ children: 'children' }"
          max-height="400"
        >
          <el-table-column prop="protocol" label="协议" min-width="260" :filter-method="(v: string, r: any) => textFilter(v, r, 'protocol')" />
          <el-table-column prop="count" label="数据包数" width="120" align="right" />
          <el-table-column label="数据量" width="120" align="right">
            <template #default="{ row }">{{ formatBytes(row.bytes) }}</template>
          </el-table-column>
          <el-table-column label="占比" width="180" align="right">
            <template #default="{ row }">
              <div class="percent-cell">
                <el-progress
                  :percentage="Math.min(row.percent, 100)"
                  :stroke-width="8"
                  :show-text="false"
                  :color="row.percent >= 50 ? '#409eff' : row.percent >= 10 ? '#67c23a' : '#e6a23c'"
                />
                <span class="percent-text">{{ row.percent.toFixed(2) }}%</span>
              </div>
            </template>
          </el-table-column>
        </el-table>
      </div>
    </template>
  </div>
</template>

<style scoped>
.hierarchy-container {
  height: 100%;
  overflow: auto;
  background: #fff;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.chart-wrapper {
  background: #fff;
  border: 1px solid #ebeef5;
  border-radius: 8px;
  padding: 8px;
}

.treemap-chart {
  height: 300px;
  width: 100%;
}

.tree-section h4 {
  margin: 0 0 8px 0;
  font-size: 14px;
  color: #303133;
}

.tree-section {
  position: relative;
}

.export-btn {
  position: absolute;
  right: 0;
  top: 0;
}

.percent-cell {
  display: flex;
  align-items: center;
  gap: 8px;
}

.percent-cell :deep(.el-progress) {
  flex: 1;
}

.percent-text {
  width: 56px;
  text-align: right;
  font-size: 12px;
  color: #606266;
}
</style>
