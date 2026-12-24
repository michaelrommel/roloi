mod control;

use std::sync::{Arc, Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

const USAGE: &str = "\
Flip-clock style clock, timer and stopwatch.

Usage:
  roloi [WORDS...]          start roloi (or pass WORDS to the running instance)
  roloi --send WORDS...     pass WORDS to the running instance, fail if none runs
  roloi --help

WORDS are executed left to right:
  clock | timer | stopwatch   switch mode
  start | pause | reset       control timer/stopwatch of the current mode
  set [[HH:]MM:]SS            set the timer duration
  fullscreen | windowed       change the window
  quit                        close roloi

Example:
  roloi --send stopwatch reset start
";

/// Command lines received before the frontend is ready to listen.
#[derive(Default)]
struct Inbox {
    ready: bool,
    pending: Vec<String>,
}

/// Passes a command line to the frontend, or queues it until the frontend is ready.
fn deliver(app: &AppHandle, line: String) {
    let inbox = app.state::<Mutex<Inbox>>();
    let mut inbox = inbox.lock().unwrap_or_else(PoisonError::into_inner);
    if inbox.ready {
        let _ = app.emit("command", line);
    } else {
        inbox.pending.push(line);
    }
}

/// Called once by the frontend after it subscribed to "command" events.
#[tauri::command]
fn take_pending_commands(inbox: tauri::State<'_, Mutex<Inbox>>) -> Vec<String> {
    let mut inbox = inbox.lock().unwrap_or_else(PoisonError::into_inner);
    inbox.ready = true;
    std::mem::take(&mut inbox.pending)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("-h" | "--help") => {
            print!("{USAGE}");
            return;
        }
        Some("--send") => {
            if args.len() < 2 {
                eprintln!("roloi: --send needs at least one word\n\n{USAGE}");
                std::process::exit(2);
            }
            if let Err(e) = control::send_or_explain(&args[1..].join(" ")) {
                eprintln!("roloi: {e}");
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }

    // Already running? Then just forward the words.
    let line = args.join(" ");
    if let Ok(true) = control::send(&line) {
        return;
    }

    let mut inbox = Inbox::default();
    if !line.trim().is_empty() {
        inbox.pending.push(line);
    }

    tauri::Builder::default()
        .manage(Mutex::new(inbox))
        .invoke_handler(tauri::generate_handler![take_pending_commands])
        .setup(|app| {
            let handle = app.handle().clone();
            if let Err(e) = control::serve(Arc::new(move |line| deliver(&handle, line))) {
                eprintln!("roloi: cannot open control pipe {}: {e}", control::describe());
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|_, event| {
            if let RunEvent::Exit = event {
                control::cleanup();
            }
        });
}
