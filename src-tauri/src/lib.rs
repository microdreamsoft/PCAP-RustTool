mod commands;
mod config;
mod models;
mod tshark;

use commands::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_cors_fetch::init())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::check_tshark,
            commands::set_tshark_path,
            commands::open_file,
            commands::close_file,
            commands::get_packet_list,
            commands::get_packet_detail,
            commands::get_statistics,
            commands::get_protocol_hierarchy,
            commands::get_flows,
            commands::get_flow_reassembly,
            commands::get_http_exchanges,
            commands::search_packets,
            commands::export_data,
            commands::list_http_decoders,
            commands::get_http_decoder_script,
            commands::get_config,
            commands::reload_config,
            commands::save_config,
            commands::validate_config,
            commands::save_text_file,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
