// Records the README demo GIF: the panel in light and dark themes, side by side, driven through
// a short storyboard with the fixed data in scripts/demo/bootstrap.ts.
// Usage: pnpm demo:gif [OUTPUT]  (default: assets/quotametro-demo.gif)
// Needs Chromium for Playwright (`pnpm exec playwright install --only-shell chromium`) and ffmpeg.
import { spawnSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { chromium } from '@playwright/test';
import { createServer } from 'vite';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const output = path.resolve(process.argv[2] ?? path.join(root, 'assets/quotametro-demo.gif'));
const port = 1431;
const url = `http://127.0.0.1:${port}/scripts/demo/index.html`;
const now = new Date('2026-12-02T15:00:00Z');
const viewport = { width: 320, height: 560 };
const scale = 1.5;

if (spawnSync('ffmpeg', ['-version']).status !== 0) {
  throw new Error('ffmpeg is required on PATH.');
}

const server = await createServer({
  root,
  configFile: path.join(root, 'vite.e2e.config.ts'),
  logLevel: 'error',
  server: { host: '127.0.0.1', port, strictPort: true },
});
await server.listen();
const browser = await chromium.launch();
const frames = fs.mkdtempSync(path.join(os.tmpdir(), 'quotametro-demo-'));

try {
  const pages = await Promise.all(
    ['light', 'dark'].map(async (colorScheme) => {
      const page = await browser.newPage({
        viewport,
        deviceScaleFactor: scale,
        colorScheme,
        reducedMotion: 'reduce',
      });
      page.on('pageerror', (error) => {
        throw error;
      });
      await page.clock.setFixedTime(now);
      await page.goto(url);
      await page.getByRole('region', { name: 'Total Spend' }).waitFor();
      return page;
    }),
  );

  const lists = { light: [], dark: [] };
  let index = 0;
  // Captures both themes at the current state and holds the frame for `seconds`.
  async function hold(seconds) {
    await Promise.all(pages.map((page) => page.waitForTimeout(150)));
    for (const [theme, page] of [
      ['light', pages[0]],
      ['dark', pages[1]],
    ]) {
      const file = path.join(frames, `${theme}-${String(index).padStart(3, '0')}.png`);
      await page.screenshot({ path: file });
      lists[theme].push(`file '${file.replaceAll('\\', '/')}'`, `duration ${seconds}`);
    }
    index += 1;
  }
  const each = (action) => Promise.all(pages.map(action));
  const period = (name) => (page) =>
    page.getByRole('group', { name: 'Total Spend period' }).getByRole('button', { name }).click();
  const claude = (page) => page.getByRole('region', { name: 'Claude usage' });

  await hold(1.6);
  for (let step = 0; step < 2; step += 1) {
    await each((page) => page.evaluate(() => window.__QUOTAMETRO_DEMO__?.tick()));
    await hold(0.7);
  }
  await each(period('Yesterday'));
  await hold(1.3);
  await each(period('30 Days'));
  await hold(1.8);
  await each((page) => claude(page).getByRole('button', { name: 'Show more' }).click());
  await each((page) =>
    claude(page).getByRole('button', { name: 'Show less' }).scrollIntoViewIfNeeded(),
  );
  await hold(2);
  await each((page) =>
    claude(page).getByRole('group', { name: 'Usage trend chart details' }).hover(),
  );
  // The chart opens its detail after a short hover delay.
  await each((page) => page.waitForTimeout(600));
  await hold(2.4);
  // The GIF then loops back to the first frame, which reads as the panel resetting.

  for (const theme of ['light', 'dark']) {
    // The concat demuxer drops the last duration unless the final file is repeated.
    lists[theme].push(lists[theme].at(-2));
    fs.writeFileSync(path.join(frames, `${theme}.txt`), `${lists[theme].join('\n')}\n`);
  }

  const result = spawnSync(
    'ffmpeg',
    [
      '-y',
      '-loglevel',
      'error',
      ...['-f', 'concat', '-safe', '0', '-i', path.join(frames, 'light.txt')],
      ...['-f', 'concat', '-safe', '0', '-i', path.join(frames, 'dark.txt')],
      '-filter_complex',
      '[0][1]hstack,split[a][b];[a]palettegen=stats_mode=full[p];[b][p]paletteuse=dither=none:diff_mode=rectangle',
      '-fps_mode',
      'vfr',
      '-loop',
      '0',
      output,
    ],
    { stdio: 'inherit' },
  );
  if (result.status !== 0) throw new Error('ffmpeg could not encode the GIF.');
  console.log(
    `Wrote ${path.relative(root, output)} (${Math.round(fs.statSync(output).size / 1024)} KB)`,
  );
} finally {
  await browser.close();
  await server.close();
  fs.rmSync(frames, { recursive: true, force: true });
}
