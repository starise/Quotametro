import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  beginPanelResize,
  getPanelHeightBounds,
  getPanelHeightMode,
  getPanelResizeEdge,
  lockPanelResizeAxis,
  type PanelHeightBounds,
  type PanelHeightMode,
  type PanelResizeEdge,
  setPanelHeightAutomatic,
  setPanelHeightManual,
} from './backend';

export interface PanelHeightBackend {
  getPanelResizeEdge: () => Promise<PanelResizeEdge>;
  getPanelHeightMode: () => Promise<PanelHeightMode>;
  getPanelHeightBounds: () => Promise<PanelHeightBounds>;
  setPanelHeightAutomatic: () => Promise<void>;
  setPanelHeightManual: (adjustment?: number) => Promise<void>;
  beginPanelResize: () => Promise<PanelResizeEdge>;
  lockPanelResizeAxis: () => Promise<void>;
  startResizeDragging: (direction: 'North' | 'South') => Promise<void>;
}

const tauriBackend: PanelHeightBackend = {
  getPanelResizeEdge,
  getPanelHeightMode,
  getPanelHeightBounds,
  setPanelHeightAutomatic,
  setPanelHeightManual,
  beginPanelResize,
  lockPanelResizeAxis,
  startResizeDragging: (direction) => getCurrentWindow().startResizeDragging(direction),
};

interface PanelHeightControllerOptions {
  initialEdge: PanelResizeEdge;
  onAutomatic: () => void;
  onError: (message: string) => void;
  backend?: PanelHeightBackend;
}

function tauriAvailable() {
  return '__TAURI_INTERNALS__' in window;
}

export class PanelHeightController {
  mode = $state<PanelHeightMode>('automatic');
  edge = $state<PanelResizeEdge>('bottom');
  bounds = $state<PanelHeightBounds>();
  #request = 0;
  #mutation: Promise<void> = Promise.resolve();
  #resizeOperation: Promise<void> | null = null;
  #lastGripPointerAt = Number.NEGATIVE_INFINITY;
  readonly #backend: PanelHeightBackend;
  readonly #onAutomatic: () => void;
  readonly #onError: (message: string) => void;

  constructor(options: PanelHeightControllerOptions) {
    this.edge = options.initialEdge;
    this.#backend = options.backend ?? tauriBackend;
    this.#onAutomatic = options.onAutomatic;
    this.#onError = options.onError;
  }

  /** Resolves once queued mode changes have settled. */
  settled() {
    return this.#mutation;
  }

  refreshEdge() {
    if (!tauriAvailable()) return;
    void this.#backend
      .getPanelResizeEdge()
      .then((edge) => (this.edge = edge))
      .catch(() => undefined);
  }

  refreshMode() {
    if (!tauriAvailable()) return;
    const request = ++this.#request;
    void this.#backend
      .getPanelHeightMode()
      .then((mode) => {
        if (request !== this.#request) return;
        this.mode = mode;
        if (mode === 'automatic') this.#onAutomatic();
      })
      .catch(() => undefined);
  }

  refreshBounds() {
    if (!tauriAvailable()) return;
    void this.#backend
      .getPanelHeightBounds()
      .then((bounds) => (this.bounds = bounds))
      .catch(() => undefined);
  }

  async changeMode(mode: PanelHeightMode, adjustment?: number) {
    if (!tauriAvailable()) return;
    const request = ++this.#request;
    const operation = this.#mutation.then(() =>
      mode === 'automatic'
        ? this.#backend.setPanelHeightAutomatic()
        : this.#backend.setPanelHeightManual(adjustment),
    );
    this.#mutation = operation.catch(() => undefined);
    try {
      await operation;
      if (request === this.#request) this.refreshMode();
    } catch {
      if (request !== this.#request) return;
      this.#onError(
        adjustment === undefined
          ? 'Quotametro could not change the panel height mode.'
          : 'Quotametro panel height could not be adjusted.',
      );
      this.refreshMode();
    }
  }

  handleKeydown(event: KeyboardEvent, edge: PanelResizeEdge) {
    if (event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || event.isComposing)
      return;
    if (event.key !== 'ArrowUp' && event.key !== 'ArrowDown' && event.key !== 'Enter') return;
    event.preventDefault();
    event.stopPropagation();
    if (this.#resizeOperation) return;
    if (event.key === 'Enter') {
      if (!event.repeat) void this.changeMode('automatic');
      return;
    }

    const grow = event.key === (edge === 'top' ? 'ArrowUp' : 'ArrowDown');
    void this.changeMode('manual', grow ? 24 : -24);
  }

  handlePointerDown(event: PointerEvent) {
    if (event.button !== 0) return;
    event.preventDefault();
    event.stopPropagation();
    const pointerAt = event.timeStamp;
    const repeatedPress = event.detail > 1 || pointerAt - this.#lastGripPointerAt <= 400;
    this.#lastGripPointerAt = repeatedPress ? Number.NEGATIVE_INFINITY : pointerAt;
    if (repeatedPress) {
      const activeResize = this.#resizeOperation;
      void (async () => {
        if (activeResize) await activeResize;
        await this.changeMode('automatic');
      })();
      return;
    }
    const operation = (async () => {
      try {
        await this.#mutation;
        const edge = await this.#backend.beginPanelResize();
        this.edge = edge;
        // The native begin command has already persisted the current height as manual. Mirroring it
        // here stops any in-flight frontend auto-fit without waiting for the first resize event.
        this.#request += 1;
        this.mode = 'manual';
        // TODO(macOS): Tao 0.35 reports native resize dragging as unsupported and Tauri currently
        // swallows that runtime error. Re-test after Tauri/Tao upgrades; add an AppKit fallback if
        // upstream support is still unavailable.
        await this.#backend.startResizeDragging(edge === 'top' ? 'North' : 'South');
      } catch {
        this.#onError('Quotametro panel resize could not be started.');
      } finally {
        await this.#backend.lockPanelResizeAxis().catch(() => undefined);
        this.refreshMode();
      }
    })();
    this.#resizeOperation = operation;
    void operation.finally(() => {
      if (this.#resizeOperation === operation) this.#resizeOperation = null;
    });
  }
}
