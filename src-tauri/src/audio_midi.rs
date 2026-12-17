use serde::Serialize;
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
