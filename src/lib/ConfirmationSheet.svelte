<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Icon from './Icon.svelte';
  import Sheet from './Sheet.svelte';

  interface Props {
    title: string;
    message: string;
    confirmLabel: string;
    pending?: boolean;
    onConfirm: () => void;
    onCancel: () => void;
  }

  let { title, message, confirmLabel, pending = false, onConfirm, onCancel }: Props = $props();
  let cancelButton = $state<HTMLButtonElement>();

  onMount(() => {
    const previousFocus =
      document.activeElement instanceof HTMLElement ? document.activeElement : null;
    void tick().then(() => cancelButton?.focus());
    return () => previousFocus?.focus();
  });
</script>

<Sheet
  class="confirmation-sheet"
  role="alertdialog"
  labelledby="confirmation-title"
  describedby="confirmation-message"
  {pending}
  {onCancel}
>
  <span class="confirmation-sheet__icon"><Icon name="warning" size={18} strokeWidth={1.9} /></span>
  <div class="confirmation-sheet__copy">
    <h1 id="confirmation-title">{title}</h1>
    <p id="confirmation-message">{message}</p>
  </div>
  <div class="sheet__actions">
    <button bind:this={cancelButton} type="button" disabled={pending} onclick={onCancel}>
      Cancel
    </button>
    <button class="sheet__confirm" type="button" disabled={pending} onclick={onConfirm}>
      {pending ? 'Resetting…' : confirmLabel}
    </button>
  </div>
</Sheet>

<style>
  :global(.sheet.confirmation-sheet) {
    --sheet-tone: var(--meter-critical);
    display: grid;
    grid-template-columns: 30px 1fr;
    gap: 0 10px;
  }

  .confirmation-sheet__icon {
    display: grid;
    width: 30px;
    height: 30px;
    border-radius: 9px;
    color: var(--meter-critical);
    background: color-mix(in srgb, var(--meter-critical) 13%, transparent);
    place-items: center;
  }

  .confirmation-sheet__copy {
    min-width: 0;
    padding-top: 1px;
  }

  :global(.sheet.confirmation-sheet) h1 {
    margin: 0 0 5px;
  }

  .sheet__actions {
    grid-column: 1 / -1;
    margin-top: 16px;
  }

  .sheet__actions button {
    transition:
      background-color 120ms ease,
      border-color 120ms ease,
      box-shadow 120ms ease,
      transform 90ms ease;
  }
</style>
