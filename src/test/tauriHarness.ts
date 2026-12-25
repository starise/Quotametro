// The Tauri mocks shared by the App tests. Each test file still declares its own `vi.mock` calls,
// because Vitest hoists them per file, and takes the module shapes from here.
import { vi } from 'vitest';
import type { ProviderCatalog, SettingsViewState } from '../lib/types';
import { liveState, providerCatalog, settingsState, upToDate } from './appFixtures';

export const mocks = {
  invoke: vi.fn(),
  listen: vi.fn(),
  currentMonitor: vi.fn(),
  startDragging: vi.fn(),
  startResizeDragging: vi.fn(),
};

export const tauriCore = { invoke: mocks.invoke };
export const tauriEvent = { listen: mocks.listen };
export const tauriWindow = {
  currentMonitor: mocks.currentMonitor,
  getCurrentWindow: () => ({
    scaleFactor: () => Promise.resolve(1),
    innerSize: () => Promise.resolve({ width: 320, height: 600 }),
    startDragging: mocks.startDragging,
    startResizeDragging: mocks.startResizeDragging,
  }),
};

export type InvokeArgs = {
  settings?: SettingsViewState['settings'];
  providerId?: string;
  linkIndex?: number;
  height?: number;
  adjustment?: number;
};
type InvokeImplementation = (command: string, args?: InvokeArgs) => unknown;

/** Answers `get_bootstrap_state` from the implementation's usage and settings. */
export function mockInvoke(
  implementation: InvokeImplementation,
  catalog: ProviderCatalog = providerCatalog,
) {
  mocks.invoke.mockImplementation((command: string, args?: InvokeArgs) => {
    if (command === 'get_bootstrap_state') {
      return Promise.all([
        implementation('get_usage_state', args),
        implementation('get_app_settings', args),
      ]).then(([usage, settings]) => ({ usage, settings, catalog }));
    }
    return implementation(command, args);
  });
}

/** The commands every App test needs. Any other command rejects. */
export function appCommands(command: string, args?: InvokeArgs): Promise<unknown> {
  if (
    command === 'get_usage_state' ||
    command === 'refresh_usage' ||
    command === 'refresh_provider_usage'
  )
    return Promise.resolve(liveState);
  if (command === 'get_app_settings') return Promise.resolve(settingsState);
  if (command === 'save_app_settings')
    return Promise.resolve({
      ...settingsState,
      settings: args?.settings ?? settingsState.settings,
    });
  if (command === 'check_for_updates') return Promise.resolve(upToDate);
  return Promise.reject(new Error(`unexpected command ${command}`));
}

export function resetTauriMocks() {
  mocks.currentMonitor.mockResolvedValue({
    scaleFactor: 1,
    workArea: { size: { width: 1280, height: 700 } },
  });
  mocks.listen.mockReset().mockResolvedValue(vi.fn());
  mocks.startDragging.mockReset().mockResolvedValue(undefined);
  mocks.startResizeDragging.mockReset().mockResolvedValue(undefined);
  mocks.invoke.mockReset();
  mockInvoke(appCommands);
}

/** Undone by `vi.unstubAllGlobals()`. */
export function stubTauriInternals() {
  vi.stubGlobal('__TAURI_INTERNALS__', {});
}

/** Undone by `vi.unstubAllGlobals()`. */
export function stubReducedMotion(matches: boolean) {
  vi.stubGlobal(
    'matchMedia',
    vi.fn().mockReturnValue({
      matches,
      media: '(prefers-reduced-motion: reduce)',
      onchange: null,
      addEventListener: vi.fn(),
      removeEventListener: vi.fn(),
      addListener: vi.fn(),
      removeListener: vi.fn(),
      dispatchEvent: vi.fn(),
    }),
  );
}

/** Lets every queued promise callback run: a timer only fires once the microtask queue is empty. */
export function drainMicrotasks() {
  return new Promise((resolve) => setTimeout(resolve));
}
