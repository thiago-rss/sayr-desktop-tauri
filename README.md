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

## Build de Produção (macOS / Windows / Linux)
```bash
cd desktop-tauri
cargo tauri build
```

## Arquitetura de Expansão Nativa (Rust)
O arquivo `src-tauri/src/main.rs` já expõe o comando `sayr_runtime_info` e está preparado para receber futuros módulos nativos sem alterar a interface Web:
- **Áudio de Baixa Latência (< 5 ms)**: `cpal` (CoreAudio no macOS, WASAPI/ASIO no Windows, PipeWire/ALSA no Linux).
- **MIDI / MPE Nativo**: `midir` sem bloqueios de permissão de navegador.
- **Sincronização de Estúdio**: Ableton Link / OSC via UDP local.
