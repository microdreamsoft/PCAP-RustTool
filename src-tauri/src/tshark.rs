use std::process::Command;

use crate::models::*;

/// Default field list extracted for each packet in the master parse.
const LIST_FIELDS: &[&str] = &[
    "frame.number",
    "frame.time_relative",
    "frame.time_epoch",
    "_ws.col.Protocol",
    "_ws.col.Source",
    "_ws.col.Destination",
    "_ws.col.Info",
    "frame.len",
    "frame.protocols",
    "tcp.srcport",
    "tcp.dstport",
    "tcp.stream",
    "udp.srcport",
    "udp.dstport",
    "udp.stream",
];

/// Search common install locations and PATH for the tshark executable.
pub fn find_tshark() -> Option<String> {
    let candidates: &[&str] = &[
        r"C:\Program Files\Wireshark\tshark.exe",
        r"C:\Program Files (x86)\Wireshark\tshark.exe",
        "/usr/bin/tshark",
        "/usr/local/bin/tshark",
        "/opt/homebrew/bin/tshark",
    ];
    for c in candidates {
        if std::path::Path::new(c).exists() {
            return Some(c.to_string());
        }
    }
    which::which("tshark")
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
}

/// Get tshark version string.
pub fn tshark_version(path: &str) -> Option<String> {
    let output = Command::new(path).arg("--version").output().ok()?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.lines().next().map(|s| s.to_string())
}

/// Run tshark with the given arguments and return stdout as a string.
fn run_tshark(tshark_path: &str, file_path: &str, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(tshark_path);
    cmd.arg("-r").arg(file_path);
    cmd.args(args);
    let output = cmd
        .output()
        .map_err(|e| format!("执行 tshark 失败: {}", e))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("tshark 返回错误: {}", stderr.trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Parse the full packet list from a pcap file in a single tshark pass.
pub fn parse_all_packets(tshark_path: &str, file_path: &str) -> Result<Vec<PacketInfo>, String> {
    let mut args: Vec<String> = vec![
        "-T".into(),
        "fields".into(),
        "-E".into(),
        "header=y".into(),
        "-E".into(),
        "separator=|".into(),
        "-E".into(),
        "occurrence=f".into(),
        "-E".into(),
        "quote=d".into(),
    ];
    for f in LIST_FIELDS {
        args.push("-e".into());
        args.push((*f).into());
    }
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    let output = run_tshark(tshark_path, file_path, &arg_refs)?;

    let mut packets = Vec::new();
    let mut lines = output.lines();
    // First line is the header; skip it.
    let _header = lines.next();

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        if cols.len() < LIST_FIELDS.len() {
            continue;
        }
        let get = |i: usize| -> String {
            cols.get(i)
                .map(|s| s.trim_matches('"').to_string())
                .unwrap_or_default()
        };
        let parse_u32 = |s: &str| -> u32 { s.parse().unwrap_or(0) };
        let parse_opt_u16 = |s: &str| -> Option<u16> {
            if s.is_empty() {
                None
            } else {
                s.parse().ok()
            }
        };
        let parse_opt_i32 = |s: &str| -> Option<i32> {
            if s.is_empty() {
                None
            } else {
                s.parse().ok()
            }
        };

        packets.push(PacketInfo {
            number: parse_u32(&get(0)),
            time_relative: get(1).parse().unwrap_or(0.0),
            time_epoch: get(2).parse().unwrap_or(0.0),
            protocol: get(3),
            source: get(4),
            destination: get(5),
            info: get(6),
            length: parse_u32(&get(7)),
            protocols: get(8),
            src_port: parse_opt_u16(&get(9)),
            dst_port: parse_opt_u16(&get(10)),
            tcp_stream: parse_opt_i32(&get(11)),
            udp_stream: parse_opt_i32(&get(14)),
        });
    }
    Ok(packets)
}

/// Get detailed (verbose) text and hex dump for a single frame.
pub fn parse_packet_detail(
    tshark_path: &str,
    file_path: &str,
    frame_number: u32,
) -> Result<PacketDetail, String> {
    let display_filter = format!("frame.number=={}", frame_number);
    let output = run_tshark(tshark_path, file_path, &["-Y", &display_filter, "-V", "-x"])?;

    let mut layers: Vec<DetailLayer> = Vec::new();
    let mut hex_lines: Vec<HexLine> = Vec::new();
    let mut current_layer: Option<DetailLayer> = None;
    let mut in_hex = false;

    for raw_line in output.lines() {
        let line = raw_line;

        // Detect the hex dump section: lines starting with a hex offset.
        if !in_hex && is_hex_line(line) {
            in_hex = true;
            if let Some(l) = current_layer.take() {
                layers.push(l);
            }
        }

        if in_hex {
            if let Some(hl) = parse_hex_line(line) {
                hex_lines.push(hl);
            }
            continue;
        }

        // Verbose text: a line with no leading whitespace starts a new layer.
        if !line.is_empty() && !line.starts_with(' ') && !line.starts_with('\t') {
            if let Some(l) = current_layer.take() {
                layers.push(l);
            }
            current_layer = Some(DetailLayer {
                name: line.trim().to_string(),
                fields: Vec::new(),
            });
        } else if let Some(layer) = current_layer.as_mut() {
            let trimmed = line.trim();
            if !trimmed.is_empty() {
                // Split field into key/value on the first ': '.
                if let Some(idx) = trimmed.find(": ") {
                    layer.fields.push(DetailField {
                        key: trimmed[..idx].trim().to_string(),
                        value: trimmed[idx + 2..].trim().to_string(),
                    });
                } else if let Some(idx) = trimmed.find(':') {
                    layer.fields.push(DetailField {
                        key: trimmed[..idx].trim().to_string(),
                        value: trimmed[idx + 1..].trim().to_string(),
                    });
                } else {
                    // Continuation of the previous field.
                    if let Some(last) = layer.fields.last_mut() {
                        if !last.value.is_empty() {
                            last.value.push(' ');
                        }
                        last.value.push_str(trimmed);
                    } else {
                        layer.fields.push(DetailField {
                            key: trimmed.to_string(),
                            value: String::new(),
                        });
                    }
                }
            }
        }
    }
    if let Some(l) = current_layer.take() {
        layers.push(l);
    }

    Ok(PacketDetail { layers, hex_lines })
}

fn is_hex_line(line: &str) -> bool {
    // Hex dump lines look like: 0000  xx xx xx ...   ascii...
    let trimmed = line.trim();
    if trimmed.len() < 6 {
        return false;
    }
    let offset = &trimmed[..4];
    offset.chars().all(|c| c.is_ascii_hexdigit()) && trimmed[4..5].trim_start().is_empty()
}

fn parse_hex_line(line: &str) -> Option<HexLine> {
    let trimmed = line.trim();
    if trimmed.is_empty() || !is_hex_line(trimmed) {
        return None;
    }
    let offset = trimmed[..4].to_string();
    let rest = trimmed[4..].trim_start();
    // The hex bytes and ascii are separated by 2+ spaces.
    // Split on the gap between hex and ascii.
    let parts: Vec<&str> = rest.splitn(2, "  ").collect();
    if parts.len() == 2 {
        Some(HexLine {
            offset,
            hex: parts[0].trim().to_string(),
            ascii: parts[1].trim().to_string(),
        })
    } else {
        Some(HexLine {
            offset,
            hex: parts[0].trim().to_string(),
            ascii: String::new(),
        })
    }
}

/// Reassemble a TCP or UDP stream using tshark follow.
///
/// Uses `hex` display mode because every data line is unambiguously marked
/// with its direction (a leading tab on Node 1 / server lines) and the byte
/// values are explicit, so binary payloads survive round-trip.
pub fn follow_stream(
    tshark_path: &str,
    file_path: &str,
    stream_id: i32,
    flow_type: &str,
) -> Result<FlowReassembly, String> {
    // tshark >= 3.x requires a display mode token: follow,<proto>,<mode>,<filter>.
    // Older `follow,<proto>,<stream>` (no mode) fails with "Invalid display mode."
    let follow_arg = format!(
        "follow,{},{},{}",
        flow_type.to_lowercase(),
        "hex",
        stream_id
    );
    let output = run_tshark(tshark_path, file_path, &["-q", "-z", &follow_arg])?;

    let mut client_bytes: Vec<u8> = Vec::new();
    let mut server_bytes: Vec<u8> = Vec::new();

    for raw in output.lines() {
        // tshark emits CRLF on Windows; drop a trailing CR.
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.is_empty() {
            continue;
        }
        // Direction marker: Node 1 (server) lines are tab-indented.
        let (is_server, body) = match line.strip_prefix('\t') {
            Some(rest) => (true, rest),
            None => (false, line),
        };
        if !is_follow_data_line(body) {
            continue;
        }
        let bytes = parse_follow_hex_line(body);
        if is_server {
            server_bytes.extend_from_slice(&bytes);
        } else {
            client_bytes.extend_from_slice(&bytes);
        }
    }

    let total_bytes = (client_bytes.len() + server_bytes.len()) as u64;
    Ok(FlowReassembly {
        stream_id,
        flow_type: flow_type.to_string(),
        client_data: bytes_to_display(&client_bytes),
        server_data: bytes_to_display(&server_bytes),
        total_bytes,
    })
}

/// A follow hex-mode data line starts with an 8-hex-digit offset and two spaces.
fn is_follow_data_line(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() >= 10 && b[..8].iter().all(|c| c.is_ascii_hexdigit()) && b[8] == b' ' && b[9] == b' '
}

/// Extract raw bytes from a single follow hex-mode data line.
///
/// Line layout: `OFFSET  HH HH HH ...  ASCII`. We scan whitespace-separated
/// tokens after the offset and take any 2-char hex pair, stopping at the
/// first non-hex token (which begins the ASCII column).
fn parse_follow_hex_line(s: &str) -> Vec<u8> {
    let rest = s.get(10..).unwrap_or("");
    let mut bytes = Vec::new();
    for token in rest.split_whitespace() {
        if token.len() == 2 && token.bytes().all(|c| c.is_ascii_hexdigit()) {
            if let Ok(b) = u8::from_str_radix(token, 16) {
                bytes.push(b);
            }
        } else {
            break;
        }
    }
    bytes
}

/// Convert raw bytes to a display string, replacing non-printable bytes with '.'.
fn bytes_to_display(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| {
            if (32..=126).contains(&b) || b == b'\n' || b == b'\r' || b == b'\t' {
                b as char
            } else {
                '.'
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// HTTP exchange parsing
// ---------------------------------------------------------------------------

/// Fields extracted for each HTTP packet in the HTTP exchange parse.
const HTTP_FIELDS: &[&str] = &[
    "frame.number",
    "frame.time_relative",
    "frame.time_epoch",
    "_ws.col.Source",
    "_ws.col.Destination",
    "tcp.stream",
    "tcp.srcport",
    "tcp.dstport",
    "http.request.method",
    "http.host",
    "http.request.full_uri",
    "http.request.uri",
    "http.response.code",
    "http.response.phrase",
    "http.content_type",
    "http.content_encoding",
    "http.content_length",
    "http.file_data",
];

/// Maximum body size (in chars) retained for the detail view.
const BODY_LIMIT: usize = 65_536;
/// Number of chars kept for the response-content preview column.
const PREVIEW_LIMIT: usize = 100;

/// A single raw HTTP packet as dissected by tshark.
struct HttpPacket {
    frame_number: u32,
    time_epoch: f64,
    source: String,
    destination: String,
    stream_id: i32,
    src_port: Option<u16>,
    dst_port: Option<u16>,
    method: String,
    host: String,
    full_uri: String,
    uri: String,
    response_code: Option<u32>,
    response_phrase: String,
    content_type: String,
    content_encoding: String,
    content_length: Option<u64>,
    file_data: Vec<u8>,
}

/// Parse all HTTP request/response exchanges from a pcap file in a single
/// tshark pass, then match requests to responses per TCP stream (FIFO order,
/// mirroring HTTP/1.1 semantics).
pub fn parse_http_exchanges(
    tshark_path: &str,
    file_path: &str,
    charset_override: Option<&str>,
) -> Result<Vec<HttpExchange>, String> {
    let mut args: Vec<String> = vec![
        "-Y".into(),
        "http".into(),
        "-T".into(),
        "fields".into(),
        "-E".into(),
        "header=y".into(),
        "-E".into(),
        "separator=|".into(),
        "-E".into(),
        "occurrence=f".into(),
        "-E".into(),
        "quote=d".into(),
    ];
    for f in HTTP_FIELDS {
        args.push("-e".into());
        args.push((*f).into());
    }
    let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();

    let output = run_tshark(tshark_path, file_path, &arg_refs)?;

    let mut packets: Vec<HttpPacket> = Vec::new();
    let mut lines = output.lines();
    let _header = lines.next(); // skip header line

    for line in lines {
        if line.trim().is_empty() {
            continue;
        }
        let fields = parse_tshark_line(line);
        if fields.len() < HTTP_FIELDS.len() {
            continue;
        }
        let get_str =
            |i: usize| -> String { String::from_utf8_lossy(fields.get(i).unwrap()).into_owned() };

        packets.push(HttpPacket {
            frame_number: get_str(0).parse().unwrap_or(0),
            time_epoch: get_str(2).parse().unwrap_or(0.0),
            source: get_str(3),
            destination: get_str(4),
            stream_id: get_str(5).parse::<i32>().ok().unwrap_or(-1),
            src_port: get_str(6).parse().ok(),
            dst_port: get_str(7).parse().ok(),
            method: get_str(8),
            host: get_str(9),
            full_uri: get_str(10),
            uri: get_str(11),
            response_code: get_str(12).parse().ok(),
            response_phrase: get_str(13),
            content_type: get_str(14),
            content_encoding: get_str(15),
            content_length: get_str(16).parse().ok(),
            file_data: fields.get(17).cloned().unwrap_or_default(),
        });
    }

    // Match requests and responses per stream (FIFO).
    use std::collections::{HashMap, VecDeque};
    let mut pending: HashMap<i32, VecDeque<&HttpPacket>> = HashMap::new();
    let mut exchanges: Vec<HttpExchange> = Vec::new();

    for pkt in &packets {
        if !pkt.method.is_empty() {
            // HTTP request
            pending.entry(pkt.stream_id).or_default().push_back(pkt);
        } else if pkt.response_code.is_some() {
            // HTTP response — match to oldest pending request on same stream
            let matched = pending.get_mut(&pkt.stream_id).and_then(|q| q.pop_front());
            match matched {
                Some(req) => exchanges.push(build_exchange(req, pkt, charset_override)),
                None => exchanges.push(build_orphan_response(pkt, charset_override)),
            }
        }
    }

    // Remaining pending requests (no response captured)
    let mut remaining: Vec<&HttpPacket> = pending.values().flatten().copied().collect();
    remaining.sort_by_key(|p| p.frame_number);
    for req in remaining {
        exchanges.push(build_orphan_request(req, charset_override));
    }

    // Sort by request time for stable display (string sort on YYYY-MM-DD HH:MM:SS works correctly)
    exchanges.sort_by(|a, b| a.request_time.cmp(&b.request_time));

    Ok(exchanges)
}

/// Build a matched request/response exchange.
fn build_exchange(
    req: &HttpPacket,
    resp: &HttpPacket,
    charset_override: Option<&str>,
) -> HttpExchange {
    let url = build_url(req);
    let resp_body = decode_body(
        &resp.file_data,
        &resp.content_encoding,
        &resp.content_type,
        charset_override,
    );
    let req_body = decode_body(
        &req.file_data,
        &req.content_encoding,
        &req.content_type,
        charset_override,
    );
    HttpExchange {
        stream_id: req.stream_id,
        request_time: format_epoch_time(req.time_epoch),
        source: format_addr(&req.source, req.src_port),
        url,
        destination: format_addr(&req.destination, req.dst_port),
        response_code: resp.response_code,
        request_content: preview_to_display(&req_body, PREVIEW_LIMIT),
        response_content: preview_to_display(&resp_body, PREVIEW_LIMIT),
        request_frame: req.frame_number,
        response_frame: Some(resp.frame_number),
        request_method: req.method.clone(),
        request_host: req.host.clone(),
        response_phrase: resp.response_phrase.clone(),
        request_body: body_to_display(&req_body, BODY_LIMIT),
        response_body: body_to_display(&resp_body, BODY_LIMIT),
        request_content_type: req.content_type.clone(),
        response_content_type: resp.content_type.clone(),
        request_content_length: req.content_length,
        response_content_length: resp.content_length,
        request_content_encoding: req.content_encoding.clone(),
        response_content_encoding: resp.content_encoding.clone(),
    }
}

/// Build an exchange for a request with no matching response.
fn build_orphan_request(req: &HttpPacket, charset_override: Option<&str>) -> HttpExchange {
    let url = build_url(req);
    let req_body = decode_body(
        &req.file_data,
        &req.content_encoding,
        &req.content_type,
        charset_override,
    );
    HttpExchange {
        stream_id: req.stream_id,
        request_time: format_epoch_time(req.time_epoch),
        source: format_addr(&req.source, req.src_port),
        url,
        destination: format_addr(&req.destination, req.dst_port),
        response_code: None,
        request_content: preview_to_display(&req_body, PREVIEW_LIMIT),
        response_content: String::new(),
        request_frame: req.frame_number,
        response_frame: None,
        request_method: req.method.clone(),
        request_host: req.host.clone(),
        response_phrase: String::new(),
        request_body: body_to_display(&req_body, BODY_LIMIT),
        response_body: String::new(),
        request_content_type: req.content_type.clone(),
        response_content_type: String::new(),
        request_content_length: req.content_length,
        response_content_length: None,
        request_content_encoding: req.content_encoding.clone(),
        response_content_encoding: String::new(),
    }
}

/// Build an exchange for a response with no matching request.
fn build_orphan_response(resp: &HttpPacket, charset_override: Option<&str>) -> HttpExchange {
    let resp_body = decode_body(
        &resp.file_data,
        &resp.content_encoding,
        &resp.content_type,
        charset_override,
    );
    HttpExchange {
        stream_id: resp.stream_id,
        request_time: format_epoch_time(resp.time_epoch),
        source: String::new(),
        url: String::new(),
        destination: String::new(),
        response_code: resp.response_code,
        request_content: String::new(),
        response_content: preview_to_display(&resp_body, PREVIEW_LIMIT),
        request_frame: 0,
        response_frame: Some(resp.frame_number),
        request_method: String::new(),
        request_host: String::new(),
        response_phrase: resp.response_phrase.clone(),
        request_body: String::new(),
        response_body: body_to_display(&resp_body, BODY_LIMIT),
        request_content_type: String::new(),
        response_content_type: resp.content_type.clone(),
        request_content_length: None,
        response_content_length: resp.content_length,
        request_content_encoding: String::new(),
        response_content_encoding: resp.content_encoding.clone(),
    }
}

/// Construct the request URL from available fields, keeping only the path
/// (scheme + host + port are stripped).
fn build_url(req: &HttpPacket) -> String {
    let full = if !req.full_uri.is_empty() {
        req.full_uri.clone()
    } else if !req.host.is_empty() {
        format!("http://{}{}", req.host, req.uri)
    } else {
        req.uri.clone()
    };
    // Strip scheme://host:port, keep only path+query+fragment.
    if let Some(pos) = full.find("://") {
        let after_scheme = &full[pos + 3..]; // skip "://"
        if let Some(slash) = after_scheme.find('/') {
            after_scheme[slash..].to_string()
        } else {
            "/".to_string()
        }
    } else {
        full // relative path, keep as-is
    }
}

/// Format an address with optional port: `192.168.1.1:8080` or just `192.168.1.1`.
fn format_addr(ip: &str, port: Option<u16>) -> String {
    match port {
        Some(p) => format!("{}:{}", ip, p),
        None => ip.to_string(),
    }
}

/// Convert a Unix epoch timestamp (f64 seconds) to `YYYY-MM-DD HH:MM:SS.mmm`.
fn format_epoch_time(epoch: f64) -> String {
    let secs = epoch as i64;
    let nanos = ((epoch - secs as f64) * 1_000_000_000.0) as u32;
    chrono::DateTime::from_timestamp(secs, nanos)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S.%3f").to_string())
        .unwrap_or_default()
}

// ---------------------------------------------------------------------------
// Body decoding pipeline: raw bytes → decompress → charset decode → display
// ---------------------------------------------------------------------------

fn url_decode(input: &str) -> String {
    let bytes: Vec<u8> = input.bytes().collect();
    let mut result = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(hi), Some(lo)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                result.push((hi << 4) | lo);
                i += 3;
                continue;
            }
        } else if bytes[i] == b'+' {
            result.push(b' ');
            i += 1;
            continue;
        }
        result.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&result).into_owned()
}

/// Full decode pipeline: hex-decode → decompress → charset decode.
/// `charset_override` takes precedence over the charset in Content-Type.
fn decode_body(
    raw: &[u8],
    content_encoding: &str,
    content_type: &str,
    charset_override: Option<&str>,
) -> String {
    let bytes = try_hex_decode(raw).unwrap_or_else(|| raw.to_vec());
    let decompressed = decompress_body(&bytes, content_encoding);
    let auto_charset = extract_charset(content_type);
    let charset = charset_override.or_else(|| auto_charset.as_deref());
    let decoded = decode_charset(&decompressed, charset);

    if content_type.contains("urlencoded") || content_type.contains("x-www-form-urlencoded") {
        return url_decode(&decoded);
    }
    decoded
}

/// Try to interpret the raw bytes as an ASCII hex string and decode them.
/// e.g. `b"48656c6c6f"` → `b"Hello"`. Returns `None` if the data is not
/// pure hex (or has odd length < 4), leaving it for normal processing.
fn try_hex_decode(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() < 4 || raw.len() % 2 != 0 {
        return None;
    }
    if !raw.iter().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = Vec::with_capacity(raw.len() / 2);
    for chunk in raw.chunks(2) {
        let byte = u8::from_str_radix(std::str::from_utf8(chunk).ok()?, 16).ok()?;
        out.push(byte);
    }
    Some(out)
}

/// Decompress the body based on the Content-Encoding header value.
/// If tshark already decompressed the body (http.file_data is plain text),
/// the decompression will simply fail and the original bytes are returned.
fn decompress_body(raw: &[u8], content_encoding: &str) -> Vec<u8> {
    let encoding = content_encoding.to_lowercase();
    if encoding.contains("gzip") {
        if let Some(decoded) = try_gzip(raw) {
            return decoded;
        }
    }
    if encoding.contains("deflate") {
        if let Some(decoded) = try_zlib(raw) {
            return decoded;
        }
        // Some servers send raw deflate (no zlib header) under "deflate".
        if let Some(decoded) = try_deflate(raw) {
            return decoded;
        }
    }
    raw.to_vec()
}

/// Extract the charset from a Content-Type value like
/// `text/html; charset=utf-8` or `application/json; charset="gbk"`.
fn extract_charset(content_type: &str) -> Option<String> {
    let ct = content_type.to_lowercase();
    for part in ct.split(';') {
        let part = part.trim();
        if let Some(charset) = part.strip_prefix("charset=") {
            return Some(charset.trim_matches('"').trim_matches('\'').to_string());
        }
    }
    None
}

/// Decode bytes to a String using the given charset label.
/// Falls back to lossy UTF-8 when the charset is unknown or absent.
fn decode_charset(bytes: &[u8], charset: Option<&str>) -> String {
    match charset.and_then(|cs| encoding_rs::Encoding::for_label(cs.as_bytes())) {
        Some(enc) => {
            let (cow, _, _) = enc.decode(bytes);
            cow.into_owned()
        }
        None => String::from_utf8_lossy(bytes).into_owned(),
    }
}

fn try_gzip(raw: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut decoder = flate2::read::GzDecoder::new(raw);
    let mut decoded = Vec::new();
    decoder.read_to_end(&mut decoded).ok()?;
    Some(decoded)
}

fn try_zlib(raw: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut decoder = flate2::read::ZlibDecoder::new(raw);
    let mut decoded = Vec::new();
    decoder.read_to_end(&mut decoded).ok()?;
    Some(decoded)
}

fn try_deflate(raw: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut decoder = flate2::read::DeflateDecoder::new(raw);
    let mut decoded = Vec::new();
    decoder.read_to_end(&mut decoded).ok()?;
    Some(decoded)
}

/// Clean a decoded string for the detail-view body: keep newlines/tabs/CR,
/// replace other control chars with '.', truncate to `limit` chars.
fn body_to_display(text: &str, limit: usize) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if c.is_control() && c != '\n' && c != '\r' && c != '\t' {
                '.'
            } else {
                c
            }
        })
        .collect();
    truncate_chars(&cleaned, limit)
}

/// Clean a decoded string for the table-cell preview: replace ALL control
/// chars (including newlines) with '.', truncate to `limit` chars.
fn preview_to_display(text: &str, limit: usize) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() { '.' } else { c })
        .collect();
    truncate_chars(&cleaned, limit)
}

fn truncate_chars(s: &str, limit: usize) -> String {
    if s.chars().count() <= limit {
        s.to_string()
    } else {
        s.chars().take(limit).collect()
    }
}

/// Parse a single tshark fields-mode line into raw byte vectors,
/// respecting double-quote quoting so that `|` inside quoted fields
/// (e.g. in HTTP body data) does not break splitting. Escape sequences
/// (`\"`, `\\`, `\n`, `\t`, `\r`, `\xNN`) are expanded to raw bytes.
fn parse_tshark_line(line: &str) -> Vec<Vec<u8>> {
    let mut fields = Vec::new();
    let mut current: Vec<u8> = Vec::new();
    let mut in_quotes = false;
    let bytes = line.as_bytes();
    let mut i = 0;

    while i < bytes.len() {
        let b = bytes[i];
        if in_quotes {
            if b == b'\\' && i + 1 < bytes.len() {
                match bytes[i + 1] {
                    b'"' => {
                        current.push(b'"');
                        i += 2;
                    }
                    b'\\' => {
                        current.push(b'\\');
                        i += 2;
                    }
                    b'n' => {
                        current.push(b'\n');
                        i += 2;
                    }
                    b't' => {
                        current.push(b'\t');
                        i += 2;
                    }
                    b'r' => {
                        current.push(b'\r');
                        i += 2;
                    }
                    b'x' if i + 3 < bytes.len() => {
                        if let (Some(h), Some(l)) = (hex_val(bytes[i + 2]), hex_val(bytes[i + 3])) {
                            current.push(h * 16 + l);
                            i += 4;
                        } else {
                            current.push(b);
                            i += 1;
                        }
                    }
                    _ => {
                        current.push(b);
                        i += 1;
                    }
                }
            } else if b == b'"' {
                in_quotes = false;
                i += 1;
            } else {
                current.push(b);
                i += 1;
            }
        } else if b == b'"' {
            in_quotes = true;
            i += 1;
        } else if b == b'|' {
            fields.push(std::mem::take(&mut current));
            i += 1;
        } else {
            current.push(b);
            i += 1;
        }
    }
    fields.push(current);
    fields
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}
