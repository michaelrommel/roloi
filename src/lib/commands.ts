import { MODES, type Mode } from "./mode";
import type { Stopwatch } from "./stopwatch.svelte";
import type { Timer } from "./timer.svelte";

/** What a command line can act on. */
export interface CommandTarget {
  readonly mode: Mode;
  setMode(mode: Mode): void;
  timer: Timer;
  stopwatch: Stopwatch;
  setFullscreen(on: boolean): void;
  setAlwaysOnTop(on: boolean): void;
  quit(): void;
}

/** Parses "[[HH:]MM:]SS" into seconds. */
export function parseDuration(text: string | undefined): number | undefined {
  if (!text || !/^\d+(:\d+){0,2}$/.test(text)) return undefined;
  return text.split(":").reduce((total, part) => total * 60 + Number(part), 0);
}

/**
 * Executes the words of a command line from left to right, e.g.
 * "stopwatch reset start" or "timer set 5:00 start". Unknown words are skipped.
 */
export function runCommand(line: string, target: CommandTarget) {
  const words = line.trim().toLowerCase().split(/\s+/).filter(Boolean);
  for (let i = 0; i < words.length; i++) {
    const word = words[i];
    switch (word) {
      case "clock":
      case "timer":
      case "stopwatch":
        target.setMode(word);
        break;
      case "start":
      case "pause":
      case "reset":
        if (target.mode === "timer") target.timer[word]();
        else if (target.mode === "stopwatch") target.stopwatch[word]();
        else console.warn(`roloi: "${word}" has no effect in clock mode`);
        break;
      case "set": {
        const seconds = parseDuration(words[i + 1]);
        if (seconds === undefined) {
          console.warn(`roloi: "set" needs a duration [[HH:]MM:]SS, got "${words[i + 1] ?? ""}"`);
        } else {
          i += 1;
          target.timer.setDuration(seconds);
        }
        break;
      }
      case "fullscreen":
        target.setFullscreen(true);
        break;
      case "windowed":
        target.setFullscreen(false);
        break;
      case "ontop":
        target.setAlwaysOnTop(true);
        break;
      case "notontop":
        target.setAlwaysOnTop(false);
        break;
      case "quit":
        target.quit();
        return;
      default:
        console.warn(`roloi: unknown command word "${word}" (known: ${MODES.join(", ")}, start, pause, reset, set, fullscreen, windowed, ontop, notontop, quit)`);
    }
  }
}
