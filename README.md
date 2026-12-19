# Sayr Desktop Studio (Tauri v2 · Branch `tauri`)

Wrapper desktop multiplataforma (macOS, Linux e Windows) para o **Sayr Desktop Studio (`studio.html`)**, empacotando offline os **6 estúdios da suíte Sayr Audio Labs**:

1. **I · App Oud Visualizer** (braço 24-TET/53-TET, maqamat e síntese acústica)
2. **II · Sayr FretLab** (cordas trasteadas 4–8c, microtonalidade e luteria)
3. **III · Sayr MicroLab** (teclados microtonais, Tonnetz e Scala `.scl`/`.kbm`)
4. **IV · Sayr Melograph** (afinação óptica 360° e curva contínua)
5. **V · Sayr Iqa' Studio** (roda rítmica 360° e bateria 8 pistas)
6. **VI · Sayr BassLab Web** (contrabaixo elétrico 4/5/6c, Fretless 24-TET e Acústico 3/4 & 4/4, em repositório irmão `../app-sayr-basslab`)

## Pré-requisitos
- Node.js 22+
- Rust (`rustup`, `cargo`) + Tauri CLI v2 (`cargo install tauri-cli --version "^2"`)
- No Linux: `libwebkit2gtk-4.1-dev`, `libappindicator3-dev`, `librsvg2-dev`, `patchelf`, `libasound2-dev`

## Preparar o bundle estático offline
O script `scripts/prepare-desktop-dist.mjs` copia o Portal, `studio.html`, `core/` e, quando presentes no diretório irmão (`../`), injeta o Desktop Bridge nos demais estúdios:

```bash
npm run desktop:prepare
```

## Desenvolvimento e Build Tauri v2
```bash
# Modo desenvolvimento com recarga do dist
cd desktop-tauri
cargo tauri dev

# Build de produção (.app/.dmg, .AppImage/.deb ou .msi/.exe)
cargo tauri build
```

### Feature opcional de Áudio/MIDI Nativo (`cpal` + `midir`)
```bash
cd desktop-tauri/src-tauri
cargo check --features native-audio
```

## Integração Contínua (CI)
A branch `tauri` executa automaticamente `.github/workflows/tauri-ci.yml` em `macos-latest`, `ubuntu-latest` e `windows-latest`, validando `npm run check:portal`, `npm run desktop:prepare` e `cargo check --locked`.
