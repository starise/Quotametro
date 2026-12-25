import { describe, expect, it } from 'vitest';
import tauriConfigSource from '../../src-tauri/tauri.conf.json?raw';
import baseCss from '../styles/base.css?raw';
import componentCss from '../styles/components.css?raw';
import layoutCss from '../styles/layout.css?raw';
import tokensCss from '../styles/tokens.css?raw';
import { coLocatedComponentCss } from './uiStyleSources';

const tauriConfig = JSON.parse(tauriConfigSource) as {
  app: {
    windows: Array<{
      width: number;
      height: number;
      minHeight: number;
      minWidth: number;
      maxWidth: number;
      resizable: boolean;
    }>;
  };
};

describe('popover geometry contract', () => {
  it('keeps system resize borders locked to a fixed-width window', () => {
    expect(tauriConfig.app.windows[0]).toMatchObject({
      width: 320,
      height: 800,
      minWidth: 320,
      maxWidth: 320,
      minHeight: 240,
      resizable: false,
    });
  });

  it('keeps shared rules below component-owned styles regardless of bundle order', () => {
    expect(tokensCss).toContain('@layer tokens, base, shared;');
    expect(baseCss).toContain('@layer base');
    expect(layoutCss).toContain('@layer shared');
    expect(componentCss).toContain('@layer shared');
    // An empty discovery would pass the negative check below.
    expect(coLocatedComponentCss).not.toBe('');
    expect(coLocatedComponentCss).not.toContain('@layer shared');
  });
});
