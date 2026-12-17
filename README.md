# Sayr Desktop Studio — Empacotamento Nativo Opcional (Tauri v2)

Este diretório permite compilar o **Sayr Desktop Studio** (`../studio.html`) como aplicativo desktop nativo leve (~10 MB) para **macOS (`.app`/`.dmg`)**, **Windows (`.msi`)** e **Linux (`.AppImage`)**, mantendo a versão Web 100% intacta, aberta e Zero-Build na raiz do repositório.

## Pré-requisitos
- Rust + Cargo (`rustup.rs`)
- Tauri CLI v2: `cargo install tauri-cli --version "^2"`

## Desenvolvimento Local (Desktop Nativo)
```bash
cd desktop-tauri
cargo tauri dev
```

## Build com Áudio/MIDI Nativo (`cpal` + `midir`)
Para compilar com enumeração nativa de interfaces de áudio (CoreAudio/WASAPI/PipeWire) e portas MIDI via Rust:
```bash
cd desktop-tauri
cargo tauri build -- --features native-audio
```

## Comandos Nativos Expostos ao Frontend (`studio.html`)
- `sayr_runtime_info`: informa sistema operacional, arquitetura, versão e status da feature `native-audio`.
- `sayr_list_native_devices`: lista entradas/saídas de áudio (`cpal`) e portas MIDI (`midir`) quando compilado com `native-audio`.
- `sayr_send_osc_transport`: transmite pacotes OSC 1.0 (`/sayr/transport` `action`, `bpm`) via UDP local (`127.0.0.1:9000`) para integração direta com DAWs, Max/MSP, Pure Data ou SuperCollider.
