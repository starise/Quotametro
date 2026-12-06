import { describe, expect, it } from 'vitest';
import sharedComponentCss from '../styles/components.css?raw';
import layoutCss from '../styles/layout.css?raw';
import tokensCss from '../styles/tokens.css?raw';
import customizeDetail from './CustomizeProviderDetail.svelte?raw';
import customizeList from './CustomizeProviderList.svelte?raw';
import dashboard from './Dashboard.svelte?raw';
import providerNameSection from './ProviderNameSection.svelte?raw';
import quotaMetric from './QuotaMetric.svelte?raw';
import resetCreditsDetail from './ResetCreditsDetail.svelte?raw';
import settings from './SettingsScreen.svelte?raw';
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

const themeBlocks: ThemeBlock[] = [
  { name: 'light', appearance: 'light', tokens: tokenBlock(/@layer tokens\s*{\s*:root\s*{/) },
  {
    name: 'dark',
    appearance: 'dark',
    tokens: tokenBlock(/@media \(prefers-color-scheme: dark\)\s*{\s*:root\s*{/),
  },
  {
    name: 'explicit light',
    appearance: 'light',
    tokens: tokenBlock(/:root\[data-theme='light'\]\s*{/),
  },
  {
    name: 'explicit dark',
    appearance: 'dark',
    tokens: tokenBlock(/:root\[data-theme='dark'\]\s*{/),
  },
];

const quotaStatusPalette: Record<Appearance, Record<string, string>> = {
  light: {
    '--meter-healthy': '#00968f',
    '--meter-caution': '#af8500',
    '--meter-critical': '#e4544b',
  },
  dark: {
    '--meter-healthy': '#00968f',
    '--meter-caution': '#c09313',
    '--meter-critical': '#e4544b',
  },
};

const providerPalette: Record<Appearance, Record<string, string>> = {
  light: {
    '--provider': '#10a37f',
    '--provider-cursor': '#13120a',
    '--provider-grok': '#8e8e93',
    '--provider-opencode': '#6e6e73',
    '--provider-zai': '#2d2d2d',
  },
  dark: {
    '--provider': '#19c39a',
    '--provider-cursor': '#f5f5f7',
    '--provider-grok': '#98989d',
    '--provider-opencode': '#aeaeb2',
    '--provider-zai': '#d1d1d6',
  },
};

const appearanceIndependentProviderPalette: Record<string, string> = {
  '--provider-codex': '#10a37f',
  '--provider-claude': '#de7356',
  '--provider-antigravity': '#4285f4',
  '--provider-copilot': '#a855f7',
  '--provider-openrouter': '#6467f2',
};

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

describe('native UI language contract', () => {
  it('uses the platform system font and reference type sizes', () => {
    expect(css).toMatch(/font-family:\s*system-ui,/);
    expect(css).not.toMatch(/font-family:\s*Inter/);
    expect(css).toMatch(/\.provider-header h1\s*{[^}]*font-size: 14px;[^}]*font-weight: 600;/s);
    expect(css).toMatch(/\.provider-list-main b\s*{[^}]*font-size: 14px;[^}]*font-weight: 600;/s);
    expect(css).toMatch(/\.setting-row\s*{[^}]*font-size: 13px;/s);
  });

  it('keeps the critical flame colored while its warning copy stays secondary', () => {
    expect(css).not.toMatch(/\.metric__heading span\s*{/);
    expect(css).toMatch(
      /\.metric__heading \.pace-warning__icon\s*{[^}]*color: var\(--meter-critical\);/s,
    );
    expect(css).toMatch(/\.metric__heading \.pace-warning\s*{[^}]*color: var\(--secondary\);/s);
  });

  it('keeps spend providers visually distinct in both appearances', () => {
    for (const provider of ['claude', 'codex', 'cursor', 'grok', 'opencode', 'openrouter']) {
      expect(tokensCss).toContain(`--provider-${provider}:`);
    }
    expect(tokensCss).toMatch(
      /@media \(prefers-color-scheme: dark\)[\s\S]*--provider-cursor: #f5f5f7;[\s\S]*--provider-opencode: #aeaeb2;/,
    );
    expect(tokensCss).toMatch(
      /:root\[data-theme='dark'\][\s\S]*--provider-cursor: #f5f5f7;[\s\S]*--provider-opencode: #aeaeb2;/,
    );
  });

  it('keeps Customize concise and free of duplicate status and count copy', () => {
    expect(customizeList).toContain('Notifications, appearance and more');
    expect(customizeList).toContain('{provider.metrics.length} metrics');
    expect(customizeList).not.toContain('Detected locally');
    expect(customizeList).not.toContain('screen-intro');
    expect(customizeList).not.toContain('pinned\n');
    expect(customizeDetail).toContain('Drag metrics here');
    expect(customizeDetail).toContain('Starred for menu bar');
    expect(customizeDetail).toContain('Removed from menu bar');
    expect(customizeDetail).toContain('Up to 2 stars per provider');
    expect(customizeDetail).not.toContain('provider-toggle-row');
    expect(customizeDetail).not.toContain('section-divider');
    expect(customizeDetail).not.toContain('of 2 pinned');
  });

  it('uses the shared Settings labels and single-line control rows', () => {
    for (const label of [
      'General',
      'Show Total Spend',
      'Launch at Login',
      'Global Shortcut',
      'Icon Style',
      'Appearance',
      'Window Mode',
      'Usage Display',
      'Notifications',
      'Advanced',
      'Updates',
      'Check for Updates Automatically',
      'Check for Updates…',
    ]) {
      expect(settings).toContain(label);
    }
    expect(settings).toContain("{ value: 'system', label: 'Auto' }");
    expect(settings).toContain("{ value: 'twelveHour', label: '12-hour' }");
    expect(settings).toContain("{ value: 'twentyFourHour', label: '24-hour' }");
    expect(settings).not.toContain('<h2>Startup</h2>');
    expect(settings).not.toContain('Automatic Checks');
    expect(settings).not.toContain('Combined cost and token summary.');
    expect(settings).not.toContain('Show projections even when usage is healthy.');
    expect(settings).not.toContain('>×</button');
  });

  it('keeps dashboard onboarding, empty state, and menus on the shared wording', () => {
    expect(dashboard).toContain('Welcome to Quotametro');
    expect(dashboard).toContain('Open Customize');
    expect(dashboard).toContain('Turn on Customize to choose what to show.');
    expect(dashboard).toContain('Customize…');
    expect(dashboard).toContain('Refresh {providerDisplayName(menuProvider.id)}');
    expect(dashboard).not.toContain('Providers Detected');
    expect(dashboard).not.toContain('Starter Provider');
    expect(dashboard).not.toContain("Expand'} On Demand");
    expect(dashboard).not.toContain('>×</button');
  });

  it('keeps interactive highlights in the component layer that owns their base style', () => {
    expect(providerNameSection).toMatch(
      /\.provider-name-card:focus-within\s*{[^}]*box-shadow: inset 0 0 0 2px/s,
    );
    expect(providerNameSection).toMatch(/input\s*{[^}]*display: block;/s);
    expect(dashboard).toMatch(
      /\.context-menu button:not\(:disabled\):hover,[\s\S]*background: var\(--button-hover\);/,
    );
    expect(sharedComponentCss).not.toContain('.context-menu button:hover');
  });
});

describe('Quotametro colour contract', () => {
  it('finds the token blocks for both appearances and their explicit overrides', () => {
    expect(themeBlocks.map(({ name }) => name)).toEqual([
      'light',
      'dark',
      'explicit light',
      'explicit dark',
    ]);
  });

  it.each(themeBlocks)('uses the palette for each Quota status in the $name theme', (theme) => {
    for (const [name, value] of Object.entries(quotaStatusPalette[theme.appearance])) {
      expect(token(theme.tokens, name)).toBe(value);
    }
  });

  it.each(themeBlocks)('uses Quotametro Teal as the brand accent in the $name theme', (theme) => {
    expect(token(theme.tokens, '--accent')).toBe('#00968f');
  });

  it.each(themeBlocks.filter(({ appearance }) => appearance === 'light'))(
    'draws brand text in a darker teal that reaches AA contrast in the $name theme',
    (theme) => {
      const accentText = token(theme.tokens, '--accent-text');
      const tray = rgb(token(theme.tokens, '--tray'));
      const card = mix(rgb(token(theme.tokens, '--text')), 5, tray);
      expect(accentText).toBe('#007a74');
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

  it('keeps notice colours distinct from the meter colours', () => {
    for (const theme of themeBlocks) {
      const meterColours = Object.values(quotaStatusPalette[theme.appearance]);
      expect(meterColours).not.toContain(token(theme.tokens, '--warning'));
      expect(meterColours).not.toContain(token(theme.tokens, '--error'));
    }
  });

  it.each(themeBlocks)('keeps provider brand colours unchanged in the $name theme', (theme) => {
    for (const [name, value] of Object.entries(providerPalette[theme.appearance])) {
      expect(token(theme.tokens, name)).toBe(value);
    }
  });

  it('keeps provider brand colours shared by both appearances unchanged', () => {
    for (const [name, value] of Object.entries(appearanceIndependentProviderPalette)) {
      expect(token(themeBlocks[0].tokens, name)).toBe(value);
    }
    for (const theme of themeBlocks.slice(1)) {
      for (const name of Object.keys(appearanceIndependentProviderPalette)) {
        expect(theme.tokens).not.toContain(`${name}:`);
      }
    }
  });

  it('names no Quota status or meter token "warning"', () => {
    expect(css).not.toMatch(/--meter-warning|--meter-fill|meter--warning/);
    for (const meterCode of [quotaMetric, shareCard, valueMetric, resetCreditsDetail]) {
      expect(meterCode).toContain("'caution'");
      expect(meterCode).not.toContain("'warning'");
    }
  });
});
