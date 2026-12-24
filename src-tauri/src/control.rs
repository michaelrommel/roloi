//! Control pipe: other processes send text lines that the frontend executes.
//!
//! - Windows: named pipe `\\.\pipe\roloi`
//! - Unix: FIFO `$XDG_RUNTIME_DIR/roloi.fifo` (or `$TMPDIR`, or `/tmp/roloi-<uid>.fifo`)
//!
//! A line is passed to the frontend unchanged; the frontend interprets the words.

use std::sync::Arc;

/// Callback for received lines.
pub type OnLine = Arc<dyn Fn(String) + Send + Sync>;

pub use imp::{cleanup, describe, send, serve};

#[cfg(windows)]
mod imp {
    use super::OnLine;
    use std::fs::OpenOptions;
    use std::io::{self, Write};
    use std::time::Duration;
    use tokio::io::{AsyncBufReadExt, BufReader};
    use tokio::net::windows::named_pipe::{NamedPipeServer, ServerOptions};

    const PIPE_NAME: &str = r"\\.\pipe\roloi";
    const ERROR_PIPE_BUSY: i32 = 231;

    pub fn describe() -> String {
        PIPE_NAME.to_string()
    }

    /// Sends one line to a running instance. Returns `Ok(false)` if none is running.
    pub fn send(line: &str) -> io::Result<bool> {
        for _ in 0..50 {
            match OpenOptions::new().write(true).open(PIPE_NAME) {
                Ok(mut pipe) => {
                    pipe.write_all(format!("{line}\n").as_bytes())?;
                    return Ok(true);
                }
                Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
                Err(e) if e.raw_os_error() == Some(ERROR_PIPE_BUSY) => {
                    std::thread::sleep(Duration::from_millis(20));
                }
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::other("control pipe is busy"))
    }

    fn create(first: bool) -> io::Result<NamedPipeServer> {
        ServerOptions::new()
            .first_pipe_instance(first)
            .reject_remote_clients(true)
            .access_outbound(false)
            .create(PIPE_NAME)
    }

    /// Accepts clients one after another, so lines keep their order.
    pub fn serve(on_line: OnLine) -> io::Result<()> {
        // Create the first instance synchronously to report errors to the caller.
        let first = tauri::async_runtime::block_on(async { create(true) })?;
        tauri::async_runtime::spawn(async move {
            if let Err(e) = accept_loop(first, on_line).await {
                eprintln!("roloi: control pipe stopped: {e}");
            }
        });
        Ok(())
    }

    async fn accept_loop(mut server: NamedPipeServer, on_line: OnLine) -> io::Result<()> {
        loop {
            server.connect().await?;
            // Open the next instance before reading, so senders never see "not running".
            let client = std::mem::replace(&mut server, create(false)?);
            let mut lines = BufReader::new(client).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                on_line(line);
            }
        }
    }

    pub fn cleanup() {}
}

#[cfg(unix)]
mod imp {
    use super::OnLine;
    use std::ffi::CString;
    use std::fs::{self, File, OpenOptions};
    use std::io::{self, BufRead, BufReader, Write};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
    use std::path::PathBuf;
    use std::sync::OnceLock;

    /// Set once we created the FIFO, so only the owner removes it.
    static CREATED: OnceLock<PathBuf> = OnceLock::new();

    fn path() -> PathBuf {
        if let Some(dir) = std::env::var_os("XDG_RUNTIME_DIR").filter(|d| !d.is_empty()) {
            return PathBuf::from(dir).join("roloi.fifo");
        }
        if cfg!(target_os = "macos")
            && let Some(dir) = std::env::var_os("TMPDIR").filter(|d| !d.is_empty())
        {
            return PathBuf::from(dir).join("roloi.fifo");
        }
        // SAFETY: getuid has no preconditions.
        let uid = unsafe { libc::getuid() };
        PathBuf::from(format!("/tmp/roloi-{uid}.fifo"))
    }

    pub fn describe() -> String {
        path().display().to_string()
    }

    fn is_fifo(path: &PathBuf) -> bool {
        fs::metadata(path).is_ok_and(|m| m.file_type().is_fifo())
    }

    /// Sends one line to a running instance. Returns `Ok(false)` if none is running.
    pub fn send(line: &str) -> io::Result<bool> {
        let path = path();
        if !is_fifo(&path) {
            return Ok(false);
        }
        // Non-blocking open fails with ENXIO when nobody reads the FIFO.
        match OpenOptions::new()
            .write(true)
            .custom_flags(libc::O_NONBLOCK)
            .open(&path)
        {
            Ok(mut fifo) => {
                fifo.write_all(format!("{line}\n").as_bytes())?;
                Ok(true)
            }
            Err(e) if e.raw_os_error() == Some(libc::ENXIO) => Ok(false),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(e),
        }
    }

    pub fn serve(on_line: OnLine) -> io::Result<()> {
        let path = path();
        // Replace a stale FIFO or a plain file created by `echo` while not running.
        let _ = fs::remove_file(&path);
        let c_path = CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other)?;
        // SAFETY: c_path is a valid NUL-terminated string.
        if unsafe { libc::mkfifo(c_path.as_ptr(), 0o600) } != 0 {
            return Err(io::Error::last_os_error());
        }
        let _ = CREATED.set(path.clone());
        // Opening read+write keeps the FIFO open between writers, so reads never hit EOF.
        let fifo: File = OpenOptions::new().read(true).write(true).open(&path)?;
        std::thread::spawn(move || {
            for line in BufReader::new(fifo).lines() {
                match line {
                    Ok(line) => on_line(line),
                    Err(e) => eprintln!("roloi: control pipe: {e}"),
                }
            }
        });
        Ok(())
    }

    pub fn cleanup() {
        if let Some(path) = CREATED.get() {
            let _ = fs::remove_file(path);
        }
    }
}

/// Convenience for the `--send` mode: errors and "not running" as message.
pub fn send_or_explain(line: &str) -> Result<(), String> {
    match send(line) {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("not running (no reader on {})", describe())),
        Err(e) => Err(format!("cannot write to {}: {e}", describe())),
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn send_reaches_server_in_order() {
        let dir = std::env::temp_dir().join(format!("roloi-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // SAFETY: single test in this binary touching the environment.
        unsafe { std::env::set_var("XDG_RUNTIME_DIR", &dir) };

        assert!(!send("start").unwrap(), "nothing should be running yet");

        // A stale plain file (as `echo` creates it) must not count as running.
        std::fs::write(dir.join("roloi.fifo"), "x").unwrap();
        assert!(!send("start").unwrap());

        let (tx, rx) = mpsc::channel();
        let tx = std::sync::Mutex::new(tx);
        serve(Arc::new(move |line| tx.lock().unwrap().send(line).unwrap())).unwrap();

        for line in ["stopwatch reset start", "pause", "timer set 5:00"] {
            assert!(send(line).unwrap());
        }
        let got: Vec<String> = (0..3)
            .map(|_| rx.recv_timeout(Duration::from_secs(2)).unwrap())
            .collect();
        assert_eq!(got, ["stopwatch reset start", "pause", "timer set 5:00"]);

        cleanup();
        assert!(!dir.join("roloi.fifo").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
