# Sayr Desktop Studio — Wrapper Nativo Tauri v2 (Opcional)

A **versão Web aberta** (`studio.html` e os 5 estúdios em Zero-Build PWA) continua sendo o caminho principal, gratuito e acessível em qualquer navegador. Este diretório contém o wrapper desktop nativo opcional em **Tauri v2** para macOS, Windows e Linux.

## Pré-requisitos
- Rust + Cargo (`rustup.rs`)
- Node.js 20+ (usado apenas pelo script `scripts/prepare-desktop-dist.mjs` para isolar os assets estáticos limpos em `desktop-tauri/dist/`, sem `.git/` nem `target/`)
- Tauri CLI v2 (`cargo install tauri-cli --version "^2"`)

## Desenvolvimento local
```bash
cd desktop-tauri/src-tauri
cargo tauri dev
```

## Gerar o Bundle Nativo (`.app` e `.dmg` no macOS)
### 1. Build padrão (Core Audio via WebView + OSC 1.0 UDP nativo)
```bash
cd desktop-tauri/src-tauri
cargo tauri build
```

### 2. Build com enumeração nativa CoreAudio / ALSA / WASAPI + CoreMIDI (`cpal` + `midir`)
```bash
cd desktop-tauri/src-tauri
cargo tauri build --features native-audio
```

Os artefatos finais são gerados em:
- `desktop-tauri/src-tauri/target/release/bundle/macos/Sayr Desktop Studio.app`
- `desktop-tauri/src-tauri/target/release/bundle/dmg/Sayr Desktop Studio_2.22.0_*.dmg`
