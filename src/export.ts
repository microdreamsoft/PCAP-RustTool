import { ElMessage } from "element-plus";
import * as api from "./api";

function csvEscape(value: unknown): string {
  const s = value == null ? "" : String(value);
  if (s.includes(",") || s.includes('"') || s.includes("\n") || s.includes("\r")) {
    return `"${s.replace(/"/g, '""')}"`;
  }
  return s;
}

export function toCsv(headers: string[], rows: unknown[][]): string {
  const bom = "\uFEFF";
  const lines = [headers.map(csvEscape).join(",")];
  for (const row of rows) {
    lines.push(row.map(csvEscape).join(","));
  }
  return bom + lines.join("\n");
}

export async function exportCsv(headers: string[], rows: unknown[][]): Promise<void> {
  const path = await api.pickSavePath("csv");
  if (!path) return;

  try {
    await api.saveTextFile(path, toCsv(headers, rows));
    ElMessage.success(`已导出 ${rows.length} 条记录`);
  } catch (e: any) {
    ElMessage.error(`导出失败: ${e}`);
  }
}

export async function exportJson(data: unknown, defaultName?: string): Promise<void> {
  const path = await api.pickSavePath("json");
  if (!path) return;

  try {
    await api.saveTextFile(path, JSON.stringify(data, null, 2));
    ElMessage.success("导出完成");
  } catch (e: any) {
    ElMessage.error(`导出失败: ${e}`);
  }
}
