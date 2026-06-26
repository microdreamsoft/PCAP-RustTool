<script setup lang="ts">
defineProps<{
  hasFile: boolean;
  hasFilter: boolean;
}>();

const emit = defineEmits<{
  open: [];
  filter: [];
  clearFilter: [];
  exportCsv: [];
  exportJson: [];
}>();
</script>

<template>
  <div class="toolbar">
    <el-button-group>
      <el-button type="primary" :icon="undefined" @click="emit('open')">
        打开文件
      </el-button>
    </el-button-group>

    <el-divider direction="vertical" />

    <el-button-group>
      <el-button :icon="undefined" :disabled="!hasFile" @click="emit('filter')">
        筛选
      </el-button>
      <el-button :icon="undefined" :disabled="!hasFilter" @click="emit('clearFilter')">
        清除筛选
      </el-button>
    </el-button-group>

    <el-divider direction="vertical" />

    <el-button-group>
      <el-button :icon="undefined" :disabled="!hasFile" @click="emit('exportCsv')">
        导出 CSV
      </el-button>
      <el-button :icon="undefined" :disabled="!hasFile" @click="emit('exportJson')">
        导出 JSON
      </el-button>
    </el-button-group>

    <el-tag v-if="hasFilter" type="warning" effect="plain" style="margin-left: 12px">
      筛选中
    </el-tag>
  </div>
</template>

<style scoped>
.toolbar {
  display: flex;
  align-items: center;
  gap: 4px;
  padding: 8px 12px;
  background: #fff;
  border-bottom: 1px solid #e4e7ed;
  flex-shrink: 0;
}
</style>
