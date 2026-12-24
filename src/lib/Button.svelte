<!--
  Button that never takes keyboard focus, so Enter/Space typed later
  do not accidentally trigger it again.
-->
<script lang="ts">
  import type { Snippet } from "svelte";

  let {
    onclick,
    disabled = false,
    active = false,
    children,
  }: {
    onclick: () => void;
    disabled?: boolean;
    active?: boolean;
    children: Snippet;
  } = $props();
</script>

<button
  type="button"
  tabindex="-1"
  class={{ active }}
  {disabled}
  {onclick}
  onmousedown={(e) => e.preventDefault()}
>
  {@render children()}
</button>

<style>
  button {
    /* Clickable even inside click-through containers. */
    pointer-events: auto;
    min-width: 7em;
    padding: 0.5em 1.2em;
    font: inherit;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: #ddd;
    background: #262626;
    border: 1px solid #3a3a3a;
    border-radius: 0.4em;
    cursor: pointer;
    transition:
      background 0.15s,
      color 0.15s;
  }
  button:hover:not(:disabled) {
    background: #333;
    color: #fff;
  }
  button.active {
    background: #4da3ff;
    border-color: #4da3ff;
    color: #111;
  }
  button:disabled {
    color: #666;
    cursor: default;
  }
</style>
