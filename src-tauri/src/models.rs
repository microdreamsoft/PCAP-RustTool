use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketInfo {
    pub number: u32,
    pub time_relative: f64,
    pub time_epoch: f64,
    pub protocol: String,
    pub source: String,
    pub destination: String,
    pub info: String,
    pub length: u32,
    pub protocols: String,
    pub src_port: Option<u16>,
    pub dst_port: Option<u16>,
    pub tcp_stream: Option<i32>,
    pub udp_stream: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailLayer {
    pub name: String,
    pub fields: Vec<DetailField>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailField {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HexLine {
    pub offset: String,
    pub hex: String,
    pub ascii: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketDetail {
    pub layers: Vec<DetailLayer>,
    pub hex_lines: Vec<HexLine>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolStat {
    pub protocol: String,
    pub count: u32,
    pub bytes: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Statistics {
    pub total_packets: u32,
    pub total_bytes: u64,
    pub min_size: u32,
    pub max_size: u32,
    pub avg_size: f64,
    pub duration: f64,
    pub protocol_stats: Vec<ProtocolStat>,
    pub size_distribution: Vec<SizeBucket>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SizeBucket {
    pub label: String,
    pub count: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolHierarchyNode {
    pub id: String,
    pub protocol: String,
    pub count: u32,
    pub bytes: u64,
    pub percent: f64,
    pub children: Vec<ProtocolHierarchyNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Flow {
    pub stream_id: i32,
    pub flow_type: String,
    pub protocol: String,
    pub source: String,
    pub src_port: u16,
    pub destination: String,
    pub dst_port: u16,
    pub packet_count: u32,
    pub byte_count: u64,
    pub start_time: f64,
    pub end_time: f64,
    pub first_packet: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FlowReassembly {
    pub stream_id: i32,
    pub flow_type: String,
    pub client_data: String,
    pub server_data: String,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HttpExchange {
    pub stream_id: i32,
    pub request_time: String,
    pub source: String,
    pub url: String,
    pub destination: String,
    pub response_code: Option<u32>,
    pub request_content: String,
    pub response_content: String,
    pub request_frame: u32,
    pub response_frame: Option<u32>,
    pub request_method: String,
    pub request_host: String,
    pub response_phrase: String,
    pub request_body: String,
    pub response_body: String,
    pub request_content_type: String,
    pub response_content_type: String,
    pub request_content_length: Option<u64>,
    pub response_content_length: Option<u64>,
    pub request_content_encoding: String,
    pub response_content_encoding: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecoderInfo {
    pub name: String,
    pub filename: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: String,
    pub filename: String,
    pub size: u64,
    pub packet_count: u32,
    pub min_size: u32,
    pub max_size: u32,
    pub avg_size: f64,
    pub total_bytes: u64,
    pub duration: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub packets: Vec<PacketInfo>,
    pub total: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TsharkInfo {
    pub path: Option<String>,
    pub version: Option<String>,
    pub found: bool,
}
