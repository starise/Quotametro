import { expect, openApp, test } from './support';

// Computed styles: compact rules in the shared layer once lost to component rules and did nothing.
test('tightens headers and rows in compact density', async ({ page }) => {
  await openApp(page);
  await page.getByLabel('Open options').click();
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByRole('combobox', { name: 'Density' }).click();
  await page.getByRole('option', { name: 'Compact' }).click();

  const setting = page.locator('.setting-row').first();
  await expect(setting).toHaveCSS('min-height', '32px');
  await expect(setting).toHaveCSS('padding-top', '6px');
  await expect(setting).toHaveCSS('font-size', '12px');
  await expect(page.locator('.settings-section').first()).toHaveCSS('margin-bottom', '8px');

  await page.getByRole('button', { name: 'Customize' }).click();
  const provider = page.locator('.provider-list-row').first();
  await expect(provider).toHaveCSS('padding-top', '6px');
  await expect(provider.locator('b')).toHaveCSS('font-size', '13px');
  await expect(provider.locator('small')).toHaveCSS('font-size', '10px');

  await page.getByRole('button', { name: 'Customize claude' }).click();
  const metric = page.locator('.customize-metric-row').first();
  await expect(metric).toHaveCSS('min-height', '32px');
  await expect(metric).toHaveCSS('padding-top', '6px');
  await expect(metric.locator('.customize-metric-name')).toHaveCSS('font-size', '12px');

  await page.getByRole('button', { name: 'Back' }).click();
  await page.getByRole('button', { name: 'Back' }).click();
  await expect(page.locator('.provider-header').first()).toHaveCSS('margin-bottom', '2px');
  await expect(page.locator('.total-card__header')).toHaveCSS('margin-bottom', '2px');
});
