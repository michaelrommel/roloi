mod cli;
mod console;
mod control;

use std::sync::{Arc, Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, RunEvent};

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
    let cli = cli::parse(&control::describe());
    if cli.send {
        if let Err(e) = control::send_or_explain(&cli.words.join(" ")) {
            console::print_text(&format!("roloi: {e}\n"), true);
            std::process::exit(1);
        }
        return;
    }

    // Already running? Then just forward the words.
    let line = cli.words.join(" ");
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
