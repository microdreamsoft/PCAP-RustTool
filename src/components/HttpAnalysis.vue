<script setup lang="ts">
import { ref, computed, onMounted, watch } from "vue";
import { ElMessage } from "element-plus";
import * as api from "../api";
import type { HttpExchange, DecoderInfo } from "../types";
import { fetch } from '@tauri-apps/plugin-http';
import { exportCsv, exportJson } from "../export";

const exchanges = ref<HttpExchange[]>([]);
const loading = ref(false);
const searchMode = ref<"simple" | "regex">("simple");
const searchQuery = ref("");
const searchError = ref("");
const selectedResponseCode = ref("");
const selectedEncoding = ref("");
const detailVisible = ref(false);
const selectedExchange = ref<HttpExchange | null>(null);

const decoderScripts = ref<DecoderInfo[]>([]);
const selectedDecoder = ref("");
const decryptResult = ref("");
const decryptLoading = ref(false);
const decryptError = ref("");
const decryptAuto = ref(true);
const activeBodyTab = ref("raw");
const activeReqTab = ref("reqTab");

const encodingOptions = [
  { label: "自动检测", value: "" },
  { label: "UTF-8", value: "utf-8" },
  { label: "GBK / GB2312", value: "gbk" },
  { label: "GB18030", value: "gb18030" },
  { label: "Big5", value: "big5" },
  { label: "Shift_JIS", value: "shift_jis" },
  { label: "EUC-KR", value: "euc-kr" },
  { label: "ISO-8859-1 (Latin-1)", value: "iso-8859-1" },
  { label: "Windows-1252", value: "windows-1252" },
];

const responseCodeOptions = computed(() => {
  const codes = new Set<string>();
  exchanges.value.forEach((e) => {
    if (e.response_code != null) codes.add(String(e.response_code));
  });
  return Array.from(codes).sort((a, b) => Number(a) - Number(b));
});

const methodFilters = computed(() => {
  const set = new Set(exchanges.value.map((e) => e.request_method));
  return Array.from(set).sort().filter(Boolean).map((m) => ({ text: m, value: m }));
});

function textFilter(value: string, row: any, field: string): boolean {
  if (!value) return true;
  return String(row[field] ?? "").toLowerCase().includes(value.toLowerCase());
}

const filteredExchanges = computed(() => {
  let list = exchanges.value;

  // Apply response-code dropdown filter
  if (selectedResponseCode.value) {
    const code = selectedResponseCode.value;
    list = list.filter((e) => String(e.response_code) === code);
  }

  // Apply text search
  const q = searchQuery.value.trim();
  if (!q) {
    searchError.value = "";
    return list;
  }

  if (searchMode.value === "regex") {
    try {
      const regex = new RegExp(q, "i");
      searchError.value = "";
      return list.filter((e) => matchRegex(e, regex));
    } catch (e: any) {
      searchError.value = `正则表达式错误: ${e.message}`;
      return list;
    }
  }

  const ql = q.toLowerCase();
  return list.filter((e) => matchSimple(e, ql));
});

function matchSimple(e: HttpExchange, ql: string): boolean {
  return (
    String(e.stream_id).toLowerCase().includes(ql) ||
    String(e.request_time).toLowerCase().includes(ql) ||
    e.source.toLowerCase().includes(ql) ||
    e.url.toLowerCase().includes(ql) ||
    e.destination.toLowerCase().includes(ql) ||
    (e.response_code != null ? String(e.response_code).includes(ql) : false) ||
    e.request_content.toLowerCase().includes(ql) ||
    e.response_content.toLowerCase().includes(ql) ||
    e.request_method.toLowerCase().includes(ql) ||
    e.request_host.toLowerCase().includes(ql) ||
    e.response_phrase.toLowerCase().includes(ql)
  );
}

function matchRegex(e: HttpExchange, regex: RegExp): boolean {
  return (
    regex.test(String(e.stream_id)) ||
    regex.test(String(e.request_time)) ||
    regex.test(e.source) ||
    regex.test(e.url) ||
    regex.test(e.destination) ||
    regex.test(e.response_code != null ? String(e.response_code) : "") ||
    regex.test(e.request_content) ||
    regex.test(e.response_content) ||
    regex.test(e.request_method) ||
    regex.test(e.request_host) ||
    regex.test(e.response_phrase)
  );
}

function handleRowDblclick(row: HttpExchange) {
  selectedExchange.value = row;
  detailVisible.value = true;
}

const currentIndex = computed(() => {
  if (!selectedExchange.value) return -1;
  return filteredExchanges.value.indexOf(selectedExchange.value);
});

async function copyToClipboard(text: string) {
  try {
    await navigator.clipboard.writeText(text);
    ElMessage.success("已复制到剪贴板");
  } catch {
    ElMessage.error("复制失败");
  }
}

function goPrev() {
  const i = currentIndex.value;
  if (i > 0) selectedExchange.value = filteredExchanges.value[i - 1];
}

function goNext() {
  const i = currentIndex.value;
  if (i < filteredExchanges.value.length - 1) selectedExchange.value = filteredExchanges.value[i + 1];
}

function handleExport() {
  const headers = ["流ID", "请求时间", "源地址", "目标地址", "URL", "请求方法", "响应代码", "请求内容", "响应内容"];
  const rows = filteredExchanges.value.map((e) => [
    e.stream_id,
    e.request_time,
    e.source,
    e.destination,
    e.url,
    e.request_method,
    e.response_code ?? "",
    e.request_content,
    e.response_content,
  ]);
  exportCsv(headers, rows);
}

function handleFullExport() {
  const data = filteredExchanges.value.map((e) => ({
    stream_id: e.stream_id,
    request_time: e.request_time,
    source: e.source,
    destination: e.destination,
    url: e.url,
    request_method: e.request_method,
    request_host: e.request_host,
    response_code: e.response_code,
    response_phrase: e.response_phrase,
    request_content_type: e.request_content_type,
    response_content_type: e.response_content_type,
    request_content_length: e.request_content_length,
    response_content_length: e.response_content_length,
    request_content_encoding: e.request_content_encoding,
    response_content_encoding: e.response_content_encoding,
    request_body: e.request_body,
    response_body: e.response_body,
  }));
  exportJson(data);
}

function buildDecoderInput(): { request: any; response: any } {
  const ex = selectedExchange.value;
  if (!ex) return { request: {}, response: {} };
  return {
    request: {
      method: ex.request_method,
      url: ex.url,
      host: ex.request_host,
      headers: {
        Host: ex.request_host || "",
        ...(ex.request_content_type ? { "Content-Type": ex.request_content_type } : {}),
        ...(ex.request_content_encoding ? { "Content-Encoding": ex.request_content_encoding } : {}),
        ...(ex.request_content_length != null ? { "Content-Length": String(ex.request_content_length) } : {}),
      },
      body: ex.request_body,
    },
    response: {
      code: ex.response_code,
      phrase: ex.response_phrase,
      headers: {
        ...(ex.response_content_type ? { "Content-Type": ex.response_content_type } : {}),
        ...(ex.response_content_encoding ? { "Content-Encoding": ex.response_content_encoding } : {}),
        ...(ex.response_content_length != null ? { "Content-Length": String(ex.response_content_length) } : {}),
      },
      body: ex.response_body,
    },
  };
}

async function runDecoder() {
  if (!selectedDecoder.value) return;
  decryptLoading.value = true;
  decryptError.value = "";
  decryptResult.value = "";
  try {
    const script = await api.getHttpDecoderScript(selectedDecoder.value);
    const input = buildDecoderInput();
    const fn = new Function(`${script}; return decode;`);
    const decodeFn = fn();
    if(activeReqTab.value === "reqTab") {
      decryptResult.value = await decodeFn(input.request, input.response, 0);
    } else {
      decryptResult.value = await decodeFn(input.request, input.response, 1);
    }
  } catch (e: any) {
    decryptError.value = e?.message || String(e);
    decryptResult.value = "";
  } finally {
    decryptLoading.value = false;
  }
}

watch(selectedDecoder, () => {
  if (decryptAuto.value) runDecoder();
});

watch(selectedExchange, () => {
  if (decryptAuto.value) runDecoder();
});

function responseCodeType(code: number | null): string {
  if (code == null) return "info";
  if (code < 200) return "info";
  if (code < 300) return "success";
  if (code < 400) return "warning";
  return "danger";
}

async function fetchExchanges() {
  loading.value = true;
  try {
    const enc = selectedEncoding.value || undefined;
    exchanges.value = await api.getHttpExchanges(enc);
  } catch (e: any) {
    ElMessage.error(`获取HTTP信息失败: ${e}`);
  } finally {
    loading.value = false;
  }
}

watch(selectedEncoding, () => {
  fetchExchanges();
});

onMounted(() => {
  fetchExchanges();
  api.listHttpDecoders().then((list) => {
    decoderScripts.value = list;
  }).catch(() => {});
});
</script>

<template>
  <div class="http-container" v-loading="loading">
    <!-- 搜索过滤区 -->
    <div class="search-section">
      <el-radio-group v-model="searchMode" size="small">
        <el-radio-button label="simple">简单搜索</el-radio-button>
        <el-radio-button label="regex">正则搜索</el-radio-button>
      </el-radio-group>
      <el-input
        v-model="searchQuery"
        :placeholder="searchMode === 'regex' ? '输入正则表达式，如 ^GET|200$' : '模糊搜索各列内容...'"
        clearable
        class="search-input"
      />
      <el-select
        v-model="selectedResponseCode"
        placeholder="响应码"
        clearable
        size="small"
        class="code-filter"
      >
        <el-option
          v-for="code in responseCodeOptions"
          :key="code"
          :label="code"
          :value="code"
        />
      </el-select>
      <el-select
        v-model="selectedEncoding"
        placeholder="编码"
        size="small"
        class="encoding-filter"
      >
        <el-option
          v-for="opt in encodingOptions"
          :key="opt.value"
          :label="opt.label"
          :value="opt.value"
        />
      </el-select>
      <span class="result-count">共 {{ filteredExchanges.length }}/{{ exchanges.length }} 条</span>
      <span v-if="searchError" class="search-error">{{ searchError }}</span>
      <el-button size="small" @click="handleExport">导出</el-button>
      <el-button size="small" @click="handleFullExport">数据导出</el-button>
    </div>

    <!-- 主体表格 -->
    <el-table
      :data="filteredExchanges"
      border
      stripe
      size="small"
      height="100%"
      @row-dblclick="handleRowDblclick"
      :default-sort="{ prop: 'request_time', order: 'ascending' }"
    >
      <el-table-column prop="stream_id" label="流ID" width="80" sortable align="right" />
      <el-table-column prop="request_time" label="请求时间" width="180" sortable />
      <el-table-column prop="source" label="源地址" min-width="140" show-overflow-tooltip sortable :filter-method="(v: string, r: any) => textFilter(v, r, 'source')" />
      <el-table-column prop="destination" label="目标地址" min-width="140" show-overflow-tooltip sortable :filter-method="(v: string, r: any) => textFilter(v, r, 'destination')" />
      <el-table-column prop="url" label="URL" min-width="300" show-overflow-tooltip sortable :filter-method="(v: string, r: any) => textFilter(v, r, 'url')" />
      <el-table-column prop="request_method" label="请求方法" width="80" sortable align="center" :filters="methodFilters" :filter-method="(v: string, r: any) => r.request_method === v">
        <template #default="{ row }">
          <el-tag size="small" :type="row.request_method === 'GET' ? 'success' : row.request_method === 'POST' ? 'warning' : ''">{{ row.request_method }}</el-tag>
        </template>
      </el-table-column>
      <el-table-column prop="response_code" label="响应代码" width="100" sortable align="center">
        <template #default="{ row }">
          <el-tag v-if="row.response_code != null" size="small" :type="responseCodeType(row.response_code)">
            {{ row.response_code }}
          </el-tag>
          <span v-else class="no-data">-</span>
        </template>
      </el-table-column>
      <el-table-column prop="request_content" label="请求内容" min-width="180" show-overflow-tooltip :filter-method="(v: string, r: any) => textFilter(v, r, 'request_content')" />
      <el-table-column prop="response_content" label="响应内容" min-width="200" show-overflow-tooltip :filter-method="(v: string, r: any) => textFilter(v, r, 'response_content')" />
    </el-table>

    <!-- HTTP交互详情对话框 -->
    <el-dialog v-model="detailVisible" title="HTTP 交互详情" width="820px" top="5vh">
      <template v-if="selectedExchange">
        <el-tabs v-model="activeReqTab">
          <el-tab-pane label="请求" name="reqTab">
            <el-descriptions :column="2" border size="small" style="margin-bottom: 12px">
              <el-descriptions-item label="方法">{{ selectedExchange.request_method || "-" }}</el-descriptions-item>
              <el-descriptions-item label="流ID">{{ selectedExchange.stream_id }}</el-descriptions-item>
              <el-descriptions-item label="URL" :span="2">{{ selectedExchange.url || "-" }}</el-descriptions-item>
              <el-descriptions-item label="Host">{{ selectedExchange.request_host || "-" }}</el-descriptions-item>
              <el-descriptions-item label="源地址">{{ selectedExchange.source || "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Type">{{ selectedExchange.request_content_type || "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Length">{{ selectedExchange.request_content_length ?? "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Encoding">{{ selectedExchange.request_content_encoding || "-" }}</el-descriptions-item>
              <el-descriptions-item label="帧号">{{ selectedExchange.request_frame }}</el-descriptions-item>
              <el-descriptions-item label="时间">{{ selectedExchange.request_time || "-" }}</el-descriptions-item>
            </el-descriptions>
            <el-tabs type="card" class="body-sub-tabs" v-model="activeBodyTab">
              <el-tab-pane label="原始" name="raw">
                <div v-if="selectedExchange.request_body" class="body-section">
                  <div class="body-label-row">
                    <span class="body-label">请求体:</span>
                    <el-button size="small" text @click="copyToClipboard(selectedExchange.request_body)">复制</el-button>
                  </div>
                  <pre class="body-text">{{ selectedExchange.request_body }}</pre>
                </div>
                <el-empty v-else description="无请求体" :image-size="60" />
              </el-tab-pane>
              <el-tab-pane label="解密" name="decrypt">
                <div class="decrypt-toolbar">
                  <el-select v-model="selectedDecoder" placeholder="选择解密脚本" clearable size="small" class="decoder-select">
                    <el-option v-for="d in decoderScripts" :key="d.filename" :label="d.name" :value="d.filename">
                      <span>{{ d.name }}</span>
                      <span v-if="d.description" style="color:#909399;font-size:12px;margin-left:8px">{{ d.description }}</span>
                    </el-option>
                  </el-select>
                  <el-button size="small" @click="runDecoder" :disabled="!selectedDecoder" :loading="decryptLoading">刷新</el-button>
                </div>
                <div v-if="decryptLoading" class="decrypt-status"><el-icon class="is-loading"><i class="el-icon-loading" /></el-icon> 正在解码...</div>
                <div v-else-if="decryptError" class="decrypt-error">错误: {{ decryptError }}</div>
                <pre v-else-if="decryptResult" class="body-text">{{ decryptResult }}</pre>
                <el-empty v-else description="请选择解密脚本" :image-size="60" />
              </el-tab-pane>
            </el-tabs>
          </el-tab-pane>
          <el-tab-pane label="响应" name="respTab">
            <el-descriptions :column="2" border size="small" style="margin-bottom: 12px">
              <el-descriptions-item label="状态码">
                <el-tag v-if="selectedExchange.response_code != null" size="small" :type="responseCodeType(selectedExchange.response_code)">
                  {{ selectedExchange.response_code }} {{ selectedExchange.response_phrase }}
                </el-tag>
                <span v-else>无响应</span>
              </el-descriptions-item>
              <el-descriptions-item label="响应帧号">{{ selectedExchange.response_frame ?? "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Type">{{ selectedExchange.response_content_type || "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Length">{{ selectedExchange.response_content_length ?? "-" }}</el-descriptions-item>
              <el-descriptions-item label="Content-Encoding">{{ selectedExchange.response_content_encoding || "-" }}</el-descriptions-item>
              <el-descriptions-item label="目标地址" :span="2">{{ selectedExchange.destination || "-" }}</el-descriptions-item>
            </el-descriptions>
            <el-tabs type="card" class="body-sub-tabs" v-model="activeBodyTab">
              <el-tab-pane label="原始" name="raw">
                <div v-if="selectedExchange.response_body" class="body-section">
                  <div class="body-label-row">
                    <span class="body-label">响应体:</span>
                    <el-button size="small" text @click="copyToClipboard(selectedExchange.response_body)">复制</el-button>
                  </div>
                  <pre class="body-text">{{ selectedExchange.response_body }}</pre>
                </div>
                <el-empty v-else description="无响应体" :image-size="60" />
              </el-tab-pane>
              <el-tab-pane label="解密" name="decrypt">
                <div class="decrypt-toolbar">
                  <el-select v-model="selectedDecoder" placeholder="选择解密脚本" clearable size="small" class="decoder-select">
                    <el-option v-for="d in decoderScripts" :key="d.filename" :label="d.name" :value="d.filename">
                      <span>{{ d.name }}</span>
                      <span v-if="d.description" style="color:#909399;font-size:12px;margin-left:8px">{{ d.description }}</span>
                    </el-option>
                  </el-select>
                  <el-button size="small" @click="runDecoder" :disabled="!selectedDecoder" :loading="decryptLoading">刷新</el-button>
                </div>
                <div v-if="decryptLoading" class="decrypt-status"><el-icon class="is-loading"><i class="el-icon-loading" /></el-icon> 正在解码...</div>
                <div v-else-if="decryptError" class="decrypt-error">错误: {{ decryptError }}</div>
                <pre v-else-if="decryptResult" class="body-text">{{ decryptResult }}</pre>
                <el-empty v-else description="请选择解密脚本" :image-size="60" />
              </el-tab-pane>
            </el-tabs>
          </el-tab-pane>
        </el-tabs>
      </template>
      <template #footer>
        <div class="dialog-footer">
          <span class="nav-info">{{ currentIndex + 1 }} / {{ filteredExchanges.length }}</span>
          <div class="nav-buttons">
            <el-button :disabled="currentIndex <= 0" @click="goPrev">上一条</el-button>
            <el-button :disabled="currentIndex >= filteredExchanges.length - 1" @click="goNext">下一条</el-button>
          </div>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<style scoped>
.http-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  overflow: hidden;
  background: #fff;
  padding: 4px;
}

.search-section {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 4px 0 8px 0;
  flex-shrink: 0;
  flex-wrap: wrap;
}

.search-input {
  width: 420px;
}

.code-filter {
  width: 120px;
}

.encoding-filter {
  width: 160px;
}

.result-count {
  font-size: 13px;
  color: #909399;
}

.search-error {
  font-size: 12px;
  color: #f56c6c;
}

.no-data {
  color: #c0c4cc;
}

:deep(.el-table) {
  flex: 1;
  overflow: auto;
}

.body-section {
  margin-top: 4px;
}

.body-label-row {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 4px;
}

.body-label {
  font-size: 13px;
  color: #606266;
}

.body-text {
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

.dialog-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
}

.nav-info {
  font-size: 13px;
  color: #909399;
}

.nav-buttons {
  display: flex;
  gap: 8px;
}

.body-sub-tabs {
  margin-top: 8px;
}

.decrypt-toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 8px;
}

.decoder-select {
  width: 300px;
}

.decrypt-status {
  font-size: 13px;
  color: #909399;
  padding: 20px 0;
  text-align: center;
}

.decrypt-error {
  font-size: 13px;
  color: #f56c6c;
  padding: 10px;
  background: #fef0f0;
  border-radius: 4px;
  margin-bottom: 8px;
}
</style>
