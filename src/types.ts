export interface PacketInfo {
  number: number;
  time_relative: number;
  time_epoch: number;
  protocol: string;
  source: string;
  destination: string;
  info: string;
  length: number;
  protocols: string;
  src_port: number | null;
  dst_port: number | null;
  tcp_stream: number | null;
  udp_stream: number | null;
}

export interface DetailLayer {
  name: string;
  fields: DetailField[];
}

export interface DetailField {
  key: string;
  value: string;
}

export interface HexLine {
  offset: string;
  hex: string;
  ascii: string;
}

export interface PacketDetail {
  layers: DetailLayer[];
  hex_lines: HexLine[];
}

export interface ProtocolStat {
  protocol: string;
  count: number;
  bytes: number;
  percent: number;
}

export interface SizeBucket {
  label: string;
  count: number;
}

export interface ProtocolHierarchyNode {
  id: string;
  protocol: string;
  count: number;
  bytes: number;
  percent: number;
  children: ProtocolHierarchyNode[];
}

export interface Statistics {
  total_packets: number;
  total_bytes: number;
  min_size: number;
  max_size: number;
  avg_size: number;
  duration: number;
  protocol_stats: ProtocolStat[];
  size_distribution: SizeBucket[];
}

export interface Flow {
  stream_id: number;
  flow_type: string;
  protocol: string;
  source: string;
  src_port: number;
  destination: string;
  dst_port: number;
  packet_count: number;
  byte_count: number;
  start_time: number;
  end_time: number;
  first_packet: number;
}

export interface FlowReassembly {
  stream_id: number;
  flow_type: string;
  client_data: string;
  server_data: string;
  total_bytes: number;
}

export interface HttpExchange {
  stream_id: number;
  request_time: string;
  source: string;
  url: string;
  destination: string;
  response_code: number | null;
  request_content: string;
  response_content: string;
  request_frame: number;
  response_frame: number | null;
  request_method: string;
  request_host: string;
  response_phrase: string;
  request_body: string;
  response_body: string;
  request_content_type: string;
  response_content_type: string;
  request_content_length: number | null;
  response_content_length: number | null;
  request_content_encoding: string;
  response_content_encoding: string;
}

export interface DecoderInfo {
  name: string;
  filename: string;
  description: string;
}

export interface FileInfo {
  path: string;
  filename: string;
  size: number;
  packet_count: number;
  min_size: number;
  max_size: number;
  avg_size: number;
  total_bytes: number;
  duration: number;
}

export interface SearchResult {
  packets: PacketInfo[];
  total: number;
}

export interface TsharkInfo {
  path: string | null;
  version: string | null;
  found: boolean;
}

export interface PacketFilter {
  protocol?: string;
  source?: string;
  destination?: string;
  port?: number;
  text?: string;
  min_length?: number;
  max_length?: number;
}

export interface PageQuery {
  page?: number;
  page_size?: number;
}

export interface ValidationError {
  field: string;
  message: string;
}

export interface ConfigInfo {
  tshark_path: string | null;
  http_decoders: string | null;
  config_path: string | null;
  validation_errors: ValidationError[];
}
