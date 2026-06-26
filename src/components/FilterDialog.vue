<script setup lang="ts">
import { ref, watch } from "vue";
import type { PacketFilter } from "../types";

const props = defineProps<{
  visible: boolean;
  currentFilter: PacketFilter | null;
}>();

const emit = defineEmits<{
  "update:visible": [val: boolean];
  apply: [filter: PacketFilter | null];
}>();

const form = ref<PacketFilter>({
  protocol: "",
  source: "",
  destination: "",
  port: undefined,
  text: "",
  min_length: undefined,
  max_length: undefined,
});

watch(
  () => props.visible,
  (val) => {
    if (val) {
      form.value = {
        protocol: props.currentFilter?.protocol || "",
        source: props.currentFilter?.source || "",
        destination: props.currentFilter?.destination || "",
        port: props.currentFilter?.port,
        text: props.currentFilter?.text || "",
        min_length: props.currentFilter?.min_length,
        max_length: props.currentFilter?.max_length,
      };
    }
  },
);

function handleApply() {
  const f: PacketFilter = {};
  if (form.value.protocol) f.protocol = form.value.protocol;
  if (form.value.source) f.source = form.value.source;
  if (form.value.destination) f.destination = form.value.destination;
  if (form.value.port) f.port = form.value.port;
  if (form.value.text) f.text = form.value.text;
  if (form.value.min_length != null) f.min_length = form.value.min_length;
  if (form.value.max_length != null) f.max_length = form.value.max_length;
  const hasValue = Object.keys(f).length > 0;
  emit("apply", hasValue ? f : null);
}

function handleReset() {
  form.value = {
    protocol: "",
    source: "",
    destination: "",
    port: undefined,
    text: "",
    min_length: undefined,
    max_length: undefined,
  };
}

function handleClose() {
  emit("update:visible", false);
}
</script>

<template>
  <el-dialog
    :model-value="visible"
    @update:model-value="handleClose"
    title="数据包筛选"
    width="480px"
  >
    <el-form :model="form" label-width="90px" size="default">
      <el-form-item label="协议">
        <el-input v-model="form.protocol" placeholder="如 TCP, HTTP, DNS" clearable />
      </el-form-item>
      <el-form-item label="源地址">
        <el-input v-model="form.source" placeholder="IP 地址" clearable />
      </el-form-item>
      <el-form-item label="目标地址">
        <el-input v-model="form.destination" placeholder="IP 地址" clearable />
      </el-form-item>
      <el-form-item label="端口">
        <el-input-number v-model="form.port" :min="1" :max="65535" controls-position="right" placeholder="端口号" />
      </el-form-item>
      <el-form-item label="信息搜索">
        <el-input v-model="form.text" placeholder="Info 字段文本" clearable />
      </el-form-item>
      <el-form-item label="最小长度">
        <el-input-number v-model="form.min_length" :min="0" controls-position="right" />
        <span style="margin: 0 8px">~</span>
        <el-input-number v-model="form.max_length" :min="0" controls-position="right" />
        <span style="margin-left: 4px">字节</span>
      </el-form-item>
    </el-form>
    <template #footer>
      <el-button @click="handleReset">重置</el-button>
      <el-button @click="handleClose">取消</el-button>
      <el-button type="primary" @click="handleApply">应用筛选</el-button>
    </template>
  </el-dialog>
</template>
