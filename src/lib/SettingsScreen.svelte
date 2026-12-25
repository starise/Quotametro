<script lang="ts">
  import type { PanelHeightMode } from './backend';
  import Icon from './Icon.svelte';
  import type { DesktopPlatform } from './platform';
  import SelectMenu from './SelectMenu.svelte';
  import type {
    AppSettings,
    NotificationPreferences,
    SettingsViewState,
    UpdateFailure,
  } from './types';

  interface Props {
    settingsView: SettingsViewState;
    platform: DesktopPlatform;
    panelHeightMode: PanelHeightMode;
    onChange: (settings: AppSettings) => void;
    onPanelHeightModeChange: (mode: PanelHeightMode) => void;
    updateError: UpdateFailure | null;
    checkingUpdate: boolean;
    onCheckForUpdates: () => void;
    onCustomize: () => void;
    onCopyLogPath: () => Promise<void>;
    onOpenLogFolder: () => Promise<void>;
    onResetAllSettings: () => void;
  }
  let {
    settingsView,
    platform,
    panelHeightMode,
    onChange,
    onPanelHeightModeChange,
    updateError,
    checkingUpdate,
    onCheckForUpdates,
    onCustomize,
    onCopyLogPath,
    onOpenLogFolder,
    onResetAllSettings,
  }: Props = $props();
  const notificationToggles: {
    key: keyof NotificationPreferences;
    title: string;
    tip: string;
  }[] = [
    { key: 'almostOut', title: 'Almost Out', tip: 'Alert when a limit drops below 10% remaining.' },
    {
      key: 'cuttingItClose',
      title: 'Cutting It Close',
      tip: 'Alert when a limit is projected to finish with little left.',
    },
    {
      key: 'willRunOut',
      title: 'Will Run Out',
      tip: 'Alert when a limit is projected to finish before it resets.',
    },
  ];
  let recording = $state(false);
  let logActionError = $state<string | null>(null);
  const settings = $derived(settingsView.settings);
  const revealLogLabel = $derived(
    platform === 'macos'
      ? 'Reveal in Finder'
      : platform === 'windows'
        ? 'Reveal in File Explorer'
        : 'Open Containing Folder',
  );
  function patch(value: Partial<AppSettings>) {
    onChange({ ...settings, ...value });
  }
  function patchNotification(key: keyof NotificationPreferences, enabled: boolean) {
    patch({ notifications: { ...settings.notifications, [key]: enabled } });
  }
  async function copyLogPath() {
    try {
      await onCopyLogPath();
      logActionError = null;
    } catch {
      logActionError = "Couldn't copy the log path to the clipboard.";
    }
  }
  async function revealLogFile() {
    try {
      await onOpenLogFolder();
      logActionError = null;
    } catch {
      logActionError = "Couldn't reveal the log file.";
    }
  }
  // The punctuation the shortcut parser knows: its name, what Shift types on a US keyboard, its
  // physical key (`event.code`) and its Windows virtual key (`event.keyCode`).
  const punctuationKeys: [string, string, string, number][] = [
    [';', ':', 'Semicolon', 186],
    ['=', '+', 'Equal', 187],
    [',', '<', 'Comma', 188],
    ['-', '_', 'Minus', 189],
    ['.', '>', 'Period', 190],
    ['/', '?', 'Slash', 191],
    ['`', '~', 'Backquote', 192],
    ['[', '{', 'BracketLeft', 219],
    ['\\', '|', 'Backslash', 220],
    [']', '}', 'BracketRight', 221],
    ["'", '"', 'Quote', 222],
  ];
  // Windows registers a virtual key, macOS a physical key, and X11 the first key that has the
  // character, so each platform takes the name from a different source.
  function punctuationKey(event: KeyboardEvent) {
    const match = punctuationKeys.find(([name, shifted, code, virtualKey]) => {
      if (platform === 'windows') return event.keyCode === virtualKey;
      if (platform === 'macos') return event.code === code;
      // X11 shortcuts cannot include AltGr, and X11 can find ' on another key (V on Italian).
      if (name === "'" || event.getModifierState('AltGraph')) return false;
      // Away from its US position, a Shift character does not tell what else its key types.
      return event.key === name || (event.shiftKey && event.key === shifted && event.code === code);
    });
    if (match) return match[0];
    // The parser would read this character as the name of some other key, so make it reject.
    if (punctuationKeys.some(([name]) => name === event.key)) return 'Unidentified';
  }
  function record(event: KeyboardEvent) {
    if (!recording) return;
    if (event.key === 'Tab') {
      recording = false;
      return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (event.key === 'Escape') {
      recording = false;
      return;
    }
    if (event.key === 'Delete' || event.key === 'Backspace') {
      patch({ globalShortcut: null });
      recording = false;
      return;
    }
    if (
      !(event.ctrlKey || event.altKey || event.metaKey) ||
      ['Control', 'Alt', 'Meta', 'Shift'].includes(event.key)
    )
      return;
    const modifiers = [
      event.ctrlKey && 'Ctrl',
      event.altKey && 'Alt',
      event.shiftKey && 'Shift',
      event.metaKey && 'Super',
    ].filter(Boolean);
    const key = event.code.startsWith('Key')
      ? event.code.slice(3)
      : event.code.startsWith('Digit')
        ? event.code.slice(5)
        : event.code === 'Space'
          ? event.code
          : (!event.code.startsWith('Numpad') && punctuationKey(event)) ||
            (event.key.length === 1 ? event.key.toUpperCase() : event.key);
    patch({ globalShortcut: [...modifiers, key].join('+') });
    recording = false;
  }
</script>

<section class="screen settings-screen" aria-label="Settings">
  {#if settingsView.integrationError}
    <p class="notice" role="alert">
      {settingsView.integrationError}
    </p>
  {/if}

  {#if settingsView.platformSummary}
    <div class="settings-section">
      <h2>Linux</h2>
      <div class="setting-row">
        <span><b>Desktop Integration</b><small>{settingsView.platformSummary}</small></span>
      </div>
    </div>
  {/if}

  <div class="settings-section">
    <h2>General</h2>
    <label class="setting-row"
      ><span><b>Show Total Spend</b></span><input
        type="checkbox"
        checked={settings.showTotalSpend}
        onchange={(event) => patch({ showTotalSpend: event.currentTarget.checked })}
      ></label
    >
    <label class="setting-row"
      ><span><b>Launch at Login</b></span><input
        type="checkbox"
        checked={settings.launchAtLogin}
        onchange={(event) => patch({ launchAtLogin: event.currentTarget.checked })}
      ></label
    >
    <div class="setting-row">
      <span><b>Global Shortcut</b></span>
      <div class="shortcut-field">
        <button
          class:recording
          type="button"
          aria-pressed={recording}
          aria-describedby="shortcut-recording-help"
          data-tooltip="Show or hide Quotametro"
          onclick={() => (recording = !recording)}
          onkeydown={record}
          onblur={() => (recording = false)}
        >
          {recording ? 'Type Shortcut…' : (settings.globalShortcut ?? 'Record Shortcut')}
        </button>{#if settings.globalShortcut}
          <button
            type="button"
            aria-label="Clear global shortcut"
            onclick={() => patch({ globalShortcut: null })}
          >
            <Icon name="close" size={10} strokeWidth={2.2} />
          </button>
        {/if}
      </div>
      <small id="shortcut-recording-help" class="sr-only"
        >Activate to record. While recording, press a modifier shortcut to save it, Delete to clear
        it, or Escape to cancel.</small
      >
    </div>
  </div>

  <div class="settings-section">
    <h2>Appearance</h2>
    {#if platform === 'macos'}
      <div class="setting-row">
        <span><b>Icon Style</b></span><SelectMenu
          label="Icon Style"
          value={settings.menuBarStyle}
          options={[
            { value: 'text', label: 'Text' },
            { value: 'bars', label: 'Bars' },
          ]}
          onChange={(value) => patch({ menuBarStyle: value as AppSettings['menuBarStyle'] })}
        />
      </div>
    {/if}
    <div class="setting-row">
      <span><b>Theme</b></span><SelectMenu
        label="Theme"
        value={settings.theme}
        options={[
          { value: 'system', label: 'System' },
          { value: 'light', label: 'Light' },
          { value: 'dark', label: 'Dark' },
        ]}
        onChange={(value) => patch({ theme: value as AppSettings['theme'] })}
      />
    </div>
    <div class="setting-row">
      <span><b>Density</b></span><SelectMenu
        label="Density"
        value={settings.density}
        options={[
          { value: 'default', label: 'Default' },
          { value: 'compact', label: 'Compact' },
        ]}
        onChange={(value) => patch({ density: value as AppSettings['density'] })}
      />
    </div>
    <label class="setting-row"
      ><span><b>Reduce Animations</b></span><input
        type="checkbox"
        checked={settings.reduceAnimations}
        onchange={(event) => patch({ reduceAnimations: event.currentTarget.checked })}
      ></label
    >
    {#if settingsView.trayAvailable}
      <div class="setting-row">
        <span><b>Window Mode</b></span><SelectMenu
          label="Window Mode"
          value={settings.windowMode}
          options={[
            { value: 'popup', label: 'Tray Popup' },
            { value: 'floating', label: 'Floating Window' },
          ]}
          onChange={(value) => patch({ windowMode: value as AppSettings['windowMode'] })}
        />
      </div>
    {/if}
    <div class="setting-row">
      <span><b>Panel Height</b></span><SelectMenu
        label="Panel Height"
        value={panelHeightMode}
        options={[
          { value: 'automatic', label: 'Automatic' },
          { value: 'manual', label: 'Manual' },
        ]}
        onChange={(value) => onPanelHeightModeChange(value as PanelHeightMode)}
      />
    </div>
    <div class="setting-row">
      <span><b>Time Format</b></span><SelectMenu
        label="Time Format"
        value={settings.timeFormat}
        options={[
          { value: 'system', label: 'Auto' },
          { value: 'twelveHour', label: '12-hour' },
          { value: 'twentyFourHour', label: '24-hour' },
        ]}
        onChange={(value) => patch({ timeFormat: value as AppSettings['timeFormat'] })}
      />
    </div>
  </div>

  <div class="settings-section">
    <h2>Usage Display</h2>
    <div class="setting-row">
      <span><b>Show Usage As</b></span><SelectMenu
        label="Show Usage As"
        value={settings.usageDisplay}
        options={[
          { value: 'left', label: 'Left' },
          { value: 'used', label: 'Used' },
        ]}
        onChange={(value) => patch({ usageDisplay: value as AppSettings['usageDisplay'] })}
      />
    </div>
    <div class="setting-row">
      <span><b>Reset Times</b></span><SelectMenu
        label="Reset Times"
        value={settings.resetDisplay}
        options={[
          { value: 'countdown', label: 'Countdown' },
          { value: 'exact', label: 'Exact Time' },
        ]}
        onChange={(value) => patch({ resetDisplay: value as AppSettings['resetDisplay'] })}
      />
    </div>
    <label class="setting-row"
      ><span
        ><b>Always Show Pacing</b
        ><i
          class="setting-info"
          role="img"
          data-tooltip="Show how you're pacing on every metric, not just ones near their limit"
          aria-label="Show how you're pacing on every metric, not just ones near their limit"
          ><Icon name="about" size={12} strokeWidth={1.8} /></i
        ></span
      ><input
        type="checkbox"
        checked={settings.alwaysShowPacing}
        onchange={(event) => patch({ alwaysShowPacing: event.currentTarget.checked })}
      ></label
    >
  </div>

  <div class="settings-section">
    <h2>Notifications</h2>
    {#each notificationToggles as { key, title, tip } (key)}
      <label class="setting-row"
        ><span
          ><b>{title}</b
          ><i class="setting-info" role="img" data-tooltip={tip} aria-label={tip}
            ><Icon name="about" size={12} strokeWidth={1.8} /></i
          ></span
        ><input
          type="checkbox"
          checked={settings.notifications[key]}
          onchange={(event) => patchNotification(key, event.currentTarget.checked)}
        ></label
      >
    {/each}
  </div>

  <div class="settings-section">
    <h2>Advanced</h2>
    <div class="setting-row">
      <span><b>Log Level</b></span><SelectMenu
        label="Log Level"
        value={settings.logLevel}
        options={[
          { value: 'error', label: 'Error' },
          { value: 'warn', label: 'Warning' },
          { value: 'info', label: 'Info' },
          { value: 'debug', label: 'Debug' },
        ]}
        onChange={(value) => patch({ logLevel: value as AppSettings['logLevel'] })}
      />
    </div>
    <div class="setting-row setting-row--button">
      <button class="secondary-button settings-wide-button" type="button" onclick={copyLogPath}>
        Copy Log Path
      </button>
    </div>
    <div class="setting-row setting-row--button">
      <button class="secondary-button settings-wide-button" type="button" onclick={revealLogFile}>
        {revealLogLabel}
      </button>
    </div>
    {#if logActionError}
      <p class="settings-note log-action-error" role="alert">
        {logActionError}
      </p>
    {/if}
    <div class="setting-row setting-row--button">
      <button
        class="secondary-button settings-wide-button settings-reset-button"
        type="button"
        onclick={onResetAllSettings}
      >
        Reset All Settings…
      </button>
    </div>
  </div>

  <div class="settings-section">
    <h2>Updates</h2>
    <label class="setting-row"
      ><span><b>Check for Updates Automatically</b></span><input
        type="checkbox"
        checked={settings.autoCheckUpdates}
        onchange={(event) => patch({ autoCheckUpdates: event.currentTarget.checked })}
      ></label
    >
    <div class="setting-row setting-row--button">
      <button
        type="button"
        class="secondary-button settings-wide-button"
        disabled={checkingUpdate}
        onclick={onCheckForUpdates}
      >
        {checkingUpdate ? 'Checking…' : 'Check for Updates…'}
      </button>
    </div>
    {#if updateError}
      <div class="settings-update-error" role="alert">
        <b>{updateError.message}</b><small>{updateError.action}</small>
      </div>
    {/if}
  </div>

  <button class="screen-cross-link" type="button" aria-label="Customize" onclick={onCustomize}>
    <Icon name="sliders" size={17} />
    <span><b>Customize</b><small>Choose what's visible and where</small></span>
    <Icon name="chevron-right" size={13} strokeWidth={2.2} />
  </button>
</section>

<style>
  :global {
    .settings-section {
      margin-bottom: 14px;
    }

    .setting-row {
      display: flex;
      min-height: 40px;
      align-items: center;
      justify-content: space-between;
      gap: 10px;
      padding: 9px 12px;
      border: 0;
      font-size: 13px;
    }

    .setting-row > span {
      display: flex;
      min-width: 0;
      flex-direction: column;
      gap: 1px;
    }

    .setting-row b {
      font-weight: 400;
    }

    .setting-row .select-menu__trigger {
      font-size: 13px;
    }

    .setting-row small {
      color: var(--secondary);
      font-size: 10px;
      line-height: 12px;
    }

    input[type='checkbox'] {
      width: 28px;
      height: 16px;
      flex: 0 0 auto;
      margin: 0;
      appearance: none;
      border-radius: 9px;
      background: var(--meter-track);
      accent-color: var(--accent);
      cursor: pointer;
      transition: background-color 160ms ease;
    }

    input[type='checkbox']:focus-visible {
      outline: 2px solid var(--accent);
      outline-offset: 2px;
    }

    input[type='checkbox']::after {
      display: block;
      width: 12px;
      height: 12px;
      margin: 2px;
      border-radius: 50%;
      background: white;
      box-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
      content: '';
      transition: transform 160ms ease;
    }

    input[type='checkbox']:checked {
      background: var(--accent);
    }

    input[type='checkbox']:checked::after {
      transform: translateX(12px);
    }

    .settings-reset-button {
      color: var(--error);
    }

    .shortcut-field {
      display: flex;
      align-items: center;
      gap: 3px;
    }

    .shortcut-field button {
      max-width: 115px;
      padding: 4px 7px;
      overflow: hidden;
      border: 1px solid var(--separator);
      border-radius: 6px;
      color: var(--secondary);
      background: var(--tray);
      font-family: ui-monospace, monospace;
      font-size: 12px;
      text-overflow: ellipsis;
      white-space: nowrap;
    }

    .shortcut-field button.recording {
      border-color: var(--accent);
      color: var(--text);
    }

    .shortcut-field button[aria-label='Clear global shortcut'] {
      display: grid;
      width: 24px;
      height: 24px;
      padding: 0;
      color: var(--secondary);
      font-family: inherit;
      place-items: center;
    }

    .shortcut-field button[aria-label='Clear global shortcut']:hover,
    .shortcut-field button[aria-label='Clear global shortcut']:focus-visible {
      outline: none;
      color: var(--text);
      background: var(--button-hover);
    }

    .secondary-button {
      flex: 0 0 auto;
      padding: 4px 8px;
      border: 1px solid var(--separator);
      border-radius: 6px;
      color: var(--text);
      background: var(--tray);
      font-size: 12px;
      font-weight: 500;
    }

    .secondary-button:disabled {
      opacity: 0.55;
    }

    .settings-note {
      margin: 0;
      padding: 6px 10px 9px;
      color: var(--warning);
      font-size: 9px;
    }

    .setting-info {
      display: inline-grid;
      flex: 0 0 auto;
      color: var(--secondary);
      font-style: normal;
      place-items: center;
    }

    .setting-row--button {
      display: block;
    }

    .settings-wide-button {
      width: 100%;
      min-height: 28px;
      font-size: 12px;
    }

    .settings-note.log-action-error {
      background: var(--card);
    }

    .setting-row > span:has(.setting-info) {
      align-items: center;
      flex-direction: row;
      gap: 6px;
    }

    .settings-update-error {
      display: flex;
      flex-direction: column;
      gap: 2px;
      margin: 0 12px 8px;
      padding: 8px;
      border-radius: 8px;
      color: var(--error);
      background: var(--error-bg);
    }

    .settings-update-error b {
      font-size: 11px;
      line-height: 14px;
    }

    .settings-update-error small {
      color: var(--error);
      font-size: 9px;
      line-height: 12px;
    }

    .settings-section > .setting-row {
      background: var(--card);
    }

    .settings-section > h2 + .setting-row {
      border-radius: 12px 12px 0 0;
    }

    :root[data-density='compact'] .settings-section {
      margin-bottom: 8px;
    }

    :root[data-density='compact'] .setting-row {
      min-height: 32px;
      gap: 8px;
      padding: 6px 10px;
      font-size: 12px;
    }

    .settings-section > .setting-row:last-child,
    .settings-section > .settings-note:last-child {
      border-radius: 0 0 12px 12px;
    }

    .settings-section > h2 + .setting-row:last-child {
      border-radius: 12px;
    }

    :root[data-density='compact'] .screen-cross-link {
      min-height: 42px;
      margin-top: 8px;
    }
  }
</style>
