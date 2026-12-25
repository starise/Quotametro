import { expect, openApp, test } from './support';

// The light theme's status colours, as text and as the 12% (neutral: 8%) tint behind it.
const tones = {
  neutral: ['rgb(114, 114, 120)', 'color(srgb 0.0901961 0.0901961 0.0980392 / 0.08)'],
  positive: ['rgb(0, 122, 116)', 'color(srgb 0 0.588235 0.560784 / 0.12)'],
  warning: ['rgb(175, 133, 0)', 'color(srgb 0.686275 0.521569 0 / 0.12)'],
  danger: ['rgb(228, 84, 75)', 'color(srgb 0.894118 0.329412 0.294118 / 0.12)'],
};

// Computed styles: the pill once lost them to a later global rule while keeping its class.
test('shows dashboard status pills with their shape and status colours', async ({ page }) => {
  await openApp(page);

  for (const [tone, [color, background]] of Object.entries(tones)) {
    const pill = page.getByText(`${tone} pill`, { exact: true });
    await expect(pill).toHaveCSS('padding', '2px 7px');
    await expect(pill).toHaveCSS('border-radius', '999px');
    await expect(pill).toHaveCSS('font-weight', '600');
    await expect(pill).toHaveCSS('color', color);
    await expect(pill).toHaveCSS('background-color', background);
  }
});
