//! Console output for Windows release builds.
//!
//! These are GUI programs without a console, so `roloi --help` started from
//! cmd or PowerShell would print nothing. Before printing, we attach to the
//! console of the parent shell. Output redirected to a file or pipe (e.g. from
//! WSL) already has valid handles and is left alone.

/// Makes stdout/stderr reach the parent shell's console, if there is one.
#[cfg(windows)]
pub fn attach_parent_console() {
    use std::fs::OpenOptions;
    use std::os::windows::io::IntoRawHandle;
    use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE,
        STD_OUTPUT_HANDLE, SetStdHandle,
    };

    let missing = |id: STD_HANDLE| {
        // SAFETY: GetStdHandle has no preconditions.
        let handle = unsafe { GetStdHandle(id) };
        handle.is_null() || handle == INVALID_HANDLE_VALUE
    };
    if !missing(STD_OUTPUT_HANDLE) {
        return;
    }
    // SAFETY: AttachConsole has no pointer arguments.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } == 0 {
        return;
    }
    for id in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
        if missing(id)
            && let Ok(conout) = OpenOptions::new().read(true).write(true).open("CONOUT$")
        {
            // SAFETY: the handle is valid and intentionally leaked as the new std handle.
            unsafe { SetStdHandle(id, conout.into_raw_handle()) };
        }
    }
    // The shell does not wait for GUI programs and has already printed its
    // prompt, so start on a fresh line.
    print!("\r\n");
}

#[cfg(not(windows))]
pub fn attach_parent_console() {}

/// Prints text for the user, with Windows line endings on Windows.
///
/// WSL switches the terminal to raw mode while a Windows program runs, so a
/// bare "\n" would not return to the start of the line there.
pub fn print_text(text: &str, to_stderr: bool) {
    use std::io::Write;

    attach_parent_console();
    let text = if cfg!(windows) {
        text.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        text.to_string()
    };
    let _ = if to_stderr {
        std::io::stderr().write_all(text.as_bytes())
    } else {
        let mut out = std::io::stdout();
        out.write_all(text.as_bytes()).and_then(|()| out.flush())
    };
}
