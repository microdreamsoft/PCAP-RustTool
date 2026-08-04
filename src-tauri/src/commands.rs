use std::sync::Mutex;

use tauri::State;

use crate::config::{self, AppConfig};
use crate::models::*;
use crate::tshark;

pub struct AppState {
    pub tshark_path: Mutex<Option<String>>,
    pub config: Mutex<AppConfig>,
    pub loaded: Mutex<Option<LoadedFile>>,
}

pub struct LoadedFile {
    pub file_path: String,
    pub packets: Vec<PacketInfo>,
    pub http_exchanges: Option<Vec<HttpExchange>>,
}

impl AppState {
    pub fn new() -> Self {
        let app_config = config::load_config(None);
        let path = app_config.tshark_path.clone().or_else(tshark::find_tshark);
        Self {
            tshark_path: Mutex::new(path),
            config: Mutex::new(app_config),
            loaded: Mutex::new(None),
        }
    }

    fn with_tshark<F, R>(&self, f: F) -> Result<R, String>
    where
        F: FnOnce(&str) -> Result<R, String>,
    {
        let guard = self.tshark_path.lock().map_err(|e| e.to_string())?;
        match guard.as_ref() {
            Some(p) => f(p),
            None => Err("未找到 tshark，请安装 Wireshark 或将 tshark 添加到 PATH".into()),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize, Default)]
pub struct PacketFilter {
    pub protocol: Option<String>,
    pub source: Option<String>,
    pub destination: Option<String>,
    pub port: Option<u16>,
    pub text: Option<String>,
    pub min_length: Option<u32>,
    pub max_length: Option<u32>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct PageQuery {
    pub page: Option<usize>,
    pub page_size: Option<usize>,
}

#[tauri::command]
pub fn check_tshark(state: State<'_, AppState>) -> Result<TsharkInfo, String> {
    let guard = state.tshark_path.lock().map_err(|e| e.to_string())?;
    match guard.as_ref() {
        Some(p) => {
            let version = tshark::tshark_version(p);
            Ok(TsharkInfo {
                path: Some(p.clone()),
                version,
                found: true,
            })
        }
        None => Ok(TsharkInfo {
            path: None,
            version: None,
            found: false,
        }),
    }
}

#[tauri::command]
pub fn set_tshark_path(state: State<'_, AppState>, path: String) -> Result<TsharkInfo, String> {
    if !std::path::Path::new(&path).exists() {
        return Err(format!("路径不存在: {}", path));
    }
    let version = tshark::tshark_version(&path);
    let mut guard = state.tshark_path.lock().map_err(|e| e.to_string())?;
    *guard = Some(path.clone());
    Ok(TsharkInfo {
        path: Some(path),
        version,
        found: true,
    })
}

#[tauri::command]
pub fn open_file(state: State<'_, AppState>, path: String) -> Result<FileInfo, String> {
    let meta = std::fs::metadata(&path).map_err(|e| format!("无法读取文件: {}", e))?;
    let size = meta.len();
    let filename = std::path::Path::new(&path)
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone());

    let packets = state.with_tshark(|tshark| tshark::parse_all_packets(tshark, &path))?;

    let file_info = build_file_info(&path, &filename, size, &packets);

    let mut loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    *loaded = Some(LoadedFile {
        file_path: path,
        packets,
        http_exchanges: None,
    });
    Ok(file_info)
}

fn build_file_info(path: &str, filename: &str, size: u64, packets: &[PacketInfo]) -> FileInfo {
    let total_packets = packets.len() as u32;
    let total_bytes: u64 = packets.iter().map(|p| p.length as u64).sum();
    let min_size = packets.iter().map(|p| p.length).min().unwrap_or(0);
    let max_size = packets.iter().map(|p| p.length).max().unwrap_or(0);
    let avg_size = if packets.is_empty() {
        0.0
    } else {
        total_bytes as f64 / packets.len() as f64
    };
    let duration = packets
        .iter()
        .map(|p| p.time_relative)
        .fold(0.0_f64, f64::max);

    FileInfo {
        path: path.to_string(),
        filename: filename.to_string(),
        size,
        packet_count: total_packets,
        min_size,
        max_size,
        avg_size,
        total_bytes,
        duration,
    }
}

#[tauri::command]
pub fn get_packet_list(
    state: State<'_, AppState>,
    query: Option<PageQuery>,
    filter: Option<PacketFilter>,
) -> Result<SearchResult, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    let filtered: Vec<PacketInfo> = match &filter {
        Some(f) => loaded
            .packets
            .iter()
            .filter(|p| matches_filter(p, f))
            .cloned()
            .collect(),
        None => loaded.packets.clone(),
    };

    let total = filtered.len() as u32;
    let packets = match query {
        Some(q) => {
            let page = q.page.unwrap_or(1).max(1);
            let page_size = q.page_size.unwrap_or(500);
            let start = (page - 1) * page_size;
            if start >= filtered.len() {
                Vec::new()
            } else {
                let end = (start + page_size).min(filtered.len());
                filtered[start..end].to_vec()
            }
        }
        None => {
            // Limit to first 1000 to avoid sending huge payloads at once.
            if filtered.len() > 1000 {
                filtered[..1000].to_vec()
            } else {
                filtered
            }
        }
    };

    Ok(SearchResult { packets, total })
}

#[tauri::command]
pub fn get_packet_detail(
    state: State<'_, AppState>,
    frame_number: u32,
) -> Result<PacketDetail, String> {
    let file_path = {
        let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
        let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;
        loaded.file_path.clone()
    };

    state.with_tshark(|tshark| tshark::parse_packet_detail(tshark, &file_path, frame_number))
}

#[tauri::command]
pub fn get_statistics(state: State<'_, AppState>) -> Result<Statistics, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    let packets = &loaded.packets;
    let total_packets = packets.len() as u32;
    let total_bytes: u64 = packets.iter().map(|p| p.length as u64).sum();
    let min_size = packets.iter().map(|p| p.length).min().unwrap_or(0);
    let max_size = packets.iter().map(|p| p.length).max().unwrap_or(0);
    let avg_size = if packets.is_empty() {
        0.0
    } else {
        total_bytes as f64 / packets.len() as f64
    };
    let duration = packets
        .iter()
        .map(|p| p.time_relative)
        .fold(0.0_f64, f64::max);

    // Protocol breakdown — use the highest-level protocol from the protocols stack.
    let mut proto_counts: std::collections::HashMap<String, (u32, u64)> =
        std::collections::HashMap::new();
    for p in packets {
        let key = top_protocol(&p.protocols);
        let entry = proto_counts.entry(key).or_insert((0, 0));
        entry.0 += 1;
        entry.1 += p.length as u64;
    }
    let mut protocol_stats: Vec<ProtocolStat> = proto_counts
        .into_iter()
        .map(|(proto, (count, bytes))| {
            let percent = if total_packets > 0 {
                count as f64 / total_packets as f64 * 100.0
            } else {
                0.0
            };
            ProtocolStat {
                protocol: proto,
                count,
                bytes,
                percent,
            }
        })
        .collect();
    protocol_stats.sort_by(|a, b| b.count.cmp(&a.count));

    // Size distribution buckets.
    let buckets = [
        (0, 64),
        (64, 128),
        (128, 256),
        (256, 512),
        (512, 1024),
        (1024, 1500),
        (1500, u32::MAX),
    ];
    let size_distribution: Vec<SizeBucket> = buckets
        .iter()
        .map(|(lo, hi)| {
            let label = if *hi == u32::MAX {
                format!(">{}", lo)
            } else {
                format!("{}-{}", lo, hi)
            };
            let count = packets
                .iter()
                .filter(|p| p.length > *lo && p.length <= *hi)
                .count() as u32;
            SizeBucket { label, count }
        })
        .collect();

    Ok(Statistics {
        total_packets,
        total_bytes,
        min_size,
        max_size,
        avg_size,
        duration,
        protocol_stats,
        size_distribution,
    })
}

#[tauri::command]
pub fn get_protocol_hierarchy(
    state: State<'_, AppState>,
) -> Result<Vec<ProtocolHierarchyNode>, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    // Build a protocol hierarchy tree from each packet's protocols stack string
    // (e.g. "eth:ethertype:ip:tcp:http"). A packet is counted at every layer it
    // traverses, so parent counts include their children — mirroring Wireshark's
    // "Protocol Hierarchy" view.
    struct NodeAcc {
        count: u32,
        bytes: u64,
        children: std::collections::HashMap<String, NodeAcc>,
    }

    impl NodeAcc {
        fn new() -> Self {
            NodeAcc {
                count: 0,
                bytes: 0,
                children: std::collections::HashMap::new(),
            }
        }
    }

    let mut root = NodeAcc::new();
    for p in &loaded.packets {
        root.count += 1;
        root.bytes += p.length as u64;
        let mut cur = &mut root;
        for proto in p.protocols.split(':') {
            let proto = proto.trim();
            if proto.is_empty() {
                continue;
            }
            cur = cur
                .children
                .entry(proto.to_string())
                .or_insert_with(NodeAcc::new);
            cur.count += 1;
            cur.bytes += p.length as u64;
        }
    }

    fn build_node(
        parent_path: &str,
        protocol: String,
        acc: NodeAcc,
        parent_count: u32,
    ) -> ProtocolHierarchyNode {
        let id = format!("{}/{}", parent_path, protocol);
        let percent = if parent_count > 0 {
            acc.count as f64 / parent_count as f64 * 100.0
        } else {
            0.0
        };
        let mut children: Vec<ProtocolHierarchyNode> = acc
            .children
            .into_iter()
            .map(|(name, child_acc)| build_node(&id, name, child_acc, acc.count))
            .collect();
        children.sort_by(|a, b| b.count.cmp(&a.count));
        ProtocolHierarchyNode {
            id,
            protocol,
            count: acc.count,
            bytes: acc.bytes,
            percent,
            children,
        }
    }

    let total = root.count;
    Ok(vec![build_node("", "全部数据包".to_string(), root, total)])
}

#[tauri::command]
pub fn get_flows(state: State<'_, AppState>) -> Result<Vec<Flow>, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    // Accumulator holding the in-progress Flow plus a frequency map of the
    // protocols carried by the flow's packets. The protocol with the highest
    // packet count (excluding the bare transport name) is reported as the
    // flow's `protocol`.
    struct FlowAcc {
        flow: Flow,
        proto_freq: std::collections::HashMap<String, u32>,
    }

    let mut flows: std::collections::HashMap<(String, i32), FlowAcc> =
        std::collections::HashMap::new();

    for p in &loaded.packets {
        if let Some(stream) = p.tcp_stream {
            let key = ("tcp".to_string(), stream);
            let acc = flows.entry(key).or_insert_with(|| FlowAcc {
                flow: Flow {
                    stream_id: stream,
                    flow_type: "TCP".to_string(),
                    protocol: String::new(),
                    source: p.source.clone(),
                    src_port: p.src_port.unwrap_or(0),
                    destination: p.destination.clone(),
                    dst_port: p.dst_port.unwrap_or(0),
                    packet_count: 0,
                    byte_count: 0,
                    start_time: p.time_relative,
                    end_time: p.time_relative,
                    first_packet: p.number,
                },
                proto_freq: std::collections::HashMap::new(),
            });
            acc.flow.packet_count += 1;
            acc.flow.byte_count += p.length as u64;
            acc.flow.end_time = acc.flow.end_time.max(p.time_relative);
            acc.flow.start_time = acc.flow.start_time.min(p.time_relative);
            *acc.proto_freq.entry(p.protocol.clone()).or_insert(0) += 1;
        }
        if let Some(stream) = p.udp_stream {
            let key = ("udp".to_string(), stream);
            let acc = flows.entry(key).or_insert_with(|| FlowAcc {
                flow: Flow {
                    stream_id: stream,
                    flow_type: "UDP".to_string(),
                    protocol: String::new(),
                    source: p.source.clone(),
                    src_port: p.src_port.unwrap_or(0),
                    destination: p.destination.clone(),
                    dst_port: p.dst_port.unwrap_or(0),
                    packet_count: 0,
                    byte_count: 0,
                    start_time: p.time_relative,
                    end_time: p.time_relative,
                    first_packet: p.number,
                },
                proto_freq: std::collections::HashMap::new(),
            });
            acc.flow.packet_count += 1;
            acc.flow.byte_count += p.length as u64;
            acc.flow.end_time = acc.flow.end_time.max(p.time_relative);
            acc.flow.start_time = acc.flow.start_time.min(p.time_relative);
            *acc.proto_freq.entry(p.protocol.clone()).or_insert(0) += 1;
        }
    }

    let mut result: Vec<Flow> = flows
        .into_values()
        .map(|mut acc| {
            acc.flow.protocol = pick_flow_protocol(&acc.proto_freq, &acc.flow.flow_type);
            acc.flow
        })
        .collect();
    result.sort_by(|a, b| b.byte_count.cmp(&a.byte_count));
    Ok(result)
}

/// Pick the dominant application protocol for a flow from the frequency map of
/// its packets' `_ws.col.Protocol` values. Bare transport names (TCP/UDP) are
/// skipped in favour of higher-layer protocols; if none is found, the transport
/// name itself is used.
fn pick_flow_protocol(freq: &std::collections::HashMap<String, u32>, flow_type: &str) -> String {
    let ft = flow_type.to_ascii_lowercase();
    freq.iter()
        .filter(|(k, _)| !k.is_empty() && k.to_ascii_lowercase() != ft)
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k.clone())
        .unwrap_or_else(|| flow_type.to_string())
}

#[tauri::command]
pub fn get_flow_reassembly(
    state: State<'_, AppState>,
    stream_id: i32,
    flow_type: String,
) -> Result<FlowReassembly, String> {
    let file_path = {
        let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
        let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;
        loaded.file_path.clone()
    };

    state.with_tshark(|tshark| tshark::follow_stream(tshark, &file_path, stream_id, &flow_type))
}

#[tauri::command]
pub fn get_http_exchanges(
    state: State<'_, AppState>,
    charset_override: Option<String>,
) -> Result<Vec<HttpExchange>, String> {
    // Use cache only when no encoding override is active.
    let override_str = charset_override.as_deref();
    if override_str.is_none() {
        let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
        if let Some(loaded) = loaded.as_ref() {
            if let Some(ref cache) = loaded.http_exchanges {
                return Ok(cache.clone());
            }
        }
    }

    // Cache miss or override active — parse with tshark.
    let file_path = {
        let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
        loaded
            .as_ref()
            .ok_or_else(|| "未打开文件".to_string())?
            .file_path
            .clone()
    };
    let exchanges = state
        .with_tshark(|tshark| tshark::parse_http_exchanges(tshark, &file_path, override_str))?;

    // Only cache when using auto-detect encoding.
    if override_str.is_none() {
        let mut loaded = state.loaded.lock().map_err(|e| e.to_string())?;
        if let Some(loaded) = loaded.as_mut() {
            loaded.http_exchanges = Some(exchanges.clone());
        }
    }
    Ok(exchanges)
}

#[tauri::command]
pub fn search_packets(
    state: State<'_, AppState>,
    query: String,
    limit: Option<usize>,
) -> Result<SearchResult, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    let q = query.to_lowercase();
    let limit = limit.unwrap_or(500);
    let mut packets = Vec::new();
    let mut total = 0u32;

    for p in &loaded.packets {
        if p.source.to_lowercase().contains(&q)
            || p.destination.to_lowercase().contains(&q)
            || p.protocol.to_lowercase().contains(&q)
            || p.info.to_lowercase().contains(&q)
            || p.number.to_string() == query
        {
            total += 1;
            if packets.len() < limit {
                packets.push(p.clone());
            }
        }
    }

    Ok(SearchResult { packets, total })
}

#[tauri::command]
pub fn export_data(
    state: State<'_, AppState>,
    path: String,
    format: String,
    filter: Option<PacketFilter>,
) -> Result<u32, String> {
    let loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    let loaded = loaded.as_ref().ok_or_else(|| "未打开文件".to_string())?;

    let packets: Vec<&PacketInfo> = match &filter {
        Some(f) => loaded
            .packets
            .iter()
            .filter(|p| matches_filter(p, f))
            .collect(),
        None => loaded.packets.iter().collect(),
    };
    let count = packets.len() as u32;

    match format.to_lowercase().as_str() {
        "csv" => {
            let mut wtr = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;
            wtr.write_record([
                "Number",
                "Time",
                "Source",
                "Destination",
                "Protocol",
                "Length",
                "SrcPort",
                "DstPort",
                "Info",
            ])
            .map_err(|e| e.to_string())?;
            for p in &packets {
                wtr.write_record([
                    p.number.to_string(),
                    format_time(p.time_relative),
                    p.source.clone(),
                    p.destination.clone(),
                    p.protocol.clone(),
                    p.length.to_string(),
                    p.src_port.map(|x| x.to_string()).unwrap_or_default(),
                    p.dst_port.map(|x| x.to_string()).unwrap_or_default(),
                    p.info.clone(),
                ])
                .map_err(|e| e.to_string())?;
            }
            wtr.flush().map_err(|e| e.to_string())?;
        }
        "json" => {
            let data: Vec<PacketInfo> = packets.into_iter().cloned().collect();
            let json = serde_json::to_string_pretty(&data).map_err(|e| e.to_string())?;
            std::fs::write(&path, json).map_err(|e| e.to_string())?;
        }
        _ => return Err(format!("不支持的导出格式: {}", format)),
    }

    Ok(count)
}

#[tauri::command]
pub fn close_file(state: State<'_, AppState>) -> Result<(), String> {
    let mut loaded = state.loaded.lock().map_err(|e| e.to_string())?;
    *loaded = None;
    Ok(())
}

fn matches_filter(p: &PacketInfo, f: &PacketFilter) -> bool {
    if let Some(proto) = &f.protocol {
        if !proto.is_empty() && !p.protocol.to_lowercase().contains(&proto.to_lowercase()) {
            return false;
        }
    }
    if let Some(src) = &f.source {
        if !src.is_empty() && !p.source.to_lowercase().contains(&src.to_lowercase()) {
            return false;
        }
    }
    if let Some(dst) = &f.destination {
        if !dst.is_empty() && !p.destination.to_lowercase().contains(&dst.to_lowercase()) {
            return false;
        }
    }
    if let Some(port) = f.port {
        if p.src_port != Some(port) && p.dst_port != Some(port) {
            return false;
        }
    }
    if let Some(text) = &f.text {
        if !text.is_empty() && !p.info.to_lowercase().contains(&text.to_lowercase()) {
            return false;
        }
    }
    if let Some(min) = f.min_length {
        if p.length < min {
            return false;
        }
    }
    if let Some(max) = f.max_length {
        if p.length > max {
            return false;
        }
    }
    true
}

/// Extract the highest-level protocol name from a protocols stack string
/// like "eth:ethertype:ip:tcp:http".
fn top_protocol(protocols: &str) -> String {
    protocols
        .split(':')
        .last()
        .map(|s| s.to_string())
        .unwrap_or_else(|| "other".to_string())
}

fn format_time(seconds: f64) -> String {
    format!("{:.6}", seconds)
}

// ---------------------------------------------------------------------------
// HTTP decoder script support
// ---------------------------------------------------------------------------

/// The directory under the application root where decoder scripts live.
const DECODER_DIR: &str = "http-decoders";

#[tauri::command]
pub fn list_http_decoders(state: State<'_, AppState>) -> Result<Vec<DecoderInfo>, String> {
    let dir = {
        let config = state.config.lock().map_err(|e| e.to_string())?;
        config::resolve_decoder_path(config.http_decoders.as_deref(), DECODER_DIR)
    };

    if !dir.exists() {
        return Ok(Vec::new());
    }

    let mut decoders = Vec::new();
    let entries = std::fs::read_dir(&dir).map_err(|e| format!("读取解码器目录失败: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取文件失败: {}", e))?;
        let path = entry.path();
        if path.extension().map_or(true, |e| e != "js") {
            continue;
        }
        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let name = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| filename.clone());
        let description = std::fs::read_to_string(&path)
            .ok()
            .and_then(|content| parse_decoder_description(&content));
        decoders.push(DecoderInfo {
            name,
            filename,
            description: description.unwrap_or_default(),
        });
    }

    decoders.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(decoders)
}

#[tauri::command]
pub fn get_http_decoder_script(
    state: State<'_, AppState>,
    filename: String,
) -> Result<String, String> {
    let dir = {
        let config = state.config.lock().map_err(|e| e.to_string())?;
        config::resolve_decoder_path(config.http_decoders.as_deref(), DECODER_DIR)
    };
    let path = dir.join(&filename);

    let canonical = path
        .canonicalize()
        .map_err(|e| format!("文件不存在: {}", e))?;

    std::fs::read_to_string(&canonical).map_err(|e| format!("读取脚本失败: {}", e))
}

/// Extract the description from a decoder script's header comment.
/// Looks for `// Description: ...` on the first few lines.
fn parse_decoder_description(content: &str) -> Option<String> {
    for line in content.lines().take(10) {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("// Description:") {
            return Some(rest.trim().to_string());
        }
    }
    None
}

// ---------------------------------------------------------------------------
// Configuration commands
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, serde::Serialize)]
pub struct ConfigInfo {
    pub tshark_path: Option<String>,
    pub http_decoders: Option<String>,
    pub config_path: Option<String>,
    pub validation_errors: Vec<config::ValidationError>,
}

#[tauri::command]
pub fn get_config(state: State<'_, AppState>) -> Result<ConfigInfo, String> {
    let config = state.config.lock().map_err(|e| e.to_string())?;
    let validation_errors = config::validate(&config);
    Ok(ConfigInfo {
        tshark_path: config.tshark_path.clone(),
        http_decoders: config.http_decoders.clone(),
        config_path: config::roaming_config_path().map(|p| p.to_string_lossy().into_owned()),
        validation_errors,
    })
}

#[tauri::command]
pub fn reload_config(state: State<'_, AppState>) -> Result<ConfigInfo, String> {
    let config = config::load_config(None);
    let validation_errors = config::validate(&config);

    {
        let mut guard = state.config.lock().map_err(|e| e.to_string())?;
        *guard = config.clone();
    }

    if let Some(ref path) = config.tshark_path {
        if std::path::Path::new(path).exists() {
            let mut guard = state.tshark_path.lock().map_err(|e| e.to_string())?;
            *guard = Some(path.clone());
        }
    }

    Ok(ConfigInfo {
        tshark_path: config.tshark_path,
        http_decoders: config.http_decoders,
        config_path: config::roaming_config_path().map(|p| p.to_string_lossy().into_owned()),
        validation_errors,
    })
}

#[tauri::command]
pub fn save_config(
    state: State<'_, AppState>,
    tshark_path: Option<String>,
    http_decoders: Option<String>,
) -> Result<String, String> {
    let config = AppConfig {
        tshark_path,
        http_decoders,
    };

    let validation_errors = config::validate(&config);
    if !validation_errors.is_empty() {
        let msg = validation_errors
            .iter()
            .map(|e| format!("{}: {}", e.field, e.message))
            .collect::<Vec<_>>()
            .join("; ");
        return Err(msg);
    }

    let path = config::save_config(&config, None)?;

    {
        let mut guard = state.config.lock().map_err(|e| e.to_string())?;
        *guard = config.clone();
    }

    if let Some(ref tp) = config.tshark_path {
        let mut guard = state.tshark_path.lock().map_err(|e| e.to_string())?;
        *guard = Some(tp.clone());
    }

    Ok(path.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn validate_config(
    tshark_path: Option<String>,
    http_decoders: Option<String>,
) -> Result<Vec<config::ValidationError>, String> {
    let config = AppConfig {
        tshark_path,
        http_decoders,
    };
    Ok(config::validate(&config))
}

#[tauri::command]
pub fn save_text_file(path: String, content: String) -> Result<(), String> {
    std::fs::write(&path, content).map_err(|e| e.to_string())
}
