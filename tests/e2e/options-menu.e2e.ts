import { expect, openApp, type Page, test } from './support';

// The light theme's --button-hover.
const hover = 'color(srgb 0.0901961 0.0901961 0.0980392 / 0.08)';

// Computed styles: the Share row's hover background once lost to a later component rule.
test('highlights every options menu row under the pointer', async ({ page }) => {
  await openApp(page);
  await page.getByLabel('Open options').click();
  const menu = page.getByRole('menu', { name: 'Options menu' });
  const rows = menu.locator('.menu-item, .share-menu > summary');
  await expect(rows).toHaveCount(6);

  for (const row of await rows.all()) {
    await expect(row).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)');
    await row.hover();
    await expect(row).toHaveCSS('background-color', hover);
  }

  await menu.getByText('Share Screenshot').click();
  const provider = menu.getByRole('button', { name: 'Claude' });
  await provider.hover();
  await expect(provider).toHaveCSS('background-color', hover);
});

const exits: [string, (page: Page) => Promise<void>][] = [
  ['a click outside', (page) => page.mouse.click(200, 5)],
  ['Escape', (page) => page.keyboard.press('Escape')],
  ['the Options button', (page) => page.getByLabel('Open options').click()],
];

for (const [name, leave] of exits) {
  test(`reopens with Share Screenshot at rest after ${name}`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: 'no-preference' });
    await openApp(page);
    const options = page.locator('.options-menu');
    const share = page.locator('.share-menu');
    const arrow = share.locator('.share-menu__direction .symbol-icon');

    await page.getByLabel('Open options').click();
    await share.getByText('Share Screenshot').click();
    await expect(arrow).toHaveCSS('transform', 'matrix(1, 0, 0, 1, -2, 0)');
    await leave(page);
    await expect(options).not.toHaveAttribute('open');
    await expect(share).not.toHaveAttribute('open');

    // Read in the same task as the reopening: a replayed transition would still be at its start.
    const transform = await options.evaluate((menu: HTMLDetailsElement) => {
      menu.open = true;
      const icon = menu.querySelector('.share-menu__direction .symbol-icon');
      return icon && getComputedStyle(icon).transform;
    });
    expect(transform).toBe('none');
  });
}
