# roloi

A simple flip-clock style clock, timer and stopwatch built with Tauri 2 + SvelteKit (Svelte 5) + TypeScript.

## Screenshots

### Clock Mode

Normal clock display

![Clock Mode](./assets/SCR-20261224-qsnq.jpeg)

Display with mode buttons on hover

![Clock Mode Overlay](./assets/SCR-20261224-qtdt.jpeg)

### Timer Mode

Running timer

![Timer Mode](./assets/SCR-20261224-qtrp.jpeg)

Setting the timer

![Timer Set Mode](./assets/SCR-20261224-qtla.jpeg)

### Stopwatch Mode

Running stopwatch 

![Stopwatch Mode](./assets/SCR-20261224-qtww.jpeg)

## Development

```sh
npm install
npm run tauri dev
```

## Build

```sh
npm run tauri build
```

### Linux

```sh
npm run build:linux     # -> dist/linux/roloi (single file, no package)
```

Requires Node.js, Rust and the [Tauri system dependencies](https://tauri.app/start/prerequisites/#linux)
(WebKitGTK 4.1, GTK 3).

On Wayland, roloi runs through XWayland if available, because Wayland does not let
a window keep itself above others. Set `GDK_BACKEND=wayland` to run natively, without always on top.

### Windows .exe from WSL2 / Linux

```sh
npm run build:win       # MSVC target via cargo-xwin -> dist/windows-msvc/roloi.exe (single file)
npm run build:win-gnu   # MinGW target -> dist/windows-gnu/roloi.exe + WebView2Loader.dll
```

Prefer the MSVC build: it is a single self-contained exe. The GNU build needs
`WebView2Loader.dll` next to the exe. Both need the WebView2 runtime, which is
preinstalled on Windows 10/11.

Requirements: rust targets `x86_64-pc-windows-msvc` / `x86_64-pc-windows-gnu`,
`cargo-xwin`, `lld`, `llvm` (for MSVC) and `mingw-w64` (for GNU).
No installer is built (`--no-bundle`): the NSIS installer needs NSIS >= 3.09.

Start the MSVC build from WSL, detached (the shell prompt returns immediately):

```sh
npm run start:win
```

## Icon

The app icon is drawn in `app-icon.svg`. After editing it, regenerate all icon sizes and the favicon with:

```sh
npm run icons
```

## Keys

`roloi --help` lists all command words, keys and mouse actions.

| Key          | Action                     |
|--------------|----------------------------|
| `F11` / `f`  | Toggle fullscreen          |
| `Esc`        | Leave fullscreen           |
| `b`          | Toggle window borders      |
| `t`          | Toggle always on top       |
| `q`          | Quit                       |

The window starts without borders and always on top; drag it anywhere on the background, double-click to maximize.
Moving the mouse shows an overlay with the mode buttons and a close button (×).

## Remote control

A running roloi reads command lines from a pipe. Words are executed left to right:

| Word                          | Effect                                      |
|-------------------------------|---------------------------------------------|
| `clock`, `timer`, `stopwatch` | switch mode                                 |
| `start`, `pause`, `reset`     | act on the timer/stopwatch of the current mode |
| `set [[HH:]MM:]SS`            | set the timer duration (`set 90`, `set 5:00`) |
| `fullscreen`, `windowed`      | change the window                           |
| `ontop`, `notontop`           | keep the window above others, or not        |
| `quit`                        | close roloi                                 |

```sh
roloi --send stopwatch reset start   # fails with exit code 1 if roloi is not running
roloi stopwatch start                # starts roloi, or forwards the words if it already runs
```

Or write directly into the pipe:

- Windows: `echo stopwatch reset start > \\.\pipe\roloi` (cmd)
- Linux: `echo stopwatch reset start > $XDG_RUNTIME_DIR/roloi.fifo`
- macOS: `echo stopwatch reset start > $TMPDIR/roloi.fifo`

From WSL use `roloi.exe --send ...`, Windows pipes are not reachable from WSL2 directly.

## Layout

- `src/lib/FlipDigit.svelte` - single animated flip card
- `src/lib/FlipDisplay.svelte` - renders a string like `12:34:56` as flip cards, scales to the window
- `src/lib/timer.svelte.ts`, `src/lib/stopwatch.svelte.ts` - timer/stopwatch logic
- `src/lib/commands.ts` - interpreter for the remote control words
- `src/routes/+page.svelte` - the app
- `src-tauri/src/control.rs` - control pipe (named pipe on Windows, FIFO on Unix)
- `src-tauri/` - Rust shell (window config in `tauri.conf.json`)

## Releasing

```sh
scripts/bump.sh patch      # or minor, major, or an explicit X.Y.Z
git push --follow-tags
```

The script updates the version in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml` and
`Cargo.lock` (Tauri takes its version from `Cargo.toml`), then creates a commit and a tag `vX.Y.Z`.

## License

[MIT](LICENSE) © 2026 Michael Rommel
