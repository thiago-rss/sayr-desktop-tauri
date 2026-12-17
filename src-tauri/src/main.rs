#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;

#[derive(Serialize)]
struct SayrRuntimeInfo {
    platform: &'static str,
    arch: &'static str,
    native_audio_ready: bool,
}

#[tauri::command]
fn sayr_runtime_info() -> SayrRuntimeInfo {
    SayrRuntimeInfo {
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        native_audio_ready: true,
    }
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![sayr_runtime_info])
        .run(tauri::generate_context!())
        .expect("error while running Sayr Desktop Studio");
}
