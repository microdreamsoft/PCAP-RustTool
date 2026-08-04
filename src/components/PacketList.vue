<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { ElMessage } from "element-plus";
import { useStore } from "../store";
import * as api from "../api";
import type { PacketInfo } from "../types";
import { exportCsv } from "../export";

const store = useStore();
const searchQuery = ref("");
const sortProp = ref("number");
const sortOrder = ref<"ascending" | "descending" | null>("ascending");

const protocolColors: Record<string, string> = {
  TCP: "#409eff",
  UDP: "#67c23a",
  HTTP: "#e6a23c",
  HTTPS: "#f56c6c",
  TLS: "#f56c6c",
  TLSv1: "#f56c6c",
  DNS: "#909399",
  ARP: "#9c27b0",
  ICMP: "#00bcd4",
};

function protocolColor(proto: string): string {
  for (const key of Object.keys(protocolColors)) {
    if (proto.toUpperCase().includes(key.toUpperCase())) return protocolColors[key];
  }
  return "#303133";
}

function formatTime(t: number): string {
  return t.toFixed(6);
}

function handleRowClick(row: PacketInfo) {
  store.selectPacket(row);
}

function handleSortChange({ prop, order }: { prop: string; order: string | null }) {
  sortProp.value = prop;
  sortOrder.value = order as any;
}

const sortedPackets = computed(() => {
  const list = [...store.packets];
  const prop = sortProp.value;
  const order = sortOrder.value;
  if (!order) return list;
  const dir = order === "ascending" ? 1 : -1;
  list.sort((a: any, b: any) => {
    const va = a[prop];
    const vb = b[prop];
    if (typeof va === "number" && typeof vb === "number") return (va - vb) * dir;
    return String(va).localeCompare(String(vb)) * dir;
  });
  return list;
});

const totalRows = computed(() => store.totalPackets);

async function handleSearch() {
  const q = searchQuery.value.trim();
  if (!q) {
    await store.loadPackets();
    return;
  }
  try {
    const result = await api.searchPackets(q, 1000);
    store.packets = result.packets;
    store.totalPackets = result.total;
  } catch (e: any) {
    ElMessage.error(`搜索失败: ${e}`);
  }
}

async function handleSearchClear() {
  searchQuery.value = "";
  await store.loadPackets();
}

function handleExport() {
  const headers = ["序号", "时间", "源地址", "目标地址", "协议", "长度", "信息"];
  const rows = sortedPackets.value.map((p) => [
    p.number,
    p.time_relative.toFixed(6),
    p.source,
    p.destination,
    p.protocol,
    p.length,
    p.info,
  ]);
  exportCsv(headers, rows);
}

function textFilter(value: string, row: any, field: string): boolean {
  if (!value) return true;
  return String(row[field]).toLowerCase().includes(value.toLowerCase());
}

function protoFilter(value: string, row: any): boolean {
  return String(row.protocol) === value;
}

const protocolFilters = computed(() => {
  const set = new Set(store.packets.map((p) => p.protocol));
  return Array.from(set).sort().map((p) => ({ text: p, value: p }));
});

onMounted(() => {});
</script>

<template>
  <div class="packet-list-container">
    <div class="search-bar">
      <el-input
        v-model="searchQuery"
        placeholder="搜索源/目标地址、协议、信息..."
        clearable
        style="width: 400px"
        @keyup.enter="handleSearch"
        @clear="handleSearchClear"
      >
        <template #append>
          <el-button @click="handleSearch">搜索</el-button>
        </template>
      </el-input>
      <span class="result-count">共 {{ totalRows }} 个数据包</span>
      <el-button size="small" @click="handleExport">导出</el-button>
    </div>

    <el-table
      :data="sortedPackets"
      border
      stripe
      highlight-current-row
      size="small"
      height="100%"
      @row-click="handleRowClick"
      @sort-change="handleSortChange"
      :default-sort="{ prop: 'number', order: 'ascending' }"
    >
      <el-table-column prop="number" label="序号" width="70" sortable fixed />
      <el-table-column prop="time_relative" label="时间" width="120" sortable>
        <template #default="{ row }">{{ formatTime(row.time_relative) }}</template>
      </el-table-column>
      <el-table-column prop="source" label="源地址" min-width="140" show-overflow-tooltip sortable :filter-method="(v: string, r: any) => textFilter(v, r, 'source')" />
      <el-table-column prop="destination" label="目标地址" min-width="140" show-overflow-tooltip sortable :filter-method="(v: string, r: any) => textFilter(v, r, 'destination')" />
      <el-table-column prop="protocol" label="协议" width="100" sortable :filters="protocolFilters" :filter-method="protoFilter">
        <template #default="{ row }">
          <el-tag size="small" :style="{ color: '#fff', backgroundColor: protocolColor(row.protocol), border: 'none' }">
            {{ row.protocol }}
          </el-tag>
        </template>
      </el-table-column>
      <el-table-column prop="length" label="长度" width="70" sortable align="right" />
      <el-table-column prop="info" label="信息" min-width="300" show-overflow-tooltip :filter-method="(v: string, r: any) => textFilter(v, r, 'info')" />
    </el-table>

    <div class="pagination-bar">
      <el-pagination
        v-model:current-page="store.currentPage"
        :page-size="store.pageSize"
        :total="totalRows"
        layout="total, prev, pager, next, jumper"
        background
        @current-change="store.changePage"
      />
    </div>
  </div>
</template>

<style scoped>
.packet-list-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
  background: #fff;
  padding: 4px;
}

.search-bar {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 4px 0 8px 0;
  flex-shrink: 0;
}

.result-count {
  font-size: 13px;
  color: #909399;
}

:deep(.el-table) {
  flex: 1;
  overflow: auto;
}

.pagination-bar {
  display: flex;
  justify-content: center;
  padding: 8px 0 4px 0;
  flex-shrink: 0;
}
</style>
