# PCAP Analyzer

A desktop network traffic analysis tool built with **Tauri v2 + Vue 3 + Rust**, powered by **TShark** for deep packet inspection.

> Analyze `.pcap` / `.pcapng` files with a modern GUI, rich statistics, and flow-level insights.

## Features

- **File Support** — Open and parse `.pcap` and `.pcapng` files
- **Packet List** — Tabular view with timestamp, source/destination, protocol, length, and info columns; sort and filter by any field
- **Packet Detail** — Drill into any packet: protocol layer tree with all fields, plus hex dump with ASCII representation
- **Statistics** — Charts and metrics for packet count, total/avg/min/max bytes, duration, protocol distribution, and size distribution (Powered by ECharts)
- **Protocol Hierarchy** — Interactive tree view of protocols with packet counts and byte percentages
- **Flow Analysis** — TCP/UDP stream tracking, flow table, stream reassembly (follow stream — client/server data in raw/hex view)
- **HTTP Analysis** — HTTP request/response extraction with headers, bodies, and content type detection
- **Search & Filter** — Fast local search across source, destination, protocol, and info fields; advanced filter by protocol, address, port, text, and length range
- **Data Export** — Export filtered or full packet list to CSV or JSON
- **Configurable** — Set custom TShark path and HTTP decoder script paths via `config.json`
- **HTTP Decoders** — Plugin-based HTTP body decoding: Base64, GZip, JSON pretty-print, HTTP request parsing

## Tech Stack

| Layer | Technology |
|-------|-----------|
| Desktop Shell | [Tauri v2](https://v2.tauri.app/) |
| Frontend | Vue 3 + TypeScript |
| UI Library | Element Plus |
| Charts | ECharts + vue-echarts |
| State | Pinia |
| Backend | Rust (`pcap_analyzer_lib`) |
| Packet Engine | TShark (Wireshark CLI) |
| Encoding | encoding_rs, flate2 |
| Export | csv, serde_json |

## Prerequisites

- **TShark** (part of [Wireshark](https://www.wireshark.org/)) must be installed and available in `PATH`, or configured via `config.json`
- **Rust** toolchain (MSRV 1.77.2) — for building the Tauri backend
- **Node.js** (LTS recommended) — for the frontend

## Quick Start

```bash
# 1. Install dependencies
npm install

# 2. Run in development mode
npm run tauri dev

# 3. Build for production
npm run tauri build
```

## Configuration

Edit `config.json` in the project root:

```json
{
    "TShark_Path": "",
    "Http_Decoders": ""
}
```

- `TShark_Path` — Custom path to `tshark` executable (leave empty to auto-detect from PATH)
- `Http_Decoders` — Directory containing HTTP decoder scripts (`.js` files)

## Project Structure

```
├── src/                     # Vue 3 frontend
│   ├── components/          # UI components
│   │   ├── AppToolbar.vue   # Toolbar (open, export, filter)
│   │   ├── FilterDialog.vue # Advanced filter dialog
│   │   ├── FlowAnalysis.vue # TCP/UDP flow tracking & reassembly
│   │   ├── HttpAnalysis.vue # HTTP request/response viewer
│   │   ├── PacketDetail.vue # Packet protocol tree & hex dump
│   │   ├── PacketList.vue   # Main packet table
│   │   ├── ProtocolHierarchy.vue
│   │   ├── StatisticsView.vue
│   │   └── StatusBar.vue    # File info & summary stats
│   ├── api.ts               # Tauri command bindings
│   ├── store.ts             # Pinia state
│   ├── types.ts             # TypeScript types
│   ├── App.vue
│   └── main.ts
├── src-tauri/               # Rust backend
│   ├── src/
│   │   ├── commands.rs      # Tauri command handlers
│   │   ├── config.rs        # config.json reader
│   │   ├── lib.rs           # App setup & plugin registration
│   │   ├── main.rs          # Entry point
│   │   ├── models.rs        # Data models (PacketInfo, Flow, Statistics, etc.)
│   │   └── tshark.rs        # TShark wrapper & parsers
│   ├── Cargo.toml
│   └── tauri.conf.json
├── http-decoders/           # HTTP body decoder plugins
│   ├── base64-decoder.js
│   ├── gzip-decoder.js
│   ├── json-pretty.js
│   └── http-req.js
├── config.json
└── package.json
```

## License

MIT
