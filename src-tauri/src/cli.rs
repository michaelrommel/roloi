//! Command line interface.

use clap::{CommandFactory, FromArgMatches, Parser};

/// Flip-clock style clock, timer and stopwatch.
#[derive(Debug, Parser)]
#[command(name = "roloi", version)]
pub struct Cli {
    /// Pass WORDS to the running roloi and exit; fails if roloi is not running.
    #[arg(long, requires = "words")]
    pub send: bool,

    /// Command words, executed left to right (see below). Without --send, roloi
    /// starts with them, or forwards them if roloi is already running.
    #[arg(value_name = "WORDS")]
    pub words: Vec<String>,
}

fn after_help(pipe: &str) -> String {
    format!(
        "\
Words:
  clock | timer | stopwatch   switch mode
  start | pause | reset       control the timer/stopwatch of the current mode
  set [[HH:]MM:]SS            set the timer duration, e.g. set 90, set 5:00
  fullscreen | windowed       change the window
  ontop | notontop            keep the window above others, or not
  quit                        close roloi

Keys in the window:
  F11, f                      toggle fullscreen
  Esc                         leave fullscreen
  b                           toggle window borders
  t                           toggle always on top
  q                           quit
  0-9, Backspace              enter the timer duration (after \"set\")
  Enter / Esc                 confirm / cancel the timer duration

Mouse:
  move                        show the mode buttons and the close button
  drag                        move the window
  double-click                maximize / restore

Examples:
  roloi --send stopwatch reset start
  roloi --send timer set 5:00 start fullscreen

Running roloi also reads words line by line from {pipe}"
    )
}

/// Parses the command line; prints help/version or errors and exits if needed.
pub fn parse(pipe: &str) -> Cli {
    Cli::command()
        .after_help(after_help(pipe))
        .try_get_matches()
        .and_then(|matches| Cli::from_arg_matches(&matches))
        .unwrap_or_else(|e| exit_with(&e))
}

/// Prints help, version or an error like `clap::Error::exit`, but through
/// `print_text` (console attaching, Windows line endings).
fn exit_with(e: &clap::Error) -> ! {
    if cfg!(windows) {
        crate::console::print_text(&e.render().to_string(), e.use_stderr());
        std::process::exit(e.exit_code());
    }
    e.exit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_is_consistent() {
        Cli::command().debug_assert();
    }

    #[test]
    fn send_requires_words() {
        assert!(Cli::try_parse_from(["roloi", "--send"]).is_err());
        let cli = Cli::try_parse_from(["roloi", "--send", "timer", "set", "5:00"]).unwrap();
        assert!(cli.send);
        assert_eq!(cli.words, ["timer", "set", "5:00"]);
    }
}
