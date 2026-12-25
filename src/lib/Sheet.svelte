<script lang="ts">
  import type { Snippet } from 'svelte';

  interface Props {
    class: string;
    role: 'dialog' | 'alertdialog';
    labelledby: string;
    describedby: string;
    pending?: boolean;
    onCancel: () => void;
    children: Snippet;
  }

  let {
    class: className,
    role,
    labelledby,
    describedby,
    pending = false,
    onCancel,
    children,
  }: Props = $props();
  let sheet = $state<HTMLElement>();

  function handleKeydown(event: KeyboardEvent) {
    event.stopPropagation();
    if (event.key === 'Escape' && !pending) {
      event.preventDefault();
      onCancel();
      return;
    }
    if (event.key !== 'Tab' || !sheet) return;
    const controls = [
      ...sheet.querySelectorAll<HTMLElement>('input:not(:disabled), button:not(:disabled)'),
    ];
    const [first] = controls;
    const last = controls.at(-1);
    if (!first || !last) return;
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault();
      last.focus();
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault();
      first.focus();
    }
  }
</script>

<!-- biome-ignore lint/a11y/noStaticElementInteractions: The backdrop absorbs clicks so they cannot reach the window; dialog controls handle keyboard input. -->
<div
  class="sheet-backdrop"
  role="presentation"
  onpointerdown={(event) => event.stopPropagation()}
  onclick={(event) => event.stopPropagation()}
>
  <!-- biome-ignore lint/a11y/noStaticElementInteractions: `role` is always a dialog role. -->
  <!-- biome-ignore lint/a11y/useAriaPropsSupportedByRole: `role` is always a dialog role. -->
  <div
    class={['sheet', className]}
    bind:this={sheet}
    {role}
    tabindex="-1"
    aria-modal="true"
    onkeydown={handleKeydown}
    aria-labelledby={labelledby}
    aria-describedby={describedby}
  >
    {@render children()}
  </div>
</div>

<!-- `:global` reaches the content each sheet passes in. Each sheet sets `--sheet-tone`. -->
<style>
  .sheet-backdrop {
    position: absolute;
    z-index: 120;
    display: grid;
    padding: 48px 18px 18px;
    background: color-mix(in srgb, #000 24%, transparent);
    backdrop-filter: blur(7px) saturate(0.9);
    animation: sheet-backdrop-in var(--motion-switch) both;
    inset: 0;
    place-items: start center;
  }

  .sheet {
    width: min(252px, 100%);
    box-sizing: border-box;
    padding: 17px;
    border: 1px solid color-mix(in srgb, var(--text) 11%, transparent);
    border-radius: 15px;
    color: var(--text);
    background: color-mix(in srgb, var(--tray) 96%, transparent);
    box-shadow:
      0 22px 60px rgba(0, 0, 0, 0.3),
      0 2px 8px rgba(0, 0, 0, 0.14);
    backdrop-filter: blur(24px) saturate(1.18);
    animation: sheet-in var(--motion-shared) both;
  }

  .sheet :global(h1) {
    margin: 0;
    font-size: 13px;
    font-weight: 650;
    letter-spacing: -0.01em;
  }

  .sheet :global(p) {
    margin: 0;
    color: var(--secondary);
    font-size: 11px;
    line-height: 15px;
  }

  .sheet :global(.sheet__actions) {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
  }

  .sheet :global(.sheet__actions button) {
    min-width: 76px;
    min-height: 31px;
    padding: 6px 12px;
    border: 1px solid color-mix(in srgb, var(--text) 9%, transparent);
    border-radius: 8px;
    color: var(--text);
    background: color-mix(in srgb, var(--text) 7%, var(--tray));
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
    font-size: 11px;
    font-weight: 600;
    cursor: pointer;
  }

  .sheet :global(.sheet__actions button:focus-visible) {
    outline: 2px solid color-mix(in srgb, var(--accent) 65%, transparent);
    outline-offset: 2px;
  }

  .sheet :global(.sheet__actions button:disabled) {
    cursor: default;
    opacity: 0.58;
  }

  .sheet :global(.sheet__actions button:hover:not(:disabled)) {
    background: color-mix(in srgb, var(--text) 11%, var(--tray));
  }

  .sheet :global(.sheet__actions button:active:not(:disabled)) {
    transform: scale(0.97);
  }

  .sheet :global(.sheet__actions .sheet__confirm) {
    border-color: color-mix(in srgb, var(--sheet-tone) 80%, #000);
    color: #fff;
    background: var(--sheet-tone);
    box-shadow: 0 1px 3px color-mix(in srgb, var(--sheet-tone) 34%, transparent);
  }

  .sheet :global(.sheet__actions .sheet__confirm:hover:not(:disabled)) {
    background: color-mix(in srgb, var(--sheet-tone) 88%, #000);
  }

  @keyframes sheet-backdrop-in {
    from {
      background-color: transparent;
      backdrop-filter: blur(0) saturate(1);
    }
  }

  @keyframes sheet-in {
    from {
      opacity: 0;
      transform: translateY(-12px) scale(0.975);
    }
  }
</style>
