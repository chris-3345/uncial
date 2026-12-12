mod prompt;

use reedline::{Reedline, Signal};

use crate::prompt::UncialPrompt;
use std::io::Write;

const CREDITS: &str = include_str!("../CREDITS.txt");

fn main() {
    for arg in std::env::args_os().skip(1) {
        if arg == "--version" {
            println!("uncial {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        if arg == "--credits" {
            let _ = std::io::stdout().lock().write_all(CREDITS.as_bytes());
            return;
        }
    }

    let mut editor = Reedline::create();
    let mut prompt = UncialPrompt;

    loop {
        match editor.read_line(&prompt) {
            Ok(Signal::Success(line)) => {
                if line.trim().is_empty() {
                    continue;
                }
                println!("{line}");
            }
            Ok(Signal::CtrlC(_)) => continue,
            Ok(Signal::CtrlD) => break,
            Ok(_) => continue,
            Err(e) => {
                eprintln!("?I/O ERROR    {e}");
                std::process::exit(1);
            }
        }
    }
}
