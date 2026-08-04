<script setup lang="ts">
import { ref, onMounted, onUnmounted, nextTick, computed } from "vue";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import * as api from "../api";
import type { Statistics } from "../types";
import { exportCsv } from "../export";

const stats = ref<Statistics | null>(null);
const loading = ref(false);

const protoChartRef = ref<HTMLElement | null>(null);
const sizeChartRef = ref<HTMLElement | null>(null);
const timeChartRef = ref<HTMLElement | null>(null);

let protoChart: echarts.ECharts | null = null;
let sizeChart: echarts.ECharts | null = null;
let timeChart: echarts.ECharts | null = null;

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

onMounted(async () => {
  loading.value = true;
  try {
    stats.value = await api.getStatistics();
    await nextTick();
    renderCharts();
  } catch (e: any) {
    ElMessage.error(`获取统计信息失败: ${e}`);
  } finally {
    loading.value = false;
  }
});

function handleResize() {
  protoChart?.resize();
  sizeChart?.resize();
  timeChart?.resize();
}

onUnmounted(() => {
  window.removeEventListener("resize", handleResize);
  protoChart?.dispose();
  sizeChart?.dispose();
  timeChart?.dispose();
});

function renderCharts() {
  if (!stats.value) return;
  renderProtoChart();
  renderSizeChart();
  renderTimeChart();
  window.addEventListener("resize", handleResize);
}

function renderProtoChart() {
  if (!protoChartRef.value) return;
  protoChart?.dispose();
  protoChart = echarts.init(protoChartRef.value);
  const data = stats.value!.protocol_stats.slice(0, 10);
  protoChart.setOption({
    title: { text: "协议占比", left: "center", textStyle: { fontSize: 14 } },
    tooltip: { trigger: "item", formatter: "{b}: {c} ({d}%)" },
    legend: { orient: "vertical", left: "left", top: "middle", type: "scroll" },
    series: [
      {
        type: "pie",
        radius: ["40%", "70%"],
        center: ["60%", "50%"],
        data: data.map((d) => ({ name: d.protocol, value: d.count })),
        emphasis: { itemStyle: { shadowBlur: 10, shadowOffsetX: 0, shadowColor: "rgba(0,0,0,0.5)" } },
        label: { show: false },
      },
    ],
  });
}

function renderSizeChart() {
  if (!sizeChartRef.value) return;
  sizeChart?.dispose();
  sizeChart = echarts.init(sizeChartRef.value);
  const data = stats.value!.size_distribution;
  sizeChart.setOption({
    title: { text: "数据包大小分布", left: "center", textStyle: { fontSize: 14 } },
    tooltip: { trigger: "axis" },
    xAxis: { type: "category", data: data.map((d) => d.label), name: "字节" },
    yAxis: { type: "value", name: "数量" },
    series: [
      {
        type: "bar",
        data: data.map((d) => d.count),
        itemStyle: { color: "#409eff" },
      },
    ],
  });
}

function renderTimeChart() {
  if (!timeChartRef.value) return;
  timeChart?.dispose();
  timeChart = echarts.init(timeChartRef.value);
  const data = stats.value!.protocol_stats.slice(0, 8);
  timeChart.setOption({
    title: { text: "协议数据量对比", left: "center", textStyle: { fontSize: 14 } },
    tooltip: { trigger: "axis", axisPointer: { type: "shadow" } },
    xAxis: { type: "value", name: "字节" },
    yAxis: { type: "category", data: data.map((d) => d.protocol), inverse: true },
    series: [
      {
        type: "bar",
        data: data.map((d) => d.bytes),
        itemStyle: { color: "#67c23a" },
      },
    ],
  });
}

const summaryCards = computed(() => {
  if (!stats.value) return [];
  const s = stats.value;
  return [
    { label: "总数据包", value: s.total_packets, unit: "个", color: "#409eff" },
    { label: "总流量", value: formatBytes(s.total_bytes), unit: "", color: "#67c23a" },
    { label: "最小包", value: s.min_size, unit: "B", color: "#e6a23c" },
    { label: "最大包", value: s.max_size, unit: "B", color: "#f56c6c" },
    { label: "平均包大小", value: s.avg_size.toFixed(1), unit: "B", color: "#909399" },
    { label: "持续时间", value: s.duration.toFixed(2), unit: "s", color: "#9c27b0" },
  ];
});

function handleExport() {
  const headers = ["协议", "数据包数", "数据量", "占比"];
  const rows = stats.value!.protocol_stats.map((p) => [
    p.protocol,
    p.count,
    p.bytes,
    p.percent.toFixed(2) + "%",
  ]);
  exportCsv(headers, rows);
}

const protoTableFilters = computed(() => {
  if (!stats.value) return [];
  return stats.value.protocol_stats.map((p) => ({ text: p.protocol, value: p.protocol }));
});
</script>

<template>
  <div class="stats-container" v-loading="loading">
    <template v-if="stats">
      <!-- 摘要卡片 -->
      <div class="summary-cards">
        <div v-for="card in summaryCards" :key="card.label" class="summary-card">
          <div class="card-value" :style="{ color: card.color }">
            {{ card.value }}<span class="card-unit">{{ card.unit }}</span>
          </div>
          <div class="card-label">{{ card.label }}</div>
        </div>
      </div>

      <!-- 图表区 -->
      <div class="charts-grid">
        <div class="chart-wrapper">
          <div ref="protoChartRef" class="chart"></div>
        </div>
        <div class="chart-wrapper">
          <div ref="sizeChartRef" class="chart"></div>
        </div>
        <div class="chart-wrapper">
          <div ref="timeChartRef" class="chart"></div>
        </div>
      </div>

      <!-- 协议明细表 -->
      <div class="proto-table">
        <h4>协议统计明细</h4>
        <el-button size="small" class="export-btn" @click="handleExport">导出</el-button>
        <el-table :data="stats.protocol_stats" border size="small" max-height="200">
          <el-table-column prop="protocol" label="协议" :filters="protoTableFilters" :filter-method="(v: string, r: any) => r.protocol === v" />
          <el-table-column prop="count" label="数据包数" width="120" align="right" sortable />
          <el-table-column label="数据量" width="120" align="right">
            <template #default="{ row }">{{ formatBytes(row.bytes) }}</template>
          </el-table-column>
          <el-table-column prop="percent" label="占比" width="100" align="right" sortable>
            <template #default="{ row }">{{ row.percent.toFixed(2) }}%</template>
          </el-table-column>
        </el-table>
      </div>
    </template>
  </div>
</template>

<style scoped>
.stats-container {
  height: 100%;
  overflow: auto;
  background: #fff;
  padding: 12px;
}

.summary-cards {
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 12px;
  margin-bottom: 16px;
}

.summary-card {
  background: #f5f7fa;
  border-radius: 8px;
  padding: 12px;
  text-align: center;
}

.card-value {
  font-size: 22px;
  font-weight: bold;
}

.card-unit {
  font-size: 12px;
  margin-left: 2px;
}

.card-label {
  font-size: 12px;
  color: #909399;
  margin-top: 4px;
}

.charts-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
  margin-bottom: 16px;
}

.chart-wrapper {
  background: #fff;
  border: 1px solid #ebeef5;
  border-radius: 8px;
  padding: 8px;
}

.chart {
  height: 280px;
  width: 100%;
}

.proto-table h4 {
  margin: 0 0 8px 0;
  font-size: 14px;
  color: #303133;
}

.proto-table {
  position: relative;
}

.export-btn {
  position: absolute;
  right: 0;
  top: 0;
}
</style>
