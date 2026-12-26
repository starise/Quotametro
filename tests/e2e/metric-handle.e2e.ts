import type { Page } from '@playwright/test';
import { expect, openApp, test } from './support';

const firstMetrics = (page: Page) =>
  page
    .getByRole('group', { name: / options$/ })
    .evaluateAll((rows) => rows.slice(0, 2).map((row) => row.getAttribute('aria-label')));

async function drag(page: Page, from: { x: number; y: number }, y: number) {
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x, y, { steps: 6 });
  await page.mouse.up();
}

test('keeps the metric handle hidden until hover or keyboard focus', async ({ page }) => {
  await openApp(page);
  const row = page.locator('.metric-context-target').first();
  const handle = row.locator('.metric-reorder-handle');
  await expect(handle).toHaveCSS('opacity', '0');
  await expect(handle).toHaveCSS('width', '18px');
  await expect(handle).toHaveCSS('height', '24px');

  await row.hover();
  await expect(handle).toHaveCSS('opacity', '0.82');
  await page.mouse.move(0, 0);
  await expect(handle).toHaveCSS('opacity', '0');

  await page.keyboard.press('Tab');
  await handle.focus();
  await expect(handle).toHaveCSS('opacity', '1');
});

test('drags a metric with the mouse only from its handle', async ({ page }) => {
  await openApp(page);
  const row = page.getByRole('group', { name: 'Session options' }).first();
  const handle = row.getByRole('button', { name: 'Move Session' });
  const weekly = await page.getByRole('group', { name: 'Weekly options' }).first().boundingBox();
  const title = await row.getByText('Session', { exact: true }).boundingBox();
  const grip = await handle.boundingBox();
  if (!weekly || !title || !grip) throw new Error('The metric rows are not visible.');
  const below = weekly.y + weekly.height - 5;

  await expect(row).toHaveCSS('cursor', 'default');
  await expect(handle).toHaveCSS('cursor', 'grab');
  await drag(page, { x: title.x + 5, y: title.y + 5 }, below);
  expect(await firstMetrics(page)).toEqual(['Session options', 'Weekly options']);

  await drag(page, { x: grip.x + 9, y: grip.y + 12 }, below);
  await expect.poll(() => firstMetrics(page)).toEqual(['Weekly options', 'Session options']);
});

test('shows the arrow and starts no drag in the Usage Trend popup', async ({ page }) => {
  await openApp(page);
  const chart = page.getByRole('group', { name: 'Usage trend chart details' });
  await expect(chart).toHaveCSS('cursor', 'default');
  await chart.hover();
  const bars = chart.locator('.trend-detail__bars');
  await expect(bars.locator('i').last()).toHaveCSS('cursor', 'default');

  const box = await bars.boundingBox();
  if (!box) throw new Error('The Usage Trend popup is not visible.');
  await page.mouse.move(box.x + box.width - 5, box.y + box.height - 5);
  await page.mouse.down();
  await page.mouse.move(box.x + 20, box.y - 60, { steps: 6 });
  await expect(page.locator('.pointer-reorder-lift')).toHaveCount(0);
  await page.mouse.up();
  expect(await firstMetrics(page)).toEqual(['Session options', 'Weekly options']);
});

test.describe('on a touch screen', () => {
  test.use({ hasTouch: true, isMobile: true });

  test('shows a full-height metric handle that covers nothing else', async ({ page }) => {
    await openApp(page);
    const handles = page.locator('.metric-reorder-handle');
    await expect(handles.first()).toHaveCSS('opacity', '0.72');

    const rows = await handles.evaluateAll((elements) =>
      elements.map((element) => {
        const handle = element.getBoundingClientRect();
        const row = element.parentElement as HTMLElement;
        const controls = [...row.querySelectorAll('button')].filter((item) => item !== element);
        return {
          width: handle.width,
          heightGap: Math.round(row.getBoundingClientRect().height - handle.height),
          covered: controls.filter((item) => item.getBoundingClientRect().left < handle.right)
            .length,
          controls: controls.length,
        };
      }),
    );
    expect(rows.some((row) => row.controls > 0)).toBe(true);
    for (const row of rows) {
      expect(row).toMatchObject({ width: 22, heightGap: 0, covered: 0 });
    }
  });

  test('reorders with a vertical drag from the outer edge of the handle', async ({ page }) => {
    await openApp(page);
    expect(await firstMetrics(page)).toEqual(['Session options', 'Weekly options']);

    const box = (name: string) =>
      page
        .getByRole('button', { name })
        .first()
        .evaluate((element) => element.getBoundingClientRect().toJSON() as DOMRect);
    const from = await box('Move Session');
    const to = await box('Move Weekly');
    const x = from.left + 2;
    const touch = await page.context().newCDPSession(page);
    const send = (type: 'touchStart' | 'touchMove' | 'touchEnd', y?: number) =>
      touch.send('Input.dispatchTouchEvent', {
        type,
        touchPoints: y === undefined ? [] : [{ x, y }],
      });
    await send('touchStart', from.top + 10);
    await send('touchMove', from.top + 20);
    await send('touchMove', to.bottom - 5);
    await send('touchEnd');

    await expect.poll(() => firstMetrics(page)).toEqual(['Weekly options', 'Session options']);
  });
});
