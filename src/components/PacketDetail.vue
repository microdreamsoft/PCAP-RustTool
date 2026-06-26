<script setup lang="ts">
import { ref, watch } from "vue";
import { ElMessage } from "element-plus";
import * as api from "../api";
import type { PacketInfo, PacketDetail } from "../types";

const props = defineProps<{ packet: PacketInfo }>();

const detail = ref<PacketDetail | null>(null);
const loading = ref(false);
const activeLayer = ref("0");

watch(
  () => props.packet.number,
  async (frameNumber) => {
    if (!frameNumber) return;
    loading.value = true;
    detail.value = null;
    try {
      detail.value = await api.getPacketDetail(frameNumber);
      activeLayer.value = "0";
    } catch (e: any) {
      ElMessage.error(`获取详情失败: ${e}`);
    } finally {
      loading.value = false;
    }
  },
  { immediate: true },
);
</script>

<template>
  <div class="detail-container" v-loading="loading">
    <div class="packet-summary">
      <el-descriptions :column="4" border size="small">
        <el-descriptions-item label="序号">{{ packet.number }}</el-descriptions-item>
        <el-descriptions-item label="时间">{{ packet.time_relative.toFixed(6) }} s</el-descriptions-item>
        <el-descriptions-item label="协议">{{ packet.protocol }}</el-descriptions-item>
        <el-descriptions-item label="长度">{{ packet.length }} B</el-descriptions-item>
        <el-descriptions-item label="源地址">{{ packet.source }}{{ packet.src_port ? ':' + packet.src_port : '' }}</el-descriptions-item>
        <el-descriptions-item label="目标地址">{{ packet.destination }}{{ packet.dst_port ? ':' + packet.dst_port : '' }}</el-descriptions-item>
        <el-descriptions-item label="协议栈" :span="2">{{ packet.protocols }}</el-descriptions-item>
      </el-descriptions>
    </div>

    <div class="detail-body" v-if="detail">
      <!-- 报头详情树 -->
      <div class="layers-section">
        <h4>报头信息</h4>
        <el-collapse v-model="activeLayer">
          <el-collapse-item
            v-for="(layer, idx) in detail.layers"
            :key="idx"
            :name="String(idx)"
            :title="layer.name"
          >
            <table class="field-table">
              <tbody>
                <tr v-for="(field, fi) in layer.fields" :key="fi">
                  <td class="field-key">{{ field.key }}</td>
                  <td class="field-value">{{ field.value }}</td>
                </tr>
              </tbody>
            </table>
          </el-collapse-item>
        </el-collapse>
      </div>

      <!-- Hex Dump -->
      <div class="hex-section" v-if="detail.hex_lines.length > 0">
        <h4>Payload (十六进制)</h4>
        <div class="hex-dump">
          <div v-for="(line, idx) in detail.hex_lines" :key="idx" class="hex-line">
            <span class="hex-offset">{{ line.offset }}</span>
            <span class="hex-bytes">{{ line.hex }}</span>
            <span class="hex-ascii">{{ line.ascii }}</span>
          </div>
        </div>
      </div>
    </div>

    <el-empty v-else-if="!loading" description="无详情数据" />
  </div>
</template>

<style scoped>
.detail-container {
  height: 100%;
  overflow: auto;
  background: #fff;
  padding: 8px;
}

.packet-summary {
  margin-bottom: 12px;
}

.detail-body {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

h4 {
  margin: 0 0 8px 0;
  color: #303133;
  font-size: 14px;
}

.field-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 12px;
}

.field-key {
  padding: 2px 8px;
  width: 40%;
  color: #606266;
  border-bottom: 1px solid #f0f0f0;
  vertical-align: top;
}

.field-value {
  padding: 2px 8px;
  color: #303133;
  border-bottom: 1px solid #f0f0f0;
  word-break: break-all;
  font-family: "Consolas", "Courier New", monospace;
}

.hex-dump {
  background: #1e1e1e;
  color: #d4d4d4;
  padding: 8px;
  border-radius: 4px;
  font-family: "Consolas", "Courier New", monospace;
  font-size: 12px;
  max-height: 300px;
  overflow: auto;
}

.hex-line {
  display: flex;
  gap: 16px;
  white-space: pre;
  line-height: 1.6;
}

.hex-offset {
  color: #858585;
}

.hex-bytes {
  color: #4ec9b0;
}

.hex-ascii {
  color: #ce9178;
}
</style>
