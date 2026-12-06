// Generates the Quotametro mark and tray SVGs from shared parameters.
// Node port of assets/brand/reference/quotametro-build-icons.py: the geometry,
// number formatting and document layout match the reference path for path.
// Usage: node scripts/build-icons.js [OUTPUT_DIR]  (default: assets/brand)
// pnpm icons runs this with the default directory, then derives the bundle icons.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

export const TEAL = '#00968F';
export const DARK = '#17191E';
export const LIGHT = '#F5F6F8';
const TRACK_GREY = '#8E8E93';

const R = 100.0;
const r = 60.0;
const PROFILES = {
  master: [9.0, [-66.0, -37.0, -8.0]],
  compact: [10.5, [-66.0, -37.0, -8.0]],
  micro: [13.0, [-67.0, -37.0, -7.0]],
};
const TAIL_ANGLE = 50.0;
const TAIL_WIDTH = 35.0;
const TAIL_TOP = 29.0;
const TAIL_BOTTOM = 100.0;
const TAIL_X = 2.0;
const S = 1.1;
const CX = 117.0;
const CY = 120.0;

// CPython's math.radians and math.degrees multiply by these constants.
const DEG_TO_RAD = Math.PI / 180.0;
const RAD_TO_DEG = 180.0 / Math.PI;
const radians = (x) => x * DEG_TO_RAD;
const degrees = (x) => x * RAD_TO_DEG;

const A = radians(TAIL_ANGLE);
const DL = TAIL_X * Math.sin(A) - TAIL_TOP * Math.cos(A);
const DR = DL + TAIL_WIDTH;

// Python's f'{x:.4f}'.rstrip('0').rstrip('.') or '0': exact round half to even.
function fmt(x) {
  const negative = x < 0 || Object.is(x, -0);
  const [whole, fraction] = Math.abs(x).toFixed(60).split('.');
  let digits = whole + fraction.slice(0, 4);
  const rest = fraction.slice(4);
  const half = rest[0] > '5' || (rest[0] === '5' && /[1-9]/.test(rest.slice(1)));
  const tie = rest[0] === '5' && !/[1-9]/.test(rest.slice(1));
  if (half || (tie && Number(digits.at(-1)) % 2 === 1)) {
    digits = (BigInt(digits) + 1n).toString().padStart(digits.length, '0');
  }
  const fixed = `${negative ? '-' : ''}${digits.slice(0, -4)}.${digits.slice(-4)}`;
  return fixed.replace(/0+$/, '').replace(/\.$/, '') || '0';
}

const xy = (p) => `${fmt(CX + S * p[0])} ${fmt(CY + S * p[1])}`;
function point(radius, angle) {
  const t = radians(angle);
  return [radius * Math.cos(t), radius * Math.sin(t)];
}
const M = (p) => `M${xy(p)}`;
const L = (p) => `L${xy(p)}`;

// Cubic Bezier arcs, <= 90 degrees each, no SVG arc commands.
function arc(radius, a, b) {
  const n = Math.ceil(Math.abs(b - a) / 90);
  const step = (b - a) / n;
  const result = [];
  for (let i = 0; i < n; i++) {
    const u = radians(a + i * step);
    const v = radians(a + (i + 1) * step);
    const k = (4 / 3) * Math.tan((v - u) / 4);
    const p = [radius * Math.cos(u), radius * Math.sin(u)];
    const q = [radius * Math.cos(v), radius * Math.sin(v)];
    const c1 = [p[0] - k * p[1], p[1] + k * p[0]];
    const c2 = [q[0] + k * q[1], q[1] - k * q[0]];
    result.push(`C${xy(c1)} ${xy(c2)} ${xy(q)}`);
  }
  return result.join(' ');
}

const edge = (rad, d) => TAIL_ANGLE - degrees(Math.asin(d / rad));
const tailAt = (y, d) => [(d + y * Math.cos(A)) / Math.sin(A), y];
const [TL, TR, BR, BL] = [
  [TAIL_TOP, DL],
  [TAIL_TOP, DR],
  [TAIL_BOTTOM, DR],
  [TAIL_BOTTOM, DL],
].map(([y, d]) => tailAt(y, d));
const TAIL = [M(TL), L(TR), L(BR), L(BL), 'Z'].join(' ');

function geometry(profile) {
  const [gap, cuts] = PROFILES[profile];
  const cut = (rad, center, side) => center + side * degrees(Math.asin(gap / (2 * rad)));

  function mainRing(d) {
    const a = edge(R, d);
    const b = cut(R, cuts[0], -1) + 360;
    const c = cut(r, cuts[0], -1) + 360;
    const e = edge(r, d);
    return [M(point(R, a)), arc(R, a, b), L(point(r, c)), arc(r, c, e), 'Z'].join(' ');
  }

  function mainUnion() {
    const a = edge(R, DL);
    const b = cut(R, cuts[0], -1) + 360;
    const c = cut(r, cuts[0], -1) + 360;
    const e = edge(r, DL);
    return [
      M(point(R, a)),
      arc(R, a, b),
      L(point(r, c)),
      arc(r, c, e),
      L(TL),
      L(TR),
      L(BR),
      L(BL),
      'Z',
    ].join(' ');
  }

  function tick(i) {
    const a = cut(R, cuts[i], 1);
    const c = cut(r, cuts[i], 1);
    let b;
    let e;
    if (i + 1 < cuts.length) {
      b = cut(R, cuts[i + 1], -1);
      e = cut(r, cuts[i + 1], -1);
    } else {
      b = edge(R, DR + gap);
      e = edge(r, DR + gap);
    }
    return [M(point(R, a)), arc(R, a, b), L(point(r, e)), arc(r, e, c), 'Z'].join(' ');
  }

  const ticks = [0, 1, 2].map(tick);
  // Extend the ring under the tail to prevent a background seam in compositing.
  return { track: [mainRing(DR - 1), ...ticks], mark: [mainUnion(), ...ticks] };
}

const pathElement = (d, id, fill) =>
  `<path${id ? ` id="${id}"` : ''}${fill ? ` fill="${fill}"` : ''} d="${d}"/>`;
const doc = (body) =>
  `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 240 240" width="240" height="240">\n${body}\n</svg>\n`;
const indented = (indent, paths, prefix) =>
  paths.map((d, i) => indent + pathElement(d, `${prefix}-${i}`)).join('\n');

function markSvg(shapes, color) {
  return doc(
    `  <g id="quotametro-mark" fill="${color}">\n${indented('    ', shapes.mark, 'mark')}\n  </g>`,
  );
}

function traySvg(shapes) {
  return doc(
    '  <g id="quotametro-tray">\n' +
      `    <g id="track" fill="${TRACK_GREY}" fill-opacity="0.588235">\n` +
      `${indented('      ', shapes.track, 'track-segment')}\n` +
      '    </g>\n' +
      `    <g id="fill" fill="${TEAL}">\n` +
      `${indented('      ', shapes.track, 'fill-segment')}\n` +
      '    </g>\n' +
      `    ${pathElement(TAIL, 'q-tail', TEAL)}\n` +
      '  </g>',
  );
}

const VARIANTS = [
  ['quotametro-mark', DARK],
  ['quotametro-mark-light', LIGHT],
  ['quotametro-mark-teal', TEAL],
];

/** Returns every generated SVG as a map from file name to file contents. */
export function generateIcons() {
  const files = new Map();
  for (const profile of Object.keys(PROFILES)) {
    const shapes = geometry(profile);
    const suffix = profile === 'master' ? '' : `-${profile}`;
    for (const [name, color] of VARIANTS) {
      files.set(`${name}${suffix}.svg`, markSvg(shapes, color));
    }
    files.set(`quotametro-tray-${profile}.svg`, traySvg(shapes));
  }
  return files;
}

export const DEFAULT_OUTPUT_DIR = fileURLToPath(new URL('../assets/brand/', import.meta.url));

if (process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const outputDir = path.resolve(process.argv[2] ?? DEFAULT_OUTPUT_DIR);
  fs.mkdirSync(outputDir, { recursive: true });
  const files = generateIcons();
  for (const [name, contents] of files) {
    fs.writeFileSync(path.join(outputDir, name), contents);
  }
  console.log(
    `Wrote ${files.size} icon SVGs to ${path.relative(process.cwd(), outputDir) || '.'}.`,
  );
}
