<script lang="ts">
  import Button from "./Button.svelte";
  import FlipDisplay from "./FlipDisplay.svelte";
  import type { Timer } from "./timer.svelte";

  let { timer }: { timer: Timer } = $props();

  /** Handles keys for digit entry. Returns true if the key was consumed. */
  export function handleKey(e: KeyboardEvent): boolean {
    if (timer.state !== "editing") return false;
    if (/^[0-9]$/.test(e.key)) timer.typeDigit(e.key);
    else if (e.key === "Backspace") timer.backspace();
    else if (e.key === "Enter") timer.confirmEntry();
    else if (e.key === "Escape") timer.cancelEntry();
    else return false;
    return true;
  }
</script>

<div class="view">
  <FlipDisplay
    text={timer.text}
    color={timer.state === "editing" ? "#4da3ff" : undefined}
    maxHeight="55vh"
  />
  <div class="buttons">
    <Button onclick={() => timer.startPause()} disabled={!timer.startEnabled}>
      {timer.startLabel}
    </Button>
    <Button onclick={() => timer.setReset()} disabled={!timer.setEnabled}>
      {timer.setLabel}
    </Button>
  </div>
</div>

<style>
  .view {
    /* Click-through, so the window can be dragged on the digits and around
       the buttons (data-tauri-drag-region only reacts to <main> itself). */
    pointer-events: none;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6vh;
  }
  .buttons {
    display: flex;
    gap: 1em;
  }
</style>
