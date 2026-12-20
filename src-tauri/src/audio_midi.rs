use serde::{Deserialize, Serialize};
use std::net::UdpSocket;
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::time::Duration;
use tauri::{AppHandle, Emitter};

static OSC_LISTENING: AtomicBool = AtomicBool::new(false);
static OSC_LISTEN_PORT: AtomicU16 = AtomicU16::new(9001);
static OSC_RX_COUNT: AtomicU64 = AtomicU64::new(0);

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

#[derive(Serialize, Clone)]
pub struct OscListenerStatus {
    pub listening: bool,
    pub port: u16,
    pub messages_received: u64,
    pub detail: String,
}

#[derive(Serialize, Clone)]
pub struct IncomingOscEvent {
    pub address: String,
    pub action: Option<String>,
    pub entity_id: Option<String>,
    pub root_q: Option<i32>,
    pub bpm: Option<f32>,
    pub a4_hz: Option<f32>,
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
    let roundtrip_ms =
        ((2.0 * (buffer_frames as f64) / (sample_rate as f64)) * 1000.0 * 100.0).round() as f32
            / 100.0;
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

fn read_osc_string(buf: &[u8], offset: &mut usize) -> Option<String> {
    if *offset >= buf.len() {
        return None;
    }
    let slice = &buf[*offset..];
    let nul = slice.iter().position(|&b| b == 0)?;
    let s = std::str::from_utf8(&slice[..nul]).ok()?.to_string();
    let padded = ((nul + 1) + 3) & !3;
    *offset += padded;
    Some(s)
}

fn read_osc_f32(buf: &[u8], offset: &mut usize) -> Option<f32> {
    if *offset + 4 > buf.len() {
        return None;
    }
    let arr: [u8; 4] = buf[*offset..*offset + 4].try_into().ok()?;
    *offset += 4;
    Some(f32::from_be_bytes(arr))
}

fn read_osc_i32(buf: &[u8], offset: &mut usize) -> Option<i32> {
    if *offset + 4 > buf.len() {
        return None;
    }
    let arr: [u8; 4] = buf[*offset..*offset + 4].try_into().ok()?;
    *offset += 4;
    Some(i32::from_be_bytes(arr))
}

/// Decodifica um pacote OSC 1.0 simples para eventos suportados pelo Sayr Desktop Studio.
pub fn parse_osc_packet(buf: &[u8]) -> Option<IncomingOscEvent> {
    let mut offset = 0;
    let address = read_osc_string(buf, &mut offset)?;
    if !address.starts_with('/') {
        return None;
    }
    let tags = read_osc_string(buf, &mut offset).unwrap_or_default();
    let tag_chars: Vec<char> = tags.strip_prefix(',').unwrap_or("").chars().collect();

    let mut strs: Vec<String> = Vec::new();
    let mut floats: Vec<f32> = Vec::new();
    let mut ints: Vec<i32> = Vec::new();

    for ch in tag_chars {
        match ch {
            's' => {
                if let Some(v) = read_osc_string(buf, &mut offset) {
                    strs.push(v);
                }
            }
            'f' => {
                if let Some(v) = read_osc_f32(buf, &mut offset) {
                    floats.push(v);
                }
            }
            'i' => {
                if let Some(v) = read_osc_i32(buf, &mut offset) {
                    ints.push(v);
                }
            }
            _ => {}
        }
    }

    match address.as_str() {
        "/sayr/transport" => Some(IncomingOscEvent {
            address,
            action: strs.first().cloned(),
            entity_id: None,
            root_q: None,
            bpm: floats.first().copied().or_else(|| ints.first().map(|&v| v as f32)),
            a4_hz: None,
        }),
        "/sayr/bpm" => Some(IncomingOscEvent {
            address,
            action: Some("bpm".to_string()),
            entity_id: None,
            root_q: None,
            bpm: floats.first().copied().or_else(|| ints.first().map(|&v| v as f32)),
            a4_hz: None,
        }),
        "/sayr/maqam" => Some(IncomingOscEvent {
            address,
            action: None,
            entity_id: strs.first().cloned(),
            root_q: ints.first().copied(),
            bpm: None,
            a4_hz: None,
        }),
        "/sayr/a4" => Some(IncomingOscEvent {
            address,
            action: None,
            entity_id: None,
            root_q: None,
            bpm: None,
            a4_hz: floats.first().copied().or_else(|| ints.first().map(|&v| v as f32)),
        }),
        _ => None,
    }
}

pub fn osc_listener_status() -> OscListenerStatus {
    let listening = OSC_LISTENING.load(Ordering::SeqCst);
    let port = OSC_LISTEN_PORT.load(Ordering::SeqCst);
    let messages_received = OSC_RX_COUNT.load(Ordering::SeqCst);
    OscListenerStatus {
        listening,
        port,
        messages_received,
        detail: if listening {
            format!("OSC UDP escutando em 127.0.0.1:{}", port)
        } else {
            "OSC UDP inativo".to_string()
        },
    }
}

pub fn stop_osc_listener() -> OscListenerStatus {
    OSC_LISTENING.store(false, Ordering::SeqCst);
    osc_listener_status()
}

pub fn start_osc_listener(app: AppHandle, port: u16) -> OscListenerStatus {
    let safe_port = if port >= 1024 { port } else { 9001 };
    if OSC_LISTENING.load(Ordering::SeqCst) && OSC_LISTEN_PORT.load(Ordering::SeqCst) == safe_port {
        return osc_listener_status();
    }
    OSC_LISTENING.store(false, Ordering::SeqCst);
    let bind_addr = format!("127.0.0.1:{}", safe_port);
    let socket = match UdpSocket::bind(&bind_addr) {
        Ok(s) => s,
        Err(err) => {
            return OscListenerStatus {
                listening: false,
                port: safe_port,
                messages_received: OSC_RX_COUNT.load(Ordering::SeqCst),
                detail: format!("Erro ao abrir {}: {}", bind_addr, err),
            };
        }
    };
    let _ = socket.set_read_timeout(Some(Duration::from_millis(250)));
    OSC_LISTEN_PORT.store(safe_port, Ordering::SeqCst);
    OSC_LISTENING.store(true, Ordering::SeqCst);

    std::thread::spawn(move || {
        let mut buf = [0u8; 512];
        while OSC_LISTENING.load(Ordering::SeqCst) && OSC_LISTEN_PORT.load(Ordering::SeqCst) == safe_port {
            if let Ok((len, _addr)) = socket.recv_from(&mut buf) {
                if let Some(ev) = parse_osc_packet(&buf[..len]) {
                    OSC_RX_COUNT.fetch_add(1, Ordering::SeqCst);
                    let _ = app.emit("sayr://osc-in", ev);
                }
            }
        }
    });

    osc_listener_status()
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

/// Envia contexto modal (`/sayr/context` com maqam:string, rootQ:int32, a4Hz:float32) via UDP local.
pub fn send_osc_context(entity_id: &str, root_q: i32, a4_hz: f32, port: u16) -> OscDispatchResult {
    let target = format!("127.0.0.1:{}", port);
    let safe_entity: String = entity_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(32)
        .collect();
    let safe_root = root_q.clamp(0, 22);
    let safe_a4 = a4_hz.clamp(415.0, 446.0);

    let mut packet = Vec::with_capacity(64);
    packet.extend_from_slice(&pad_osc_string("/sayr/context"));
    packet.extend_from_slice(&pad_osc_string(",sif"));
    packet.extend_from_slice(&pad_osc_string(&safe_entity));
    packet.extend_from_slice(&safe_root.to_be_bytes());
    packet.extend_from_slice(&safe_a4.to_be_bytes());

    match UdpSocket::bind("127.0.0.1:0").and_then(|sock| sock.send_to(&packet, &target)) {
        Ok(sent) => OscDispatchResult {
            ok: true,
            target,
            bytes_sent: sent,
            detail: format!("OSC /sayr/context {} {} {:.1}", safe_entity, safe_root, safe_a4),
        },
        Err(err) => OscDispatchResult {
            ok: false,
            target,
            bytes_sent: 0,
            detail: err.to_string(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_osc_packet(addr: &str, tags: &str, args: &[u8]) -> Vec<u8> {
        let mut p = Vec::new();
        p.extend_from_slice(&pad_osc_string(addr));
        p.extend_from_slice(&pad_osc_string(tags));
        p.extend_from_slice(args);
        p
    }

    #[test]
    fn test_apply_native_audio_config_valid_and_fallbacks() {
        let valid = apply_native_audio_config(NativeAudioConfig {
            input_device: Some("Scarlett 2i2".to_string()),
            output_device: Some("Studio Monitors".to_string()),
            midi_input: Some("LinnStrument".to_string()),
            buffer_frames: 128,
            sample_rate: 48000,
            osc_port: 9005,
        });
        assert!(valid.applied);
        assert_eq!(valid.buffer_frames, 128);
        assert_eq!(valid.sample_rate, 48000);
        assert_eq!(valid.osc_port, 9005);
        assert!((valid.roundtrip_ms - 5.33).abs() < 0.02);
        assert_eq!(valid.input_device, "Scarlett 2i2");

        let fallback = apply_native_audio_config(NativeAudioConfig {
            input_device: None,
            output_device: None,
            midi_input: None,
            buffer_frames: 999,
            sample_rate: 12345,
            osc_port: 80,
        });
        assert_eq!(fallback.buffer_frames, 128);
        assert_eq!(fallback.sample_rate, 48000);
        assert_eq!(fallback.osc_port, 9000);
        assert_eq!(fallback.input_device, "default");
        assert_eq!(fallback.output_device, "default");
        assert_eq!(fallback.midi_input, "all");
    }

    #[test]
    fn test_pad_and_read_osc_string_alignment() {
        for sample in ["", "a", "abc", "abcd", "/sayr/bpm", "/sayr/transport"] {
            let padded = pad_osc_string(sample);
            assert_eq!(padded.len() % 4, 0);
            assert_eq!(*padded.last().unwrap_or(&1), 0);
            let mut offset = 0;
            let decoded = read_osc_string(&padded, &mut offset);
            assert_eq!(decoded.as_deref(), Some(sample));
            assert_eq!(offset, padded.len());
        }
    }

    #[test]
    fn test_parse_osc_packet_supported_routes() {
        let mut args = pad_osc_string("start");
        args.extend_from_slice(&120.0_f32.to_be_bytes());
        let ev = parse_osc_packet(&build_osc_packet("/sayr/transport", ",sf", &args)).unwrap();
        assert_eq!(ev.address, "/sayr/transport");
        assert_eq!(ev.action.as_deref(), Some("start"));
        assert_eq!(ev.bpm, Some(120.0));

        let ev_bpm = parse_osc_packet(&build_osc_packet(
            "/sayr/bpm",
            ",i",
            &104_i32.to_be_bytes(),
        ))
        .unwrap();
        assert_eq!(ev_bpm.action.as_deref(), Some("bpm"));
        assert_eq!(ev_bpm.bpm, Some(104.0));

        let mut maq_args = pad_osc_string("bayati");
        maq_args.extend_from_slice(&4_i32.to_be_bytes());
        let ev_maq = parse_osc_packet(&build_osc_packet("/sayr/maqam", ",si", &maq_args)).unwrap();
        assert_eq!(ev_maq.entity_id.as_deref(), Some("bayati"));
        assert_eq!(ev_maq.root_q, Some(4));

        let ev_a4 = parse_osc_packet(&build_osc_packet(
            "/sayr/a4",
            ",f",
            &432.0_f32.to_be_bytes(),
        ))
        .unwrap();
        assert_eq!(ev_a4.a4_hz, Some(432.0));
    }

    #[test]
    fn test_parse_osc_packet_rejects_malformed_or_unknown() {
        assert!(parse_osc_packet(&[]).is_none());
        assert!(parse_osc_packet(b"no-slash\0\0\0\0").is_none());
        assert!(parse_osc_packet(&build_osc_packet("/unknown/route", ",i", &1_i32.to_be_bytes())).is_none());
        // Truncated float payload should not panic
        let ev = parse_osc_packet(&build_osc_packet("/sayr/bpm", ",f", &[0x42, 0x00])).unwrap();
        assert_eq!(ev.bpm, None);
    }

    #[test]
    fn test_send_osc_transport_and_context_roundtrip_and_sanitization() {
        let rx = UdpSocket::bind("127.0.0.1:0").unwrap();
        rx.set_read_timeout(Some(Duration::from_millis(250))).unwrap();
        let port = rx.local_addr().unwrap().port();

        let res = send_osc_transport("evil_action", 999.0, port);
        assert!(res.ok);
        assert!(res.bytes_sent > 0);
        let mut buf = [0u8; 256];
        let (len, _) = rx.recv_from(&mut buf).unwrap();
        let ev = parse_osc_packet(&buf[..len]).unwrap();
        assert_eq!(ev.action.as_deref(), Some("bpm"));
        assert_eq!(ev.bpm, Some(260.0));

        let ctx_res = send_osc_context("rast;rm -rf /", 99, 500.0, port);
        assert!(ctx_res.ok);
        assert!(ctx_res.detail.contains("rastrm-rf"));
        assert!(ctx_res.detail.contains("22"));
        assert!(ctx_res.detail.contains("446.0"));
    }
}
