<script lang="ts">
  import Button from "./Button.svelte";
  import FlipDisplay from "./FlipDisplay.svelte";
  import type { Stopwatch } from "./stopwatch.svelte";

  let { stopwatch }: { stopwatch: Stopwatch } = $props();
</script>

<div class="view">
  <FlipDisplay text={stopwatch.text} staticTail={1} maxHeight="55vh" />
  <div class="buttons">
    <Button onclick={() => stopwatch.startPause()} disabled={!stopwatch.startEnabled}>
      {stopwatch.startLabel}
    </Button>
    <Button onclick={() => stopwatch.reset()} disabled={!stopwatch.resetEnabled}>reset</Button>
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
