#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio_midi;

use audio_midi::{
    apply_native_audio_config, list_native_devices, osc_listener_status, send_osc_context,
    send_osc_transport, start_osc_listener, stop_osc_listener, NativeAudioConfig,
    NativeDeviceList, NativeLatencyEstimate, OscDispatchResult, OscListenerStatus,
};
use serde::Serialize;

#[derive(Serialize)]
struct SayrRuntimeInfo {
    platform: &'static str,
    arch: &'static str,
    version: &'static str,
    native_audio_feature: bool,
    osc_udp_ready: bool,
    osc_bidirectional: bool,
}

#[tauri::command]
fn sayr_runtime_info() -> SayrRuntimeInfo {
    SayrRuntimeInfo {
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        version: env!("CARGO_PKG_VERSION"),
        native_audio_feature: cfg!(feature = "native-audio"),
        osc_udp_ready: true,
        osc_bidirectional: true,
    }
}

#[tauri::command]
fn sayr_list_native_devices() -> NativeDeviceList {
    list_native_devices()
}

#[tauri::command]
fn sayr_apply_audio_config(config: NativeAudioConfig) -> NativeLatencyEstimate {
    apply_native_audio_config(config)
}

#[tauri::command]
fn sayr_send_osc_transport(action: String, bpm: f32, port: Option<u16>) -> OscDispatchResult {
    send_osc_transport(&action, bpm, port.unwrap_or(9000))
}

#[tauri::command]
fn sayr_send_osc_context(
    entity_id: String,
    root_q: i32,
    a4_hz: f32,
    port: Option<u16>,
) -> OscDispatchResult {
    send_osc_context(&entity_id, root_q, a4_hz, port.unwrap_or(9000))
}

#[tauri::command]
fn sayr_start_osc_listener(app: tauri::AppHandle, port: Option<u16>) -> OscListenerStatus {
    start_osc_listener(app, port.unwrap_or(9001))
}

#[tauri::command]
fn sayr_stop_osc_listener() -> OscListenerStatus {
    stop_osc_listener()
}

#[tauri::command]
fn sayr_osc_listener_status() -> OscListenerStatus {
    osc_listener_status()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            sayr_runtime_info,
            sayr_list_native_devices,
            sayr_apply_audio_config,
            sayr_send_osc_transport,
            sayr_send_osc_context,
            sayr_start_osc_listener,
            sayr_stop_osc_listener,
            sayr_osc_listener_status
        ])
        .run(tauri::generate_context!())
        .expect("error while running Sayr Desktop Studio");
}
