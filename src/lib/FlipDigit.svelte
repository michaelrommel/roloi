<!--
  A single flip-clock card.

  When `value` changes, the upper half of the old value falls down
  (accelerating like under gravity) and the lower half lands with a small
  bounce. Sizing is done in em: the card is 1em high, so the parent
  controls the size via font-size.
-->
<script lang="ts">
  let {
    value,
    half = 150,
    lower = 350,
    animate = true,
  }: {
    value: string;
    /** Duration of the upper half falling down, in ms. */
    half?: number;
    /**
     * Duration of the lower half including its bounce, in ms.
     * The keyframes split it 150 falling / 100 bounce up / 100 bounce down.
     */
    lower?: number;
    /** If false, the value changes instantly. */
    animate?: boolean;
  } = $props();

  // The value currently shown and the one we are flipping away from.
  let current = $state("");
  let previous = $state("");
  // Incremented on every change; re-keys the flaps so the CSS animation restarts.
  let flips = $state(0);

  $effect.pre(() => {
    const next = value;
    if (current === "") {
      current = next;
      previous = next;
    } else if (next !== current) {
      previous = animate ? current : next;
      current = next;
      if (animate) flips += 1;
    }
  });
</script>

<div class="card" style:--half="{half}ms" style:--lower="{lower}ms">
  <!-- Static halves: new value on top, old value at the bottom. -->
  <div class="half top"><span>{current}</span></div>
  <div class="half bottom"><span>{previous}</span></div>

  <!-- Moving flaps: old top folds down, then new bottom unfolds over the old bottom. -->
  {#key flips}
    {#if flips > 0 && animate}
      <div class="half top flap-top"><span>{previous}</span></div>
      <div class="half bottom flap-bottom"><span>{current}</span></div>
    {/if}
  {/key}
</div>

<style>
  .card {
    position: relative;
    width: 0.68em;
    height: 1em;
    perspective: 3em;
    flex: none;
  }

  /* Hinge line across the middle. */
  .card::after {
    content: "";
    position: absolute;
    left: 0;
    right: 0;
    top: calc(50% - 0.006em);
    height: 0.012em;
    background: #000;
    z-index: 3;
  }

  .half {
    position: absolute;
    left: 0;
    right: 0;
    height: 50%;
    overflow: hidden;
    background: #222;
    color: var(--digit-color, #e8e8e8);
    transition: color 0.2s;
    backface-visibility: hidden;
  }

  .half span {
    position: absolute;
    left: 0;
    right: 0;
    height: 200%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 0.82em;
    font-weight: 700;
    font-family: "Helvetica Neue", "Arial Narrow", Arial, sans-serif;
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }

  .top {
    top: 0;
    border-radius: 0.06em 0.06em 0 0;
    transform-origin: 50% 100%;
    background: linear-gradient(#262626, #1e1e1e);
  }
  .top span {
    top: 0;
  }

  .bottom {
    bottom: 0;
    border-radius: 0 0 0.06em 0.06em;
    transform-origin: 50% 0;
  }
  .bottom span {
    bottom: 0;
  }

  .flap-top {
    z-index: 2;
    /* Starts from rest and accelerates. */
    animation: flip-top var(--half) cubic-bezier(0.5, 0, 0.8, 0.5) both;
  }

  .flap-bottom {
    z-index: 2;
    /* Falling until 42.86%, bounce up until 71.43%, then back down. */
    animation: flip-bottom var(--lower) linear var(--half) both;
  }

  @keyframes flip-top {
    from {
      transform: rotateX(0deg);
      filter: brightness(1);
    }
    to {
      transform: rotateX(-90deg);
      filter: brightness(0.6);
    }
  }

  @keyframes flip-bottom {
    0% {
      transform: rotateX(90deg);
      filter: brightness(0.6);
      /* Continues with the speed of the top half and still accelerates. */
      animation-timing-function: cubic-bezier(0.3, 0.3, 0.8, 0.6);
    }
    42.86% {
      transform: rotateX(0deg);
      filter: brightness(1);
      animation-timing-function: cubic-bezier(0.2, 0.6, 0.4, 1);
    }
    71.43% {
      transform: rotateX(25deg);
      animation-timing-function: cubic-bezier(0.6, 0, 0.8, 0.4);
    }
    100% {
      transform: rotateX(0deg);
      filter: brightness(1);
    }
  }
</style>
