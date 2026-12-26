import { expect, openApp, test } from './support';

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
    const labels = () =>
      page
        .getByRole('group', { name: / options$/ })
        .evaluateAll((rows) => rows.slice(0, 2).map((row) => row.getAttribute('aria-label')));
    expect(await labels()).toEqual(['Session options', 'Weekly options']);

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

    await expect.poll(labels).toEqual(['Weekly options', 'Session options']);
  });
});
