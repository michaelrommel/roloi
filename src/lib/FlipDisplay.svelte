<!--
  Renders a string like "12:34:56" as flip cards. Digits (and other
  characters) become cards, ":" and "." become separators. The display
  scales to fill the available width/height.
-->
<script lang="ts">
  import FlipDigit from "./FlipDigit.svelte";

  let {
    text,
    half = 150,
    staticTail = 0,
    color,
    maxHeight = "70vh",
  }: {
    text: string;
    /** Duration of each half of the flip in ms. */
    half?: number;
    /** Number of trailing cards that change without animation. */
    staticTail?: number;
    /** Digit colour, defaults to white. */
    color?: string;
    /** Upper limit for the card height (any CSS length). */
    maxHeight?: string;
  } = $props();

  const isSeparator = (c: string) => c === ":" || c === ".";

  let chars = $derived([...text]);
  let cardCount = $derived(chars.filter((c) => !isSeparator(c)).length);

  /** Card index (separators not counted) for each character. */
  let cardIndex = $derived.by(() => {
    let n = 0;
    return chars.map((c) => (isSeparator(c) ? -1 : n++));
  });

  // Width of the whole display in em (card height = 1em), used for scaling.
  let widthEm = $derived(
    chars.reduce((w, c) => w + (isSeparator(c) ? 0.3 : 0.72), 0),
  );
  let fontSize = $derived(`min(${(92 / widthEm).toFixed(2)}vw, ${maxHeight})`);
</script>

<div class="display" style:font-size={fontSize} style:--digit-color={color}>
  {#each chars as c, i (i)}
    {#if isSeparator(c)}
      <div class={["sep", { dot: c === "." }]}><i></i><i></i></div>
    {:else}
      <FlipDigit value={c} {half} animate={cardIndex[i] < cardCount - staticTail} />
    {/if}
  {/each}
</div>

<style>
  .display {
    display: flex;
    align-items: center;
    gap: 0.04em;
    pointer-events: none;
  }

  .sep {
    width: 0.26em;
    height: 1em;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.22em;
  }
  .sep i {
    width: 0.08em;
    height: 0.08em;
    border-radius: 50%;
    background: #555;
  }
  .sep.dot {
    justify-content: flex-end;
    padding-bottom: 0.1em;
    box-sizing: border-box;
  }
  .sep.dot i:first-child {
    display: none;
  }
</style>
