<script lang="ts">
  import { onMount, tick } from 'svelte';
  import Sheet from './Sheet.svelte';

  interface Props {
    initialValue: string;
    onRename: (name: string) => void;
    onCancel: () => void;
  }

  let { initialValue, onRename, onCancel }: Props = $props();
  let draft = $state('');
  let input = $state<HTMLInputElement>();

  onMount(() => {
    draft = initialValue;
    void tick().then(() => {
      input?.focus();
      input?.select();
    });
  });
</script>

<Sheet
  class="rename-sheet"
  role="dialog"
  labelledby="rename-title"
  describedby="rename-message"
  {onCancel}
>
  <form
    onsubmit={(event) => {
      event.preventDefault();
      onRename(draft);
    }}
  >
    <h1 id="rename-title">Rename Card</h1>
    <input
      bind:this={input}
      bind:value={draft}
      type="text"
      maxlength="48"
      placeholder="Name"
      aria-label="Name"
    >
    <p id="rename-message">Leave the name empty to go back to the default.</p>
    <div class="sheet__actions">
      <button type="button" onclick={onCancel}>Cancel</button>
      <button class="sheet__confirm" type="submit">Rename</button>
    </div>
  </form>
</Sheet>

<style>
  :global(.sheet.rename-sheet) {
    --sheet-tone: var(--accent);
  }

  form {
    display: grid;
    gap: 10px;
  }

  input {
    width: 100%;
    min-width: 0;
    box-sizing: border-box;
    padding: 7px 9px;
    border: 1px solid var(--separator);
    border-radius: 8px;
    outline: none;
    color: var(--text);
    background: var(--card);
    font: inherit;
    font-size: 12px;
  }

  input:focus {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px color-mix(in srgb, var(--accent) 20%, transparent);
  }

  :global(.sheet.rename-sheet) p {
    margin: -2px 0 0;
  }

  .sheet__actions {
    margin-top: 6px;
  }
</style>
