// Derives the Tauri bundle icons (PNG, ICO, ICNS) from the generated teal mark SVGs.
// The Tauri CLI icon command rasterises each profile: compact for sizes up to 64 px,
// master for 128 px and above. Because the CLI takes a single source, this script
// rasterises both profiles and packs the ICO and ICNS containers from the results.
// Usage: pnpm icons  (runs scripts/build-icons.js first)
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import { createRequire } from 'node:module';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../', import.meta.url));
const brandDir = path.join(root, 'assets/brand');
const iconsDir = path.join(root, 'src-tauri/icons');
const tauriCli = createRequire(import.meta.url).resolve('@tauri-apps/cli/tauri.js');

const SOURCES = {
  compact: { svg: 'quotametro-mark-teal-compact.svg', sizes: [16, 24, 32, 48, 64] },
  master: { svg: 'quotametro-mark-teal.svg', sizes: [128, 256, 512, 1024] },
};

function rasterise(profile, outputDir) {
  const { svg, sizes } = SOURCES[profile];
  const result = spawnSync(
    process.execPath,
    [tauriCli, 'icon', path.join(brandDir, svg), '-o', outputDir, '-p', sizes.join(',')],
    { stdio: 'inherit' },
  );
  if (result.status !== 0) {
    throw new Error(`tauri icon failed for the ${profile} profile.`);
  }
  return new Map(
    sizes.map((size) => [size, fs.readFileSync(path.join(outputDir, `${size}x${size}.png`))]),
  );
}

// ICO with PNG-compressed entries, in the order the Tauri CLI writes them.
function ico(entries) {
  const header = Buffer.alloc(6 + 16 * entries.length);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(entries.length, 4);
  let offset = header.length;
  entries.forEach(([size, png], index) => {
    const at = 6 + 16 * index;
    header.writeUInt8(size >= 256 ? 0 : size, at);
    header.writeUInt8(size >= 256 ? 0 : size, at + 1);
    header.writeUInt16LE(1, at + 4);
    header.writeUInt16LE(32, at + 6);
    header.writeUInt32LE(png.length, at + 8);
    header.writeUInt32LE(offset, at + 12);
    offset += png.length;
  });
  return Buffer.concat([header, ...entries.map(([, png]) => png)]);
}

// ICNS with PNG entries only; macOS reads PNG data for every type listed here.
function icns(entries) {
  const chunks = entries.map(([type, png]) => {
    const head = Buffer.alloc(8);
    head.write(type, 0, 'latin1');
    head.writeUInt32BE(png.length + 8, 4);
    return Buffer.concat([head, png]);
  });
  const head = Buffer.alloc(8);
  head.write('icns', 0, 'latin1');
  head.writeUInt32BE(8 + chunks.reduce((sum, chunk) => sum + chunk.length, 0), 4);
  return Buffer.concat([head, ...chunks]);
}

const workDir = fs.mkdtempSync(path.join(os.tmpdir(), 'quotametro-icons-'));
try {
  const compact = rasterise('compact', path.join(workDir, 'compact'));
  const master = rasterise('master', path.join(workDir, 'master'));
  const png = (size) => compact.get(size) ?? master.get(size);

  const outputs = {
    '32x32.png': png(32),
    '128x128.png': png(128),
    '128x128@2x.png': png(256),
    'icon.ico': ico([16, 24, 32, 48, 64, 256].map((size) => [size, png(size)])),
    'icon.icns': icns([
      ['icp4', png(16)],
      ['icp5', png(32)],
      ['ic11', png(32)],
      ['icp6', png(64)],
      ['ic12', png(64)],
      ['ic07', png(128)],
      ['ic08', png(256)],
      ['ic13', png(256)],
      ['ic09', png(512)],
      ['ic14', png(512)],
      ['ic10', png(1024)],
    ]),
  };
  for (const [name, contents] of Object.entries(outputs)) {
    fs.writeFileSync(path.join(iconsDir, name), contents);
  }
  console.log(
    `Wrote ${Object.keys(outputs).length} bundle icons to ${path.relative(root, iconsDir)}.`,
  );
} finally {
  fs.rmSync(workDir, { recursive: true, force: true });
}
