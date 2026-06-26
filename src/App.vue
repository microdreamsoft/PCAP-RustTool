<script setup lang="ts">
import { onMounted, ref, computed } from "vue";
import { ElMessage } from "element-plus";
import { useStore } from "./store";
import * as api from "./api";
import type { PacketFilter } from "./types";
import AppToolbar from "./components/AppToolbar.vue";
import StatusBar from "./components/StatusBar.vue";
import PacketList from "./components/PacketList.vue";
import PacketDetail from "./components/PacketDetail.vue";
import StatisticsView from "./components/StatisticsView.vue";
import ProtocolHierarchy from "./components/ProtocolHierarchy.vue";
import FlowAnalysis from "./components/FlowAnalysis.vue";
import HttpAnalysis from "./components/HttpAnalysis.vue";
import FilterDialog from "./components/FilterDialog.vue";

const store = useStore();
const activeTab = ref("list");
const filterDialogVisible = ref(false);
const tsharkDialogVisible = ref(false);
const tsharkPathInput = ref("");

const hasFile = computed(() => store.fileInfo !== null);

onMounted(async () => {
  await store.initTshark();
  if (!store.tsharkInfo?.found) {
    tsharkDialogVisible.value = true;
  }
});

async function handleOpen() {
  const path = await api.pickPcapFile();
  if (path) {
    await store.openPcap(path);
    activeTab.value = "list";
  }
}

function handleFilter() {
  filterDialogVisible.value = true;
}

async function handleApplyFilter(filter: PacketFilter | null) {
  await store.applyFilter(filter);
  filterDialogVisible.value = false;
}

function handleClearFilter() {
  store.applyFilter(null);
}

async function handleExport(format: "csv" | "json") {
  if (!store.fileInfo) return;
  const path = await api.pickSavePath(format);
  if (!path) return;
  try {
    const count = await api.exportData(path, format, store.currentFilter || undefined);
    ElMessage.success(`已导出 ${count} 条数据到 ${path}`);
  } catch (e: any) {
    ElMessage.error(`导出失败: ${e}`);
  }
}

async function handleSetTshark() {
  try {
    const info = await api.setTsharkPath(tsharkPathInput.value);
    store.tsharkInfo = info;
    if (info.found) {
      tsharkDialogVisible.value = false;
      ElMessage.success(`tshark 已设置: ${info.version}`);
    }
  } catch (e: any) {
    ElMessage.error(`设置失败: ${e}`);
  }
}
</script>

<template>
  <el-config-provider>
    <div class="app-container">
      <!-- 顶部工具栏 -->
      <AppToolbar
        :has-file="hasFile"
        :has-filter="!!store.currentFilter"
        @open="handleOpen"
        @filter="handleFilter"
        @clear-filter="handleClearFilter"
        @export-csv="handleExport('csv')"
        @export-json="handleExport('json')"
      />

      <!-- 中部 Tab 区域 -->
      <div class="tab-container">
        <el-tabs v-model="activeTab" class="main-tabs">
          <el-tab-pane label="包列表" name="list">
            <PacketList v-if="hasFile" />
            <el-empty v-else description="请打开 pcap/pcapng 文件" />
          </el-tab-pane>
          <el-tab-pane label="包详情" name="detail" :disabled="!store.selectedPacket">
            <PacketDetail v-if="store.selectedPacket" :packet="store.selectedPacket" />
          </el-tab-pane>
          <el-tab-pane label="统计信息" name="stats" :disabled="!hasFile">
            <StatisticsView v-if="hasFile && activeTab === 'stats'" />
          </el-tab-pane>
          <el-tab-pane label="协议层次" name="hierarchy" :disabled="!hasFile">
            <ProtocolHierarchy v-if="hasFile && activeTab === 'hierarchy'" />
          </el-tab-pane>
          <el-tab-pane label="流分析" name="flows" :disabled="!hasFile">
            <FlowAnalysis v-if="hasFile && activeTab === 'flows'" />
          </el-tab-pane>
          <el-tab-pane label="HTTP" name="http" :disabled="!hasFile">
            <HttpAnalysis v-if="hasFile && activeTab === 'http'" />
          </el-tab-pane>
        </el-tabs>
      </div>

      <!-- 底部状态栏 -->
      <StatusBar :file-info="store.fileInfo" :tshark-info="store.tsharkInfo" :loading="store.loading" />

      <!-- 筛选对话框 -->
      <FilterDialog
        v-model:visible="filterDialogVisible"
        :current-filter="store.currentFilter"
        @apply="handleApplyFilter"
      />

      <!-- tshark 路径设置对话框 -->
      <el-dialog v-model="tsharkDialogVisible" title="设置 tshark 路径" width="520px" :close-on-click-modal="false" :show-close="false">
        <el-alert type="warning" :closable="false" show-icon style="margin-bottom: 16px">
          未检测到 tshark。请输入 tshark.exe 的完整路径（通常位于 Wireshark 安装目录下）。
        </el-alert>
        <el-input v-model="tsharkPathInput" placeholder="例如: C:\Program Files\Wireshark\tshark.exe">
          <template #append>
            <el-button @click="tsharkPathInput = 'C:\\Program Files\\Wireshark\\tshark.exe'">默认</el-button>
          </template>
        </el-input>
        <template #footer>
          <el-button type="primary" @click="handleSetTshark">确定</el-button>
        </template>
      </el-dialog>
    </div>
  </el-config-provider>
</template>

<style>
* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

html,
body,
#app {
  height: 100%;
  width: 100%;
  overflow: hidden;
}

.app-container {
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  background: #f5f7fa;
}

.tab-container {
  flex: 1;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  padding: 0 8px;
}

.main-tabs {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.main-tabs > .el-tabs__content {
  flex: 1;
  overflow: hidden;
}

.main-tabs .el-tab-pane {
  height: 100%;
  overflow: hidden;
}
</style>
