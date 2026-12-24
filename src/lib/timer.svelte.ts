import { formatHMS } from "./time";

/**
 * Countdown timer state machine.
 *
 *   idle    --start-->    running --pause-->  paused --continue--> running
 *   idle    --set-->      editing --enter/set--> idle
 *   running --reset-->    running (restarted from the set value)
 *   paused  --reset-->    idle
 *   running --reaches 0--> ended --reset--> idle
 */
export type TimerState = "idle" | "editing" | "running" | "paused" | "ended";

/** Number of digits to type in edit mode (HHMMSS). */
export const ENTRY_LENGTH = 6;

/** Placeholder shown for digits not yet entered. */
const PLACEHOLDER = "\u2212";

const STORAGE_KEY = "roloi.timer.seconds";
const DEFAULT_SECONDS = 5 * 60;
const MAX_SECONDS = 100 * 3600 - 1;

function loadSetSeconds(): number {
  try {
    const v = Number(localStorage.getItem(STORAGE_KEY));
    if (Number.isInteger(v) && v > 0 && v <= MAX_SECONDS) return v;
  } catch {
    // localStorage unavailable, use default
  }
  return DEFAULT_SECONDS;
}

function saveSetSeconds(seconds: number) {
  try {
    localStorage.setItem(STORAGE_KEY, String(seconds));
  } catch {
    // ignore
  }
}

export class Timer {
  state = $state<TimerState>("idle");
  /** The last set countdown duration in seconds. */
  setSeconds = $state(loadSetSeconds());
  /** Digits typed so far in edit mode. */
  entry = $state("");

  /** Remaining time, valid while not running. */
  #remainingMs = $state(0);
  /** Deadline (performance.now() based) while running. */
  #endAt = $state(0);
  /** Current monotonic time, updated by tick(). */
  #now = $state(performance.now());

  constructor() {
    this.#remainingMs = this.setSeconds * 1000;
  }

  remainingMs = $derived(
    this.state === "running" ? Math.max(0, this.#endAt - this.#now) : this.#remainingMs,
  );

  /** Text for the flip display. */
  text = $derived.by(() => {
    if (this.state === "editing") {
      const d = this.entry.padEnd(ENTRY_LENGTH, PLACEHOLDER);
      return `${d.slice(0, 2)}:${d.slice(2, 4)}:${d.slice(4, 6)}`;
    }
    // Round up, so the display shows 00:00:00 only when the time is over.
    return formatHMS(Math.ceil(this.remainingMs / 1000));
  });

  startLabel = $derived(
    { idle: "start", editing: "start", running: "pause", paused: "continue", ended: "ended" }[
      this.state
    ],
  );

  startEnabled = $derived(
    this.state === "running" ||
      this.state === "paused" ||
      (this.state === "idle" && this.#remainingMs > 0),
  );

  setLabel = $derived(this.state === "idle" || this.state === "editing" ? "set" : "reset");

  setEnabled = $derived(this.state !== "editing" || this.entry.length === ENTRY_LENGTH);

  /** Advance the clock; call this regularly. */
  tick(now = performance.now()) {
    this.#now = now;
    if (this.state === "running" && now >= this.#endAt) {
      this.#remainingMs = 0;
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
        if (this.#remainingMs <= 0) return;
        this.#endAt = now + this.#remainingMs;
        this.state = "running";
        break;
      case "running":
        this.#remainingMs = Math.max(0, this.#endAt - now);
        this.state = "paused";
        break;
    }
  }

  /** The set / reset button. */
  setReset() {
    switch (this.state) {
      case "idle":
        this.entry = "";
        this.state = "editing";
        break;
      case "editing":
        this.confirmEntry();
        break;
      case "running": {
        const now = performance.now();
        this.#now = now;
        this.#endAt = now + this.setSeconds * 1000;
        break;
      }
      case "paused":
      case "ended":
        this.#remainingMs = this.setSeconds * 1000;
        this.state = "idle";
        break;
    }
  }

  /** Set a new duration directly (stops the timer). */
  setDuration(seconds: number) {
    this.setSeconds = Math.min(MAX_SECONDS, Math.max(0, Math.floor(seconds)));
    saveSetSeconds(this.setSeconds);
    this.#remainingMs = this.setSeconds * 1000;
    this.state = "idle";
  }

  /** Start or continue; does nothing if already running or ended. */
  start() {
    this.cancelEntry();
    if (this.state === "idle" || this.state === "paused") this.startPause();
  }

  pause() {
    if (this.state === "running") this.startPause();
  }

  /** Back to the set value (keeps running if running), like the reset button. */
  reset() {
    this.cancelEntry();
    if (this.state !== "idle") this.setReset();
  }

  /** Append a typed digit in edit mode. Tens of minutes/seconds must be 0-5. */
  typeDigit(digit: string) {
    if (this.state !== "editing" || this.entry.length >= ENTRY_LENGTH) return;
    const pos = this.entry.length;
    if ((pos === 2 || pos === 4) && digit > "5") return;
    this.entry += digit;
  }

  backspace() {
    if (this.state === "editing") this.entry = this.entry.slice(0, -1);
  }

  confirmEntry() {
    if (this.state !== "editing" || this.entry.length !== ENTRY_LENGTH) return;
    const h = Number(this.entry.slice(0, 2));
    const m = Number(this.entry.slice(2, 4));
    const s = Number(this.entry.slice(4, 6));
    this.setSeconds = h * 3600 + m * 60 + s;
    saveSetSeconds(this.setSeconds);
    this.#remainingMs = this.setSeconds * 1000;
    this.state = "idle";
  }

  /** Leave edit mode without changing the set value. */
  cancelEntry() {
    if (this.state === "editing") this.state = "idle";
  }
}
