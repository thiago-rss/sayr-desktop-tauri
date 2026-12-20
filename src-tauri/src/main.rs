#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio_midi;
mod sayr_dsp_ffi;

use audio_midi::{
    apply_native_audio_config, list_native_devices, osc_listener_status, send_osc_context,
    send_osc_transport, start_osc_listener, stop_osc_listener, NativeAudioConfig,
    NativeDeviceList, NativeLatencyEstimate, OscDispatchResult, OscListenerStatus,
};
use serde::Serialize;
use std::fs;
use std::path::PathBuf;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Serialize)]
struct SayrRuntimeInfo {
    platform: &'static str,
    arch: &'static str,
    version: &'static str,
    native_audio_feature: bool,
    sayr_dsp_kernel_feature: bool,
    osc_udp_ready: bool,
    osc_bidirectional: bool,
    multi_window_ready: bool,
    local_library_ready: bool,
}

#[derive(Serialize)]
struct LibraryEntry {
    subdir: String,
    name: String,
    size_bytes: u64,
    modified_epoch_ms: u128,
}

#[derive(Serialize)]
struct LibraryInfo {
    root_path: String,
    entries: Vec<LibraryEntry>,
}

#[derive(Serialize, Clone)]
struct OpenedFilePayload {
    path: String,
    filename: String,
    content: String,
}

fn sayr_library_root() -> PathBuf {
    let home = std::env::var("HOME")
        .or_else(|_| std::env::var("USERPROFILE"))
        .unwrap_or_else(|_| ".".to_string());
    let root = PathBuf::from(home).join("Documents").join("Sayr Audio Labs");
    for sub in ["sessions", "takes", "classroom"] {
        let _ = fs::create_dir_all(root.join(sub));
    }
    root
}

fn sanitize_subdir(subdir: &str) -> &'static str {
    match subdir {
        "takes" => "takes",
        "classroom" => "classroom",
        _ => "sessions",
    }
}

fn sanitize_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        .take(120)
        .collect();
    let trimmed = cleaned.trim_start_matches('.');
    if trimmed.is_empty() {
        "sayr-session.sayrpack".to_string()
    } else {
        trimmed.to_string()
    }
}

#[tauri::command]
fn sayr_runtime_info() -> SayrRuntimeInfo {
    SayrRuntimeInfo {
        platform: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        version: env!("CARGO_PKG_VERSION"),
        native_audio_feature: cfg!(feature = "native-audio"),
        sayr_dsp_kernel_feature: sayr_dsp_ffi::kernel_ffi_available(),
        osc_udp_ready: true,
        osc_bidirectional: true,
        multi_window_ready: true,
        local_library_ready: true,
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

#[tauri::command]
fn sayr_open_studio_window(
    app: tauri::AppHandle,
    studio_id: String,
    title: String,
    url: String,
) -> Result<bool, String> {
    let safe_id: String = studio_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .take(32)
        .collect();
    let label = format!("studio-{}", if safe_id.is_empty() { "pane" } else { &safe_id });
    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.unminimize();
        let _ = existing.set_focus();
        return Ok(true);
    }
    let clean_rel = url.trim_start_matches("./");
    let webview_url = if clean_rel.starts_with("https://") || clean_rel.starts_with("http://") {
        let parsed = clean_rel.parse().map_err(|e| format!("URL inválida: {e}"))?;
        WebviewUrl::External(parsed)
    } else {
        WebviewUrl::App(PathBuf::from(clean_rel))
    };
    WebviewWindowBuilder::new(&app, &label, webview_url)
        .title(&title)
        .inner_size(1240.0, 820.0)
        .min_inner_size(760.0, 520.0)
        .resizable(true)
        .build()
        .map_err(|e| format!("Erro ao abrir janela nativa: {e}"))?;
    Ok(true)
}

#[tauri::command]
fn sayr_library_info() -> LibraryInfo {
    let root = sayr_library_root();
    let mut entries: Vec<LibraryEntry> = Vec::new();
    for sub in ["sessions", "classroom", "takes"] {
        let dir = root.join(sub);
        if let Ok(rd) = fs::read_dir(&dir) {
            for item in rd.flatten() {
                if let Ok(meta) = item.metadata() {
                    if !meta.is_file() {
                        continue;
                    }
                    let name = item.file_name().to_string_lossy().to_string();
                    if name.starts_with('.') {
                        continue;
                    }
                    let modified_epoch_ms = meta
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_millis())
                        .unwrap_or(0);
                    entries.push(LibraryEntry {
                        subdir: sub.to_string(),
                        name,
                        size_bytes: meta.len(),
                        modified_epoch_ms,
                    });
                }
            }
        }
    }
    entries.sort_by(|a, b| b.modified_epoch_ms.cmp(&a.modified_epoch_ms));
    entries.truncate(100);
    LibraryInfo {
        root_path: root.to_string_lossy().to_string(),
        entries,
    }
}

#[tauri::command]
fn sayr_library_save_text(
    subdir: String,
    filename: String,
    content: String,
) -> Result<String, String> {
    if content.len() > 8 * 1024 * 1024 {
        return Err("Arquivo excede limite de 8 MB".to_string());
    }
    let root = sayr_library_root();
    let target = root
        .join(sanitize_subdir(&subdir))
        .join(sanitize_filename(&filename));
    fs::write(&target, content.as_bytes()).map_err(|e| format!("Falha ao salvar: {e}"))?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
fn sayr_library_read_text(subdir: String, filename: String) -> Result<String, String> {
    let root = sayr_library_root();
    let target = root
        .join(sanitize_subdir(&subdir))
        .join(sanitize_filename(&filename));
    let meta = fs::metadata(&target).map_err(|e| format!("Arquivo não encontrado: {e}"))?;
    if meta.len() > 8 * 1024 * 1024 {
        return Err("Arquivo excede limite de 8 MB".to_string());
    }
    fs::read_to_string(&target).map_err(|e| format!("Falha ao ler arquivo: {e}"))
}

fn main() {
    let app = tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            sayr_runtime_info,
            sayr_list_native_devices,
            sayr_apply_audio_config,
            sayr_send_osc_transport,
            sayr_send_osc_context,
            sayr_start_osc_listener,
            sayr_stop_osc_listener,
            sayr_osc_listener_status,
            sayr_open_studio_window,
            sayr_library_info,
            sayr_library_save_text,
            sayr_library_read_text
        ])
        .build(tauri::generate_context!())
        .expect("error while building Sayr Desktop Studio");

    app.run(|app_handle, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = event {
            for u in urls {
                if let Ok(path) = u.to_file_path() {
                    let ext = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_ascii_lowercase();
                    if matches!(ext.as_str(), "sayrpack" | "json" | "scl") {
                        if let Ok(meta) = fs::metadata(&path) {
                            if meta.len() <= 4 * 1024 * 1024 {
                                if let Ok(content) = fs::read_to_string(&path) {
                                    let payload = OpenedFilePayload {
                                        path: path.to_string_lossy().to_string(),
                                        filename: path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().to_string())
                                            .unwrap_or_default(),
                                        content,
                                    };
                                    let _ = app_handle.emit("sayr://open-file", payload);
                                }
                            }
                        }
                    }
                }
            }
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (app_handle, event);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_subdir_blocks_path_traversal() {
        assert_eq!(sanitize_subdir("takes"), "takes");
        assert_eq!(sanitize_subdir("classroom"), "classroom");
        assert_eq!(sanitize_subdir("sessions"), "sessions");
        assert_eq!(sanitize_subdir("../etc"), "sessions");
        assert_eq!(sanitize_subdir("../../root"), "sessions");
        assert_eq!(sanitize_subdir(""), "sessions");
    }

    #[test]
    fn test_sanitize_filename_enforces_safe_charset_and_length() {
        assert_eq!(
            sanitize_filename("maqam-rast_01.sayrpack"),
            "maqam-rast_01.sayrpack"
        );
        assert_eq!(sanitize_filename("../../.env"), "env");
        assert_eq!(sanitize_filename("..."), "sayr-session.sayrpack");
        assert_eq!(sanitize_filename("///   "), "sayr-session.sayrpack");
        let long = "a".repeat(200);
        assert_eq!(sanitize_filename(&long).len(), 120);
    }

    #[test]
    fn test_sayr_runtime_info_flags() {
        let info = sayr_runtime_info();
        assert_eq!(info.version, env!("CARGO_PKG_VERSION"));
        assert!(info.osc_udp_ready);
        assert!(info.osc_bidirectional);
        assert!(info.multi_window_ready);
        assert!(info.local_library_ready);
    }
}
