<!-- Overlay with the mode buttons and a close button, shown while the mouse is active. -->
<script lang="ts">
  import Button from "./Button.svelte";
  import { MODES, type Mode } from "./mode";

  let {
    mode = $bindable(),
    visible,
    hovered = $bindable(false),
    onclose,
  }: { mode: Mode; visible: boolean; hovered?: boolean; onclose: () => void } = $props();
</script>

<!-- The strip itself ignores the mouse, so the window can still be dragged between the buttons. -->
<nav class={{ visible }}>
  <div
    class="panel modes"
    role="toolbar"
    tabindex="-1"
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
  >
    {#each MODES as m (m)}
      <Button active={mode === m} onclick={() => (mode = m)}>{m}</Button>
    {/each}
  </div>

  <button
    type="button"
    class="panel close"
    tabindex="-1"
    title="Close (q)"
    aria-label="Close"
    onclick={onclose}
    onmousedown={(e) => e.preventDefault()}
    onmouseenter={() => (hovered = true)}
    onmouseleave={() => (hovered = false)}
  >
    <svg viewBox="0 0 10 10"><path d="M1 1 9 9M9 1 1 9" /></svg>
  </button>
</nav>

<style>
  nav {
    position: fixed;
    top: 1em;
    left: 1em;
    right: 1em;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    /* Shrink with narrow windows so all buttons stay visible. */
    font-size: min(1em, max(10px, 2.8vw));
    opacity: 0;
    pointer-events: none;
    transition: opacity 0.3s;
    z-index: 10;
  }
  nav.visible {
    opacity: 1;
  }
  nav.visible > * {
    pointer-events: auto;
  }

  .panel {
    background: rgba(20, 20, 20, 0.85);
    border: 1px solid #333;
    border-radius: 0.6em;
  }

  .modes {
    grid-column: 2;
    display: flex;
    gap: 0.5em;
    padding: 0.5em;
  }

  .close {
    grid-column: 3;
    justify-self: end;
    width: 2.6em;
    height: 2.6em;
    padding: 0.75em;
    color: #aaa;
    cursor: pointer;
    transition:
      background 0.15s,
      color 0.15s;
  }
  .close:hover {
    background: #c42b1c;
    border-color: #c42b1c;
    color: #fff;
  }
  .close svg {
    display: block;
    width: 100%;
    height: 100%;
    stroke: currentColor;
    stroke-width: 1.4;
    stroke-linecap: round;
  }
</style>
