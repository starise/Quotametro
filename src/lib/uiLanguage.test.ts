import { describe, expect, it } from 'vitest';
import sharedComponentCss from '../styles/components.css?raw';
import layoutCss from '../styles/layout.css?raw';
import tokensCss from '../styles/tokens.css?raw';
import pacing from './pacing.ts?raw';
import quotaMetric from './QuotaMetric.svelte?raw';
import resetCreditsDetail from './ResetCreditsDetail.svelte?raw';
import shareCard from './shareCard.ts?raw';
import { coLocatedComponentCss } from './uiStyleSources';
import valueMetric from './ValueMetric.svelte?raw';

const css = `${tokensCss}\n${layoutCss}\n${sharedComponentCss}\n${coLocatedComponentCss}`;

type Appearance = 'light' | 'dark';

interface ThemeBlock {
  name: string;
  appearance: Appearance;
  tokens: string;
}

// A dark block lists only what differs from the base block, so its own values are found first.
// The explicit light theme is the base block: the system dark block excludes it by selector.
const base = tokenBlock(/@layer tokens\s*{\s*:root\s*{/);
const systemDark = tokenBlock(
  /@media \(prefers-color-scheme: dark\)\s*{\s*:root:not\(\[data-theme='light'\]\)\s*{/,
);
const explicitDark = tokenBlock(/:root\[data-theme='dark'\]\s*{/);

const themeBlocks: ThemeBlock[] = [
  { name: 'light', appearance: 'light', tokens: base },
  { name: 'dark', appearance: 'dark', tokens: `${systemDark}${base}` },
  { name: 'explicit dark', appearance: 'dark', tokens: `${explicitDark}${base}` },
];

function tokenBlock(opening: RegExp): string {
  const match = opening.exec(tokensCss);
  if (!match) throw new Error(`Missing token block ${opening}`);
  const start = match.index + match[0].length;
  return tokensCss.slice(start, tokensCss.indexOf('}', start));
}

function token(block: string, name: string): string {
  const match = new RegExp(`(?:^|\\s)${name}:\\s*([^;]+);`).exec(block);
  if (!match) throw new Error(`Missing ${name}`);
  return match[1].trim();
}

function rgb(hex: string): number[] {
  const digits = /^#([0-9a-f]{6})$/i.exec(hex)?.[1];
  if (!digits) throw new Error(`Expected a hex colour, got ${hex}`);
  return [0, 2, 4].map((offset) => Number.parseInt(digits.slice(offset, offset + 2), 16));
}

function luminance(color: number[]): number {
  const [red, green, blue] = color.map((channel) => {
    const value = channel / 255;
    return value <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

function contrast(foreground: number[], background: number[]): number {
  const [lighter, darker] = [luminance(foreground), luminance(background)].sort((a, b) => b - a);
  return (lighter + 0.05) / (darker + 0.05);
}

/** Mirrors `color-mix(in srgb, <color> <percent>%, <base>)`. */
function mix(color: number[], percent: number, base: number[]): number[] {
  return color.map((channel, index) => (channel * percent + base[index] * (100 - percent)) / 100);
}

describe('Quotametro colour contract', () => {
  it('keeps the system dark and explicit dark palettes identical', () => {
    const declarations = (block: string) =>
      block
        .split(';')
        .map((line) => line.trim())
        .filter(Boolean);
    expect(declarations(explicitDark)).toEqual(declarations(systemDark));
  });

  it.each(themeBlocks.filter(({ appearance }) => appearance === 'light'))(
    'draws brand text in a darker teal that reaches AA contrast in the $name theme',
    (theme) => {
      const accentText = token(theme.tokens, '--accent-text');
      const tray = rgb(token(theme.tokens, '--tray'));
      const card = mix(rgb(token(theme.tokens, '--text')), 5, tray);
      expect(contrast(rgb(accentText), tray)).toBeGreaterThanOrEqual(4.5);
      expect(contrast(rgb(accentText), card)).toBeGreaterThanOrEqual(4.5);
    },
  );

  it.each(themeBlocks)('keeps notice text readable on its tint in the $name theme', (theme) => {
    for (const tone of ['warning', 'error']) {
      const text = rgb(token(theme.tokens, `--${tone}`));
      const background = rgb(token(theme.tokens, `--${tone}-bg`));
      expect(contrast(text, background)).toBeGreaterThanOrEqual(4.5);
    }
  });

  it.each(themeBlocks)(
    'keeps notice colours distinct from the meter colours in the $name theme',
    (theme) => {
      const meterColours = ['healthy', 'caution', 'critical'].map((status) =>
        token(theme.tokens, `--meter-${status}`),
      );
      expect(meterColours).not.toContain(token(theme.tokens, '--warning'));
      expect(meterColours).not.toContain(token(theme.tokens, '--error'));
    },
  );

  it('names no Quota status or meter token "warning"', () => {
    expect(css).not.toMatch(/--meter-warning|--meter-fill|meter--warning/);
    for (const meterCode of [pacing, shareCard, valueMetric, resetCreditsDetail]) {
      expect(meterCode).toContain("'caution'");
      expect(meterCode).not.toContain("'warning'");
    }
    expect(quotaMetric).not.toContain("'warning'");
  });
});
