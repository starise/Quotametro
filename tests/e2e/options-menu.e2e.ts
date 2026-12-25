import { expect, openApp, test } from './support';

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
