import { formatHMS } from "./time";

/**
 * Stopwatch state machine, counting up from zero.
 *
 *   idle    --start-->   running --pause--> paused --continue--> running
 *   running --reset-->   running (restarted from zero)
 *   paused  --reset-->   idle
 *   running --reaches 99:59:59.9--> ended --reset--> idle
 */
export type StopwatchState = "idle" | "running" | "paused" | "ended";

/** Largest value the HH:MM:SS.t display can show. */
const MAX_MS = 100 * 3600 * 1000 - 100;

export class Stopwatch {
  state = $state<StopwatchState>("idle");

  /** Elapsed time, valid while not running. */
  #elapsedMs = $state(0);
  /** performance.now() at which the elapsed time was zero, while running. */
  #startAt = $state(0);
  /** Current monotonic time, updated by tick(). */
  #now = $state(performance.now());

  elapsedMs = $derived(
    this.state === "running" ? Math.min(MAX_MS, this.#now - this.#startAt) : this.#elapsedMs,
  );

  /** "HH:MM:SS.t" */
  text = $derived(
    `${formatHMS(this.elapsedMs / 1000)}.${Math.floor(this.elapsedMs / 100) % 10}`,
  );

  startLabel = $derived(
    { idle: "start", running: "pause", paused: "continue", ended: "ended" }[this.state],
  );

  startEnabled = $derived(this.state !== "ended");

  resetEnabled = $derived(this.state !== "idle");

  /** Advance the clock; call this regularly. */
  tick(now = performance.now()) {
    this.#now = now;
    if (this.state === "running" && now - this.#startAt >= MAX_MS) {
      this.#elapsedMs = MAX_MS;
      this.state = "ended";
    }
  }

  /** The start / pause / continue button. */
  startPause() {
    const now = performance.now();
    this.#now = now;
    switch (this.state) {
      case "idle":
      case "paused":
        this.#startAt = now - this.#elapsedMs;
        this.state = "running";
        break;
      case "running":
        this.#elapsedMs = Math.min(MAX_MS, now - this.#startAt);
        this.state = "paused";
        break;
    }
  }

  /** Start or continue; does nothing if already running. */
  start() {
    if (this.state === "idle" || this.state === "paused") this.startPause();
  }

  pause() {
    if (this.state === "running") this.startPause();
  }

  /** The reset button. */
  reset() {
    const now = performance.now();
    this.#now = now;
    if (this.state === "running") {
      this.#startAt = now;
    } else {
      this.#elapsedMs = 0;
      this.state = "idle";
    }
  }
}
