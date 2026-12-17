use serde::{Deserialize, Serialize};
use std::net::UdpSocket;

#[derive(Serialize)]
pub struct NativeDeviceList {
    pub backend: &'static str,
    pub native_audio_compiled: bool,
    pub audio_inputs: Vec<String>,
    pub audio_outputs: Vec<String>,
    pub midi_inputs: Vec<String>,
    pub midi_outputs: Vec<String>,
}

#[derive(Deserialize)]
pub struct NativeAudioConfig {
    pub input_device: Option<String>,
    pub output_device: Option<String>,
    pub midi_input: Option<String>,
    pub buffer_frames: u32,
    pub sample_rate: u32,
    pub osc_port: u16,
}

#[derive(Serialize)]
pub struct NativeLatencyEstimate {
    pub applied: bool,
    pub backend: &'static str,
    pub buffer_frames: u32,
    pub sample_rate: u32,
    pub roundtrip_ms: f32,
    pub osc_port: u16,
    pub input_device: String,
    pub output_device: String,
    pub midi_input: String,
}

#[derive(Serialize)]
pub struct OscDispatchResult {
    pub ok: bool,
    pub target: String,
    pub bytes_sent: usize,
    pub detail: String,
}

#[cfg(feature = "native-audio")]
pub fn list_native_devices() -> NativeDeviceList {
    use cpal::traits::{DeviceTrait, HostTrait};

    let host = cpal::default_host();
    let audio_inputs = host
        .input_devices()
        .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();
    let audio_outputs = host
        .output_devices()
        .map(|devs| devs.filter_map(|d| d.name().ok()).collect())
        .unwrap_or_default();

    let midi_inputs = midir::MidiInput::new("sayr-desktop-scan")
        .ok()
        .map(|mi| {
            mi.ports()
                .iter()
                .filter_map(|p| mi.port_name(p).ok())
                .collect()
        })
        .unwrap_or_default();

    let midi_outputs = midir::MidiOutput::new("sayr-desktop-scan")
        .ok()
        .map(|mo| {
            mo.ports()
                .iter()
                .filter_map(|p| mo.port_name(p).ok())
                .collect()
        })
        .unwrap_or_default();

    NativeDeviceList {
        backend: "cpal+midir",
        native_audio_compiled: true,
        audio_inputs,
        audio_outputs,
        midi_inputs,
        midi_outputs,
    }
}

#[cfg(not(feature = "native-audio"))]
pub fn list_native_devices() -> NativeDeviceList {
    NativeDeviceList {
        backend: "webview-bridge",
        native_audio_compiled: false,
        audio_inputs: Vec::new(),
        audio_outputs: Vec::new(),
        midi_inputs: Vec::new(),
        midi_outputs: Vec::new(),
    }
}

pub fn apply_native_audio_config(cfg: NativeAudioConfig) -> NativeLatencyEstimate {
    let buffer_frames = match cfg.buffer_frames {
        64 | 128 | 256 | 512 | 1024 => cfg.buffer_frames,
        _ => 128,
    };
    let sample_rate = match cfg.sample_rate {
        44100 | 48000 | 96000 => cfg.sample_rate,
        _ => 48000,
    };
    let osc_port = if cfg.osc_port >= 1024 { cfg.osc_port } else { 9000 };
    let roundtrip_ms = ((2.0 * (buffer_frames as f64) / (sample_rate as f64)) * 1000.0 * 100.0).round() as f32 / 100.0;
    let backend = if cfg!(feature = "native-audio") {
        "cpal+midir"
    } else {
        "webview-bridge"
    };

    NativeLatencyEstimate {
        applied: true,
        backend,
        buffer_frames,
        sample_rate,
        roundtrip_ms,
        osc_port,
        input_device: cfg.input_device.unwrap_or_else(|| "default".to_string()),
        output_device: cfg.output_device.unwrap_or_else(|| "default".to_string()),
        midi_input: cfg.midi_input.unwrap_or_else(|| "all".to_string()),
    }
}

fn pad_osc_string(s: &str) -> Vec<u8> {
    let mut bytes = s.as_bytes().to_vec();
    bytes.push(0);
    while bytes.len() % 4 != 0 {
        bytes.push(0);
    }
    bytes
}

/// Constrói e envia um pacote OSC 1.0 mínimo (`/sayr/transport` com action:string e bpm:float32) via UDP local.
pub fn send_osc_transport(action: &str, bpm: f32, port: u16) -> OscDispatchResult {
    let target = format!("127.0.0.1:{}", port);
    let safe_action = match action {
        "start" | "stop" | "bpm" => action,
        _ => "bpm",
    };
    let clamped_bpm = bpm.clamp(30.0, 260.0);

    let mut packet = Vec::with_capacity(64);
    packet.extend_from_slice(&pad_osc_string("/sayr/transport"));
    packet.extend_from_slice(&pad_osc_string(",sf"));
    packet.extend_from_slice(&pad_osc_string(safe_action));
    packet.extend_from_slice(&clamped_bpm.to_be_bytes());

    match UdpSocket::bind("127.0.0.1:0").and_then(|sock| sock.send_to(&packet, &target)) {
        Ok(sent) => OscDispatchResult {
            ok: true,
            target,
            bytes_sent: sent,
            detail: format!("OSC /sayr/transport {} {:.1}", safe_action, clamped_bpm),
        },
        Err(err) => OscDispatchResult {
            ok: false,
            target,
            bytes_sent: 0,
            detail: err.to_string(),
        },
    }
}
