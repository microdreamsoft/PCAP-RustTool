import { invoke } from "@tauri-apps/api/core";
import { open as openDialog, save as saveDialog } from "@tauri-apps/plugin-dialog";
import type {
  ConfigInfo,
  DecoderInfo,
  FileInfo,
  Flow,
  FlowReassembly,
  HttpExchange,
  PacketDetail,
  PacketFilter,
  PageQuery,
  ProtocolHierarchyNode,
  SearchResult,
  Statistics,
  TsharkInfo,
  ValidationError,
} from "./types";

export async function checkTshark(): Promise<TsharkInfo> {
  return invoke<TsharkInfo>("check_tshark");
}

export async function setTsharkPath(path: string): Promise<TsharkInfo> {
  return invoke<TsharkInfo>("set_tshark_path", { path });
}

export async function openFile(path: string): Promise<FileInfo> {
  return invoke<FileInfo>("open_file", { path });
}

export async function closeFile(): Promise<void> {
  return invoke<void>("close_file");
}

export async function getPacketList(
  query?: PageQuery,
  filter?: PacketFilter,
): Promise<SearchResult> {
  return invoke<SearchResult>("get_packet_list", { query, filter });
}

export async function getPacketDetail(frameNumber: number): Promise<PacketDetail> {
  return invoke<PacketDetail>("get_packet_detail", { frameNumber });
}

export async function getStatistics(): Promise<Statistics> {
  return invoke<Statistics>("get_statistics");
}

export async function getProtocolHierarchy(): Promise<ProtocolHierarchyNode[]> {
  return invoke<ProtocolHierarchyNode[]>("get_protocol_hierarchy");
}

export async function getFlows(): Promise<Flow[]> {
  return invoke<Flow[]>("get_flows");
}

export async function getFlowReassembly(
  streamId: number,
  flowType: string,
): Promise<FlowReassembly> {
  return invoke<FlowReassembly>("get_flow_reassembly", { streamId, flowType });
}

export async function getHttpExchanges(encoding?: string): Promise<HttpExchange[]> {
  return invoke<HttpExchange[]>("get_http_exchanges", { charsetOverride: encoding ?? null });
}

export async function listHttpDecoders(): Promise<DecoderInfo[]> {
  return invoke<DecoderInfo[]>("list_http_decoders");
}

export async function getHttpDecoderScript(filename: string): Promise<string> {
  return invoke<string>("get_http_decoder_script", { filename });
}

export async function searchPackets(query: string, limit?: number): Promise<SearchResult> {
  return invoke<SearchResult>("search_packets", { query, limit });
}

export async function exportData(
  path: string,
  format: string,
  filter?: PacketFilter,
): Promise<number> {
  return invoke<number>("export_data", { path, format, filter });
}

export async function pickPcapFile(): Promise<string | null> {
  const selected = await openDialog({
    multiple: false,
    filters: [
      { name: "PCAP 文件", extensions: ["pcap", "pcapng", "cap"] },
      { name: "所有文件", extensions: ["*"] },
    ],
  });
  return typeof selected === "string" ? selected : null;
}

export async function pickSavePath(format: "csv" | "json"): Promise<string | null> {
  return await saveDialog({
    defaultPath: `export.${format}`,
    filters: [
      { name: format.toUpperCase(), extensions: [format] },
    ],
  });
}

export async function saveTextFile(path: string, content: string): Promise<void> {
  return invoke<void>("save_text_file", { path, content });
}

export async function getConfig(): Promise<ConfigInfo> {
  return invoke<ConfigInfo>("get_config");
}

export async function reloadConfig(): Promise<ConfigInfo> {
  return invoke<ConfigInfo>("reload_config");
}

export async function saveConfig(tsharkPath: string | null, httpDecoders: string | null): Promise<string> {
  return invoke<string>("save_config", { tsharkPath, httpDecoders });
}

export async function validateConfig(tsharkPath: string | null, httpDecoders: string | null): Promise<ValidationError[]> {
  return invoke<ValidationError[]>("validate_config", { tsharkPath, httpDecoders });
}
