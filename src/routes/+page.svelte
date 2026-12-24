<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import FlipDisplay from "#lib/FlipDisplay.svelte";
  import ModeBar from "#lib/ModeBar.svelte";
  import type { Mode } from "#lib/mode.ts";
  import { runCommand, type CommandTarget } from "#lib/commands.ts";
  import TimerView from "#lib/TimerView.svelte";
  import { Timer } from "#lib/timer.svelte.ts";
  import StopwatchView from "#lib/StopwatchView.svelte";
  import { Stopwatch } from "#lib/stopwatch.svelte.ts";
  import { formatClock } from "#lib/time.ts";

  const appWindow = getCurrentWindow();
  /** Hide the mode overlay (and the cursor) after this much mouse inactivity. */
  const OVERLAY_TIMEOUT_MS = 2500;

  let mode = $state<Mode>("clock");
  let now = $state(new Date());
  let clockText = $derived(formatClock(now));

  // Live here, so they keep running while another mode is shown.
  const timer = new Timer();
  const stopwatch = new Stopwatch();
  let timerView = $state<TimerView>();

  let overlayVisible = $state(false);
  let overlayHovered = $state(false);
  let overlayTimer: ReturnType<typeof setTimeout> | undefined;

  const commandTarget: CommandTarget = {
    get mode() {
      return mode;
    },
    setMode: (m) => (mode = m),
    timer,
    stopwatch,
    setFullscreen: (on) => void appWindow.setFullscreen(on),
    setAlwaysOnTop: (on) => void appWindow.setAlwaysOnTop(on),
    quit: () => void appWindow.close(),
  };

  /** Receives command lines from the control pipe and the command line, in order. */
  async function subscribeCommands() {
    let ready = false;
    const early: string[] = [];
    const unlisten = await listen<string>("command", (e) => {
      if (ready) runCommand(e.payload, commandTarget);
      else early.push(e.payload);
    });
    const pending = await invoke<string[]>("take_pending_commands");
    for (const line of [...pending, ...early]) runCommand(line, commandTarget);
    ready = true;
    return unlisten;
  }

  onMount(() => {
    const id = setInterval(() => {
      now = new Date();
      timer.tick();
      stopwatch.tick();
    }, 50);
    const unsubscribe = subscribeCommands();
    return () => {
      clearInterval(id);
      clearTimeout(overlayTimer);
      void unsubscribe.then((unlisten) => unlisten());
    };
  });

  function showOverlay() {
    overlayVisible = true;
    clearTimeout(overlayTimer);
    overlayTimer = setTimeout(function hide() {
      if (overlayHovered) overlayTimer = setTimeout(hide, OVERLAY_TIMEOUT_MS);
      else overlayVisible = false;
    }, OVERLAY_TIMEOUT_MS);
  }

  function hideOverlay() {
    clearTimeout(overlayTimer);
    overlayVisible = false;
    overlayHovered = false;
  }

  async function toggleFullscreen() {
    await appWindow.setFullscreen(!(await appWindow.isFullscreen()));
  }

  async function toggleDecorations() {
    await appWindow.setDecorations(!(await appWindow.isDecorated()));
  }

  async function toggleAlwaysOnTop() {
    await appWindow.setAlwaysOnTop(!(await appWindow.isAlwaysOnTop()));
  }

  async function onKeydown(e: KeyboardEvent) {
    if (mode === "timer" && timerView?.handleKey(e)) {
      e.preventDefault();
      return;
    }
    switch (e.key) {
      case "F11":
      case "f":
        e.preventDefault();
        await toggleFullscreen();
        break;
      case "Escape":
        if (await appWindow.isFullscreen()) await appWindow.setFullscreen(false);
        break;
      case "b":
        await toggleDecorations();
        break;
      case "t":
        await toggleAlwaysOnTop();
        break;
      case "q":
        await appWindow.close();
        break;
    }
  }
</script>

<svelte:window onkeydown={onKeydown} onmousemove={showOverlay} />
<svelte:body onmouseleave={hideOverlay} />

<ModeBar
  bind:mode
  bind:hovered={overlayHovered}
  visible={overlayVisible}
  onclose={() => appWindow.close()}
/>

<!-- The background is a drag region, so the borderless window can be moved. -->
<main data-tauri-drag-region class={{ "hide-cursor": !overlayVisible }}>
  {#if mode === "clock"}
    <FlipDisplay text={clockText} />
  {:else if mode === "timer"}
    <TimerView bind:this={timerView} {timer} />
  {:else}
    <StopwatchView {stopwatch} />
  {/if}
</main>

<style>
  :global(html, body) {
    margin: 0;
    height: 100%;
    background: #111;
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
    cursor: default;
    font-family: system-ui, sans-serif;
    font-size: clamp(12px, 2.2vmin, 26px);
  }

  main {
    height: 100vh;
    display: flex;
    align-items: center;
    justify-content: center;
  }
  main.hide-cursor,
  main.hide-cursor :global(*) {
    cursor: none;
  }
</style>
