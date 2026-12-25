import { cleanup, fireEvent, render, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { settingsState } from '../test/appFixtures';
import type { DesktopPlatform } from './platform';
import SettingsScreen from './SettingsScreen.svelte';
import type { AppSettings } from './types';

// Position, Windows virtual key, what the key types alone and with Shift, then the recorded names.
type Key = [string, number, string, string, string, string?];

// Read from the Windows "Italian" layout.
const italian: Key[] = [
  ['Backquote', 220, '\\', '|', '\\'],
  ['Minus', 219, "'", '?', '['],
  ['Equal', 221, 'ì', '^', ']'],
  ['BracketLeft', 186, 'è', 'é', ';'],
  ['BracketRight', 187, '+', '*', '='],
  ['Semicolon', 192, 'ò', 'ç', '`'],
  ['Quote', 222, 'à', '°', "'"],
  ['Backslash', 191, 'ù', '§', '/'],
  ['IntlBackslash', 226, '<', '>', '<', '>'],
  ['Comma', 188, ',', ';', ','],
  ['Period', 190, '.', ':', '.'],
  ['Slash', 189, '-', '_', '-'],
];

// Read from the Windows "Italiano (USA)" layout: US characters on the Italian virtual keys.
const italianUsa: Key[] = [
  ['Backquote', 220, '`', '~', '\\'],
  ['Minus', 219, '-', '_', '['],
  ['Equal', 221, '=', '+', ']'],
  ['BracketLeft', 186, '[', '{', ';'],
  ['BracketRight', 187, ']', '}', '='],
  ['Semicolon', 192, ';', ':', '`'],
  ['Quote', 222, "'", '"', "'"],
  ['Backslash', 191, '\\', '|', '/'],
  ['IntlBackslash', 226, '\\', '|', 'Unidentified', '|'],
  ['Comma', 188, ',', '<', ','],
  ['Period', 190, '.', '>', '.'],
  ['Slash', 189, '/', '?', '-'],
];

// The "us" layout of xkeyboard-config. The parser's ' is another key on X11.
const linuxUs: Key[] = [
  ['Backquote', 192, '`', '~', '`'],
  ['Minus', 189, '-', '_', '-'],
  ['Equal', 187, '=', '+', '='],
  ['BracketLeft', 219, '[', '{', '['],
  ['BracketRight', 221, ']', '}', ']'],
  ['Semicolon', 186, ';', ':', ';'],
  ['Quote', 222, "'", '"', 'Unidentified', '"'],
  ['Backslash', 220, '\\', '|', '\\'],
  ['Comma', 188, ',', '<', ','],
  ['Period', 190, '.', '>', '.'],
  ['Slash', 191, '/', '?', '/'],
];

// The "it" layout of xkeyboard-config. Characters the parser does not know are sent on to fail.
const linuxItalian: Key[] = [
  ['Backquote', 220, '\\', '|', '\\', '|'],
  ['Minus', 222, "'", '?', 'Unidentified', '?'],
  ['Equal', 0, 'ì', '^', 'Ì', '^'],
  ['BracketLeft', 0, 'è', 'é', 'È', 'É'],
  ['BracketRight', 187, '+', '*', '+', '*'],
  ['Semicolon', 0, 'ò', 'ç', 'Ò', 'Ç'],
  ['Quote', 0, 'à', '°', 'À', '°'],
  ['Backslash', 0, 'ù', '§', 'Ù', '§'],
  ['IntlBackslash', 188, '<', '>', '<', '>'],
  ['Comma', 188, ',', ';', ',', ';'],
  ['Period', 190, '.', ':', '.', ':'],
  ['Slash', 189, '-', '_', '-', '_'],
];

afterEach(cleanup);

async function record(platform: DesktopPlatform, presses: KeyboardEventInit[]) {
  const onChange = vi.fn<(settings: AppSettings) => void>();
  render(SettingsScreen, {
    settingsView: settingsState,
    platform,
    panelHeightMode: 'automatic',
    onChange,
    onPanelHeightModeChange: vi.fn(),
    updateError: null,
    checkingUpdate: false,
    onCheckForUpdates: vi.fn(),
    onCustomize: vi.fn(),
    onCopyLogPath: vi.fn(),
    onOpenLogFolder: vi.fn(),
    onResetAllSettings: vi.fn(),
  });
  const recorder = screen.getByRole('button', { name: 'Record Shortcut' });
  for (const press of presses) {
    await fireEvent.click(recorder);
    await fireEvent.keyDown(recorder, press);
  }
  return onChange.mock.calls.map(([settings]) => settings.globalShortcut);
}

function withAndWithoutShift(keys: Key[]) {
  return {
    presses: keys.flatMap(([code, keyCode, key, shifted]) => [
      { code, keyCode, key, ctrlKey: true },
      { code, keyCode, key: shifted, ctrlKey: true, shiftKey: true },
    ]),
    shortcuts: keys.flatMap(([, , , , name, shiftedName = name]) => [
      `Ctrl+${name}`,
      `Ctrl+Shift+${shiftedName}`,
    ]),
  };
}

// Keys outside the punctuation mapping, which keep recording as they did before it.
const others: [KeyboardEventInit, string][] = [
  [{ code: 'KeyQ', keyCode: 81, key: 'q', ctrlKey: true }, 'Ctrl+Q'],
  [{ code: 'Numpad1', keyCode: 97, key: '1', altKey: true }, 'Alt+1'],
  [{ code: 'NumpadSubtract', keyCode: 109, key: '-', ctrlKey: true }, 'Ctrl+-'],
  [{ code: 'F5', keyCode: 116, key: 'F5', ctrlKey: true, shiftKey: true }, 'Ctrl+Shift+F5'],
  [{ code: 'ArrowUp', keyCode: 38, key: 'ArrowUp', altKey: true }, 'Alt+ArrowUp'],
];

describe('global shortcut recording', () => {
  it.each([
    ['windows', 'Italian', italian],
    ['windows', 'Italiano (USA)', italianUsa],
    ['linux', 'US', linuxUs],
    ['linux', 'Italian', linuxItalian],
  ] as const)('names punctuation on %s with the %s layout', async (platform, _, keys) => {
    const { presses, shortcuts } = withAndWithoutShift(keys);
    const recorded = await record(platform, [...presses, ...others.map(([press]) => press)]);
    expect(recorded).toEqual([...shortcuts, ...others.map(([, shortcut]) => shortcut)]);
  });

  it('names the virtual key of an AltGr combination on Windows', async () => {
    const altGr = { ctrlKey: true, altKey: true, modifierAltGraph: true };
    expect(
      await record('windows', [{ code: 'BracketLeft', keyCode: 186, key: '[', ...altGr }]),
    ).toEqual(['Ctrl+Alt+;']);
  });

  it('rejects punctuation typed with AltGr on Linux', async () => {
    const press = { code: 'BracketLeft', key: '[', ctrlKey: true, modifierAltGraph: true };
    expect(await record('linux', [press])).toEqual(['Ctrl+Unidentified']);
  });

  it('names the physical key on macOS, whatever the key types', async () => {
    // US layout: each key with the character Option composes.
    const keys = [
      ['Backquote', 'Dead', '`'],
      ['Minus', '–', '-'],
      ['Equal', '≠', '='],
      ['BracketLeft', '“', '['],
      ['BracketRight', '‘', ']'],
      ['Backslash', '«', '\\'],
      ['Semicolon', '…', ';'],
      ['Quote', 'æ', "'"],
      ['Comma', '≤', ','],
      ['Period', '≥', '.'],
      ['Slash', '÷', '/'],
    ];
    const recorded = await record('macos', [
      ...keys.map(([code, key]) => ({ code, key, altKey: true })),
      { code: 'Slash', key: '?', metaKey: true, shiftKey: true },
      // Not a key the parser knows, although the character it types is.
      { code: 'IntlBackslash', key: '`', ctrlKey: true },
      ...others.map(([press]) => press),
    ]);
    expect(recorded).toEqual([
      ...keys.map(([, , name]) => `Alt+${name}`),
      'Shift+Super+/',
      'Ctrl+Unidentified',
      ...others.map(([, shortcut]) => shortcut),
    ]);
  });
});
