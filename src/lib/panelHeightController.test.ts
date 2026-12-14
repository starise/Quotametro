import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { PanelHeightMode } from './backend';
import { type PanelHeightBackend, PanelHeightController } from './panelHeightController.svelte';

function backend(overrides: Partial<PanelHeightBackend> = {}): PanelHeightBackend {
  return {
    getPanelResizeEdge: vi.fn().mockResolvedValue('top'),
    getPanelHeightMode: vi.fn().mockResolvedValue('automatic'),
    getPanelHeightBounds: vi.fn().mockResolvedValue({ minimum: 200, maximum: 800 }),
    setPanelHeightAutomatic: vi.fn().mockResolvedValue(undefined),
    setPanelHeightManual: vi.fn().mockResolvedValue(undefined),
    beginPanelResize: vi.fn().mockResolvedValue('bottom'),
    lockPanelResizeAxis: vi.fn().mockResolvedValue(undefined),
    startResizeDragging: vi.fn().mockResolvedValue(undefined),
    ...overrides,
  };
}

function controller(api: PanelHeightBackend, onError = vi.fn(), onAutomatic = vi.fn()) {
  return new PanelHeightController({ initialEdge: 'top', onAutomatic, onError, backend: api });
}

function key(key: string, init: KeyboardEventInit = {}) {
  return new KeyboardEvent('keydown', { key, cancelable: true, ...init });
}

function pointer(timeStamp: number, detail = 1) {
  const event = new PointerEvent('pointerdown', { button: 0, cancelable: true, detail });
  Object.defineProperty(event, 'timeStamp', { value: timeStamp });
  return event;
}

async function flush() {
  for (let i = 0; i < 10; i += 1) await Promise.resolve();
}

describe('panel height controller', () => {
  beforeEach(() => {
    Object.defineProperty(window, '__TAURI_INTERNALS__', { configurable: true, value: {} });
  });

  afterEach(() => {
    delete (window as Window & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
  });

  it('ignores a mode read that finishes after a newer mode change', async () => {
    const reads: ((mode: PanelHeightMode) => void)[] = [];
    const api = backend({
      getPanelHeightMode: vi.fn(
        () => new Promise<PanelHeightMode>((resolve) => reads.push(resolve)),
      ),
    });
    const panel = controller(api);

    panel.refreshMode();
    const change = panel.changeMode('automatic');
    await flush();
    expect(reads).toHaveLength(2);
    reads[1]?.('automatic');
    await change;
    reads[0]?.('manual');
    await flush();

    expect(panel.mode).toBe('automatic');
  });

  it('adjusts height with arrow keys and restores automatic mode with Enter', async () => {
    const api = backend();
    const panel = controller(api);

    panel.handleKeydown(key('ArrowUp'), 'top');
    panel.handleKeydown(key('ArrowUp'), 'bottom');
    panel.handleKeydown(key('Enter'), 'top');
    panel.handleKeydown(key('Enter', { repeat: true }), 'top');
    panel.handleKeydown(key('ArrowUp', { shiftKey: true }), 'top');
    await flush();

    expect(api.setPanelHeightManual).toHaveBeenNthCalledWith(1, 24);
    expect(api.setPanelHeightManual).toHaveBeenNthCalledWith(2, -24);
    expect(api.setPanelHeightAutomatic).toHaveBeenCalledTimes(1);
  });

  it('reports a failed adjustment and rereads the mode', async () => {
    const onError = vi.fn();
    const api = backend({ setPanelHeightManual: vi.fn().mockRejectedValue('denied') });
    const panel = controller(api, onError);

    await panel.changeMode('manual', 24);

    expect(onError).toHaveBeenCalledWith('Quotametro panel height could not be adjusted.');
    expect(api.getPanelHeightMode).toHaveBeenCalledTimes(1);
  });

  it('drags the grip and returns to automatic mode on double-click', async () => {
    const api = backend({ getPanelHeightMode: vi.fn().mockResolvedValue('manual') });
    const panel = controller(api);

    panel.handlePointerDown(pointer(1000));
    await flush();
    expect(panel.edge).toBe('bottom');
    expect(panel.mode).toBe('manual');
    expect(api.startResizeDragging).toHaveBeenCalledWith('South');
    expect(api.lockPanelResizeAxis).toHaveBeenCalled();

    panel.handlePointerDown(pointer(1200));
    await flush();
    expect(api.beginPanelResize).toHaveBeenCalledTimes(1);
    expect(api.setPanelHeightAutomatic).toHaveBeenCalledTimes(1);
  });

  it('waits for queued mode changes before settling', async () => {
    let finish: (() => void) | undefined;
    const api = backend({
      setPanelHeightAutomatic: vi.fn(() => new Promise<void>((resolve) => (finish = resolve))),
    });
    const panel = controller(api);
    const settled = vi.fn();

    void panel.changeMode('automatic');
    void panel.settled().then(settled);
    await flush();
    expect(settled).not.toHaveBeenCalled();
    finish?.();
    await flush();
    expect(settled).toHaveBeenCalled();
  });
});
