#!/usr/bin/env node
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const REPO_ROOT = path.resolve(__dirname, '..');
const WORKSPACE_PARENT = path.resolve(REPO_ROOT, '..');
const PORTAL_ROOT = process.env.SAYR_PORTAL_DIR
  ? path.resolve(process.env.SAYR_PORTAL_DIR)
  : path.join(WORKSPACE_PARENT, 'sayr-audio-labs');
const DIST = path.join(REPO_ROOT, 'dist');

const STATIC_ENTRIES = [
  'index.html',
  'studio.html',
  'manifest.json',
  'sw.js',
  'assets',
  'core',
  'portal'
];

const SIBLING_STUDIOS = [
  { id: 'oud', dir: 'App-Oud-Visualizer' },
  { id: 'fretlab', dir: 'app-sayr-fretlab' },
  { id: 'microlab', dir: 'app-sayr-microlab' },
  { id: 'melograph', dir: 'App-Sayr-Melograph' },
  { id: 'iqa', dir: 'app-sayr-iqa' },
  { id: 'basslab', dir: 'app-sayr-basslab' }
];

const EXCLUDED_DIRS = new Set([
  '.git', '.github', 'node_modules', 'scripts', 'docs', 'tests',
  'test-results', 'playwright-report', 'desktop-tauri', 'desktop-macos', 'target'
]);

const EXCLUDED_FILES = new Set([
  '.DS_Store', '.gitignore', '.nojekyll', 'package.json',
  'package-lock.json', 'playwright.config.js', 'playwright.config.mjs'
]);

if (!fs.existsSync(path.join(PORTAL_ROOT, 'studio.html'))) {
  console.error(`ERRO: Portal Sayr não encontrado em ${PORTAL_ROOT}. Clone sayr-audio-labs ao lado ou defina SAYR_PORTAL_DIR.`);
  process.exit(1);
}

fs.rmSync(DIST, { recursive: true, force: true });
fs.mkdirSync(DIST, { recursive: true });

let copiedCount = 0;

function copyRecursive(src, dst, filterMode = false) {
  const stat = fs.statSync(src);
  if (stat.isDirectory()) {
    fs.mkdirSync(dst, { recursive: true });
    for (const entry of fs.readdirSync(src)) {
      if (entry === '.DS_Store' || entry.startsWith('.')) continue;
      if (filterMode && EXCLUDED_DIRS.has(entry)) continue;
      copyRecursive(path.join(src, entry), path.join(dst, entry), filterMode);
    }
    return;
  }
  const base = path.basename(src);
  if (filterMode && (EXCLUDED_FILES.has(base) || base.endsWith('.md'))) return;
  fs.copyFileSync(src, dst);
  copiedCount += 1;
}

function injectDesktopBridge(studioIndexPath) {
  let html = fs.readFileSync(studioIndexPath, 'utf8');
  if (!html.includes('desktopEmbeddedBridge.css')) {
    html = html.replace(/<\/head>/i, '  <link rel="stylesheet" href="../../portal/styles/desktopEmbeddedBridge.css" />\n</head>');
  }
  if (!html.includes('desktopEmbeddedBridge.js')) {
    html = html.replace(/<\/body>/i, '  <script type="module" src="../../portal/js/desktopEmbeddedBridge.js"></script>\n</body>');
  }
  fs.writeFileSync(studioIndexPath, html, 'utf8');
}

for (const rel of STATIC_ENTRIES) {
  const src = path.join(PORTAL_ROOT, rel);
  if (!fs.existsSync(src)) continue;
  copyRecursive(src, path.join(DIST, rel), false);
}

const bundledStudios = [];
const studiosDstRoot = path.join(DIST, 'studios');
fs.mkdirSync(studiosDstRoot, { recursive: true });

for (const st of SIBLING_STUDIOS) {
  try {
    const srcDir = path.join(WORKSPACE_PARENT, st.dir);
    if (!fs.existsSync(path.join(srcDir, 'index.html'))) continue;
    const dstDir = path.join(studiosDstRoot, st.id);
    copyRecursive(srcDir, dstDir, true);
    injectDesktopBridge(path.join(dstDir, 'index.html'));
    bundledStudios.push(st.id);
  } catch {
    // Estúdio irmão opcional ausente; studio.html fará fallback para URL remota
  }
}

fs.writeFileSync(
  path.join(studiosDstRoot, 'manifest.json'),
  JSON.stringify({
    version: '4.2.0',
    bundled: bundledStudios,
    offlineReady: bundledStudios.length === SIBLING_STUDIOS.length
  }, null, 2)
);

console.log(`✓ Sayr Desktop Tauri dist preparado (${copiedCount} arquivos · ${bundledStudios.length}/6 estúdios offline: ${bundledStudios.join(', ') || 'nenhum'}).`);
