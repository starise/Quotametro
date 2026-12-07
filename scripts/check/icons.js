import fs from 'node:fs';
import path from 'node:path';
import { DEFAULT_OUTPUT_DIR, generateIcons } from '../build-icons.js';

const expected = generateIcons();
const committed = fs
  .readdirSync(DEFAULT_OUTPUT_DIR)
  .filter((name) => name.endsWith('.svg'))
  .sort();
const problems = [];

for (const [name, contents] of expected) {
  const file = path.join(DEFAULT_OUTPUT_DIR, name);
  if (!fs.existsSync(file)) {
    problems.push(`${name} is missing`);
  } else if (fs.readFileSync(file, 'utf8') !== contents) {
    problems.push(`${name} differs from the generator output`);
  }
}
for (const name of committed) {
  if (!expected.has(name)) {
    problems.push(`${name} is not produced by the generator`);
  }
}

// The tray renderer reads these element ids from the tray SVG.
const trayIds = ['track', 'fill', 'q-tail'];
for (let index = 0; index < 4; index++) {
  trayIds.push(`track-segment-${index}`, `fill-segment-${index}`);
}
for (const [name, contents] of expected) {
  if (!name.startsWith('quotametro-tray-')) continue;
  for (const id of trayIds) {
    if (!contents.includes(` id="${id}"`)) {
      problems.push(`${name} lacks the element id ${id}`);
    }
  }
}

if (problems.length > 0) {
  throw new Error(
    `Icon drift in assets/brand. Run pnpm icons and commit the result.\n- ${problems.join('\n- ')}`,
  );
}

console.log(`Quotametro icons match the generator (${expected.size} SVGs).`);
