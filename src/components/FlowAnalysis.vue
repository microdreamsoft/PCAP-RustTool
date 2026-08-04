<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick } from "vue";
import { ElMessage } from "element-plus";
import * as echarts from "echarts";
import * as api from "../api";
import { useStore } from "../store";
import type { Flow, FlowReassembly } from "../types";
import { exportCsv } from "../export";

const store = useStore();
const flows = ref<Flow[]>([]);
const searchStreamId = ref("");
const selectedProtocol = ref("");
const loading = ref(false);

const protocolOptions = computed(() => {
  const set = new Set<string>();
  flows.value.forEach((f) => set.add(f.protocol));
  return Array.from(set).sort();
});

const flowTypeFilters = computed(() => {
  const set = new Set(flows.value.map((f) => f.flow_type));
  return Array.from(set).sort().map((t) => ({ text: t, value: t }));
});

function textFilter(value: string, row: any, field: string): boolean {
  if (!value) return true;
  return String(row[field] ?? "").toLowerCase().includes(value.toLowerCase());
}

const filteredFlows = computed(() => {
  const q = searchStreamId.value.trim().toLowerCase();
  const proto = selectedProtocol.value;
  return flows.value.filter((f) => {
    if (q && !String(f.stream_id).toLowerCase().includes(q)) return false;
    if (proto && f.protocol !== proto) return false;
    return true;
  });
});
const reassembly = ref<FlowReassembly | null>(null);
const reassemblyLoading = ref(false);
const reassemblyVisible = ref(false);
const timelineRef = ref<HTMLElement | null>(null);

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

let timelineChart: echarts.ECharts | null = null;

function handleResize() {
  timelineChart?.resize();
}

onUnmounted(() => {
  window.removeEventListener("resize", handleResize);
  timelineChart?.dispose();
});

onMounted(async () => {
  loading.value = true;
  try {
    flows.value = await api.getFlows();
    await nextTick();
    renderTimeline();
  } catch (e: any) {
    ElMessage.error(`获取流信息失败: ${e}`);
  } finally {
    loading.value = false;
  }
});

function renderTimeline() {
  if (!timelineRef.value) return;
  timelineChart?.dispose();
  timelineChart = echarts.init(timelineRef.value);

  const topFlows = flows.value.slice(0, 20);
  const categories = topFlows.map((f) => `${f.flow_type} #${f.stream_id}`);
  const series: echarts.SeriesOption[] = [];

  for (let i = 0; i < topFlows.length; i++) {
    const f = topFlows[i];
    series.push({
      type: "custom",
      renderItem: (_params: any, api: any) => {
        const start = api.coord([f.start_time, i]);
        const end = api.coord([f.end_time, i]);
        const height = api.size([0, 1])[1] * 0.5;
        return {
          type: "rect",
          shape: {
            x: start[0],
            y: start[1] - height / 2,
            width: Math.max(end[0] - start[0], 2),
            height: height,
          },
          style: {
            fill: f.flow_type === "TCP" ? "#409eff" : "#67c23a",
            opacity: 0.7,
          },
        };
      },
      data: [[f.start_time, i, f.end_time]],
      encode: { x: 0, y: 1 },
    } as any);
  }

  timelineChart.setOption({
    title: { text: "流量时序图", left: "center", textStyle: { fontSize: 14 } },
    tooltip: {
      formatter: (p: any) => {
        const f = topFlows[p.dataIndex];
        if (!f) return "";
        return `${f.flow_type} #${f.stream_id}<br/>${f.source}:${f.src_port} → ${f.destination}:${f.dst_port}<br/>包数: ${f.packet_count}<br/>数据量: ${formatBytes(f.byte_count)}<br/>时间: ${f.start_time.toFixed(3)}s - ${f.end_time.toFixed(3)}s`;
      },
    },
    grid: { left: 80, right: 30, top: 40, bottom: 40 },
    xAxis: { type: "value", name: "时间 (s)" },
    yAxis: { type: "category", data: categories, inverse: true },
    series,
  });
  window.addEventListener("resize", handleResize);
}

async function viewReassembly(flow: Flow) {
  reassemblyLoading.value = true;
  reassemblyVisible.value = true;
  reassembly.value = null;
  try {
    reassembly.value = await api.getFlowReassembly(flow.stream_id, flow.flow_type);
  } catch (e: any) {
    ElMessage.error(`获取流重组数据失败: ${e}`);
  } finally {
    reassemblyLoading.value = false;
  }
}

async function jumpToPacket(flow: Flow) {
  const result = await api.getPacketList(
    { page: 1, page_size: 500 },
    { port: flow.src_port },
  );
  store.packets = result.packets;
  store.totalPackets = result.total;
  store.currentFilter = { port: flow.src_port };
}

function handleExport() {
  const headers = ["类型", "协议", "流ID", "源地址", "目标地址", "包数", "数据量", "开始时间", "结束时间"];
  const rows = filteredFlows.value.map((f) => [
    f.flow_type,
    f.protocol,
    f.stream_id,
    `${f.source}:${f.src_port}`,
    `${f.destination}:${f.dst_port}`,
    f.packet_count,
    f.byte_count,
    f.start_time.toFixed(6),
    f.end_time.toFixed(6),
  ]);
  exportCsv(headers, rows);
}
</script>

<template>
  <div class="flow-container" v-loading="loading">
    <div class="flow-timeline-section">
      <div ref="timelineRef" class="timeline-chart"></div>
    </div>

    <div class="flow-table-section">
      <div class="flow-table-header">
        <h4>会话列表 ({{ filteredFlows.length }}/{{ flows.length }} 条流)</h4>
        <div class="flow-filters">
          <el-select
            v-model="selectedProtocol"
            placeholder="协议"
            clearable
            size="small"
            class="proto-filter"
          >
            <el-option v-for="p in protocolOptions" :key="p" :label="p" :value="p" />
          </el-select>
          <el-input
            v-model="searchStreamId"
            placeholder="搜索流ID"
            clearable
            size="small"
            class="stream-search"
          />
          <el-button size="small" @click="handleExport">导出</el-button>
        </div>
      </div>
      <el-table :data="filteredFlows" border size="small" max-height="300" @row-dblclick="viewReassembly">
        <el-table-column prop="flow_type" label="类型" width="60" :filters="flowTypeFilters" :filter-method="(v: string, r: any) => r.flow_type === v">
          <template #default="{ row }">
            <el-tag size="small" :type="row.flow_type === 'TCP' ? '' : 'success'">{{ row.flow_type }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="protocol" label="协议" width="110" show-overflow-tooltip>
          <template #default="{ row }">
            <el-tag size="small" type="info">{{ row.protocol }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="stream_id" label="流ID" width="80" align="right" sortable />
        <el-table-column label="源地址" min-width="180" show-overflow-tooltip :filter-method="(v: string, r: any) => textFilter(v, r, 'source') || textFilter(v, { src_port: r.src_port }, 'src_port')">
          <template #default="{ row }">{{ row.source }}:{{ row.src_port }}</template>
        </el-table-column>
        <el-table-column label="目标地址" min-width="180" show-overflow-tooltip :filter-method="(v: string, r: any) => textFilter(v, r, 'destination') || textFilter(v, { dst_port: r.dst_port }, 'dst_port')">
          <template #default="{ row }">{{ row.destination }}:{{ row.dst_port }}</template>
        </el-table-column>
        <el-table-column prop="packet_count" label="包数" width="80" align="right" sortable />
        <el-table-column label="数据量" width="100" align="right" sortable :sort-by="'byte_count'">
          <template #default="{ row }">{{ formatBytes(row.byte_count) }}</template>
        </el-table-column>
        <el-table-column label="持续时间" width="100" align="right">
          <template #default="{ row }">{{ (row.end_time - row.start_time).toFixed(3) }}s</template>
        </el-table-column>
        <el-table-column label="操作" width="160" fixed="right">
          <template #default="{ row }">
            <el-button size="small" link type="primary" @click="viewReassembly(row)">重组</el-button>
            <el-button size="small" link type="primary" @click="jumpToPacket(row)">查看包</el-button>
          </template>
        </el-table-column>
      </el-table>
    </div>

    <!-- 流重组对话框 -->
    <el-dialog v-model="reassemblyVisible" title="流重组数据" width="800px" top="5vh">
      <div v-loading="reassemblyLoading">
        <template v-if="reassembly">
          <el-descriptions :column="3" border size="small" style="margin-bottom: 12px">
            <el-descriptions-item label="流ID">{{ reassembly.stream_id }}</el-descriptions-item>
            <el-descriptions-item label="类型">{{ reassembly.flow_type }}</el-descriptions-item>
            <el-descriptions-item label="总数据量">{{ formatBytes(reassembly.total_bytes) }}</el-descriptions-item>
          </el-descriptions>

          <el-tabs>
            <el-tab-pane label="客户端 → 服务端">
              <pre class="reassembly-text">{{ reassembly.client_data || '(无数据)' }}</pre>
            </el-tab-pane>
            <el-tab-pane label="服务端 → 客户端">
              <pre class="reassembly-text">{{ reassembly.server_data || '(无数据)' }}</pre>
            </el-tab-pane>
          </el-tabs>
        </template>
      </div>
    </el-dialog>
  </div>
</template>

<style scoped>
.flow-container {
  height: 100%;
  overflow: auto;
  background: #fff;
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.timeline-chart {
  height: 250px;
  width: 100%;
  border: 1px solid #ebeef5;
  border-radius: 8px;
}

.flow-table-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}

.flow-table-header h4 {
  margin: 0;
  font-size: 14px;
  color: #303133;
}

.flow-filters {
  display: flex;
  align-items: center;
  gap: 8px;
}

.proto-filter {
  width: 130px;
}

.stream-search {
  width: 200px;
}

.flow-table-section h4 {
  margin: 0 0 8px 0;
  font-size: 14px;
  color: #303133;
}

.reassembly-text {
  background: #1e1e1e;
  color: #d4d4d4;
  padding: 12px;
  border-radius: 4px;
  font-family: "Consolas", "Courier New", monospace;
  font-size: 12px;
  max-height: 400px;
  overflow: auto;
  white-space: pre-wrap;
  word-break: break-all;
}
</style>
