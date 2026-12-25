import { cleanup, waitFor } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { required } from '../test/required';

const mocks = vi.hoisted(() => ({
  currentMonitor: vi.fn(),
  getCurrentWindow: vi.fn(),
  fitPanelToContent: vi.fn(),
}));

vi.mock('@tauri-apps/api/window', () => ({
  currentMonitor: mocks.currentMonitor,
  getCurrentWindow: mocks.getCurrentWindow,
}));

vi.mock('./backend', () => ({
  fitPanelToContent: mocks.fitPanelToContent,
}));

import { createWindowController } from './windowController';

function stubPageHeight(page: HTMLElement, height: () => number) {
  page.getBoundingClientRect = () => ({ height: height() }) as DOMRect;
}

function controllerWith(overrides: Partial<Parameters<typeof createWindowController>[0]> = {}) {
  return createWindowController({
    screen: () => 'dashboard',
    refreshing: () => false,
    reordering: () => false,
    automatic: () => true,
    reducedMotion: () => true,
    onError: vi.fn(),
    ...overrides,
  });
}

/** Runs every queued frame and timer, so a "not called" check cannot pass by being early. */
async function runScheduledWork() {
  await vi.advanceTimersByTimeAsync(1000);
}

describe('hybrid window controller', () => {
  beforeEach(() => {
    Object.defineProperty(window, '__TAURI_INTERNALS__', {
      configurable: true,
      value: {},
    });
    document.body.innerHTML = `
      <main class="content" style="padding: 10px 0">
        <header class="screen-header"></header>
        <div class="screen-stage">
          <div class="screen-page" data-screen="dashboard"></div>
        </div>
        <footer class="footer"></footer>
        <div class="panel-resize-dragger"></div>
      </main>
    `;
    const page = required(document.querySelector<HTMLElement>('.screen-page'));
    const header = required(document.querySelector<HTMLElement>('.screen-header'));
    const footer = required(document.querySelector<HTMLElement>('.footer'));
    const dragger = required(document.querySelector<HTMLElement>('.panel-resize-dragger'));
    stubPageHeight(page, () => 300);
    Object.defineProperty(header, 'offsetHeight', { configurable: true, value: 40 });
    Object.defineProperty(footer, 'offsetHeight', { configurable: true, value: 60 });
    Object.defineProperty(dragger, 'offsetHeight', { configurable: true, value: 10 });

    mocks.currentMonitor.mockResolvedValue({
      scaleFactor: 1,
      workArea: { size: { width: 1280, height: 1000 } },
    });
    mocks.getCurrentWindow.mockReturnValue({
      scaleFactor: vi.fn().mockResolvedValue(1),
      innerSize: vi.fn().mockResolvedValue({ width: 320, height: 200 }),
    });
    mocks.fitPanelToContent.mockResolvedValue(true);
  });

  afterEach(() => {
    vi.useRealTimers();
    cleanup();
    document.body.innerHTML = '';
    delete (window as Window & { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
    vi.clearAllMocks();
  });

  it('lets an in-content morph drive automatic native fitting directly', async () => {
    const controller = controllerWith({ reducedMotion: () => false });

    controller.beginContentMorph();
    controller.scheduleFit();

    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenCalledWith(430));
    expect(mocks.getCurrentWindow).not.toHaveBeenCalled();
    expect(document.querySelector<HTMLElement>('.screen-stage')).toHaveStyle({ height: '300px' });
    controller.dispose();
  });

  it('keeps measuring layout without resizing while the user owns the height', async () => {
    const controller = controllerWith({ automatic: () => false, reducedMotion: () => false });

    vi.useFakeTimers();
    controller.scheduleFit();
    await runScheduledWork();

    expect(document.querySelector<HTMLElement>('.screen-stage')).toHaveStyle({ height: '300px' });
    expect(mocks.fitPanelToContent).not.toHaveBeenCalled();
    controller.dispose();
  });

  it('uses the monitor cap for oversized automatic content', async () => {
    const page = required(document.querySelector<HTMLElement>('.screen-page'));
    stubPageHeight(page, () => 900);
    const controller = controllerWith();

    controller.scheduleFit();

    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenCalledWith(850));
    controller.dispose();
  });

  it('keeps Settings at the most recently measured dashboard height', async () => {
    let activeScreen: 'dashboard' | 'settings' = 'dashboard';
    const page = required(document.querySelector<HTMLElement>('.screen-page'));
    let renderedHeight = 300;
    stubPageHeight(page, () => renderedHeight);
    const controller = controllerWith({ screen: () => activeScreen });

    controller.scheduleFit();
    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenLastCalledWith(430));

    activeScreen = 'settings';
    page.dataset.screen = 'settings';
    renderedHeight = 700;
    controller.scheduleFit();

    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenCalledTimes(2));
    expect(mocks.fitPanelToContent).toHaveBeenLastCalledWith(430);
    controller.dispose();
  });

  it('preserves dashboard content height when floating chrome changes in Settings', async () => {
    let activeScreen: 'dashboard' | 'settings' = 'dashboard';
    const page = required(document.querySelector<HTMLElement>('.screen-page'));
    let renderedHeight = 300;
    stubPageHeight(page, () => renderedHeight);
    const chrome = document.createElement('header');
    chrome.className = 'floating-chrome';
    Object.defineProperty(chrome, 'offsetHeight', { configurable: true, value: 32 });
    required(document.querySelector('main')).prepend(chrome);
    const controller = controllerWith({ screen: () => activeScreen });

    controller.scheduleFit();
    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenLastCalledWith(462));

    activeScreen = 'settings';
    page.dataset.screen = 'settings';
    renderedHeight = 700;
    controller.scheduleFit();
    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenCalledTimes(2));
    expect(mocks.fitPanelToContent).toHaveBeenLastCalledWith(462);

    chrome.remove();
    controller.scheduleFit();
    await waitFor(() => expect(mocks.fitPanelToContent).toHaveBeenCalledTimes(3));
    expect(mocks.fitPanelToContent).toHaveBeenLastCalledWith(430);
    controller.dispose();
  });

  it('defers automatic fitting while refresh or reordering can move rows', async () => {
    let refreshing = true;
    const controller = controllerWith({ refreshing: () => refreshing });

    vi.useFakeTimers();
    controller.scheduleFit();
    await runScheduledWork();
    expect(mocks.fitPanelToContent).not.toHaveBeenCalled();

    refreshing = false;
    controller.scheduleFit();
    await runScheduledWork();
    expect(mocks.fitPanelToContent).toHaveBeenCalledWith(430);
    controller.dispose();
  });

  it('snaps a just-shown panel to its content even while a refresh is running', async () => {
    const controller = controllerWith({ refreshing: () => true, reducedMotion: () => false });

    vi.useFakeTimers();
    controller.snapFit();
    await runScheduledWork();
    expect(mocks.fitPanelToContent).toHaveBeenCalledWith(430);
    expect(mocks.fitPanelToContent).toHaveBeenCalledTimes(1);

    controller.scheduleFit();
    await runScheduledWork();
    expect(mocks.fitPanelToContent).toHaveBeenCalledTimes(1);
    controller.dispose();
  });
});
