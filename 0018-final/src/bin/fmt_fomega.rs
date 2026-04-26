//! `fmt-fomega`: a CLI System F omega formatter.
//!
//! Usage:
//!
//!   fmt-fomega [--width N] FILE      # print formatted FILE to stdout
//!   fmt-fomega [--width N] -         # read from stdin
//!   fmt-fomega --check FILE          # exit 1 if FILE would be reformatted
//!
//! No external crates: argv parsed by hand.

use std::io::{Read, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut width: usize = 80;
    let mut check_only = false;
    let mut path: Option<String> = None;

    let mut iter = args.into_iter();
    while let Some(a) = iter.next() {
        match a.as_str() {
            "--width" | "-w" => {
                let Some(v) = iter.next() else {
                    return die("--width requires a value");
                };
                width = v.parse().unwrap_or(80);
            }
            "--check" | "-c" => check_only = true,
            "--help" | "-h" => {
                println!("fmt-fomega [--width N] [--check] FILE | -");
                return ExitCode::SUCCESS;
            }
            other => path = Some(other.to_string()),
        }
    }

    let Some(path) = path else {
        return die("missing FILE");
    };

    let input = if path == "-" {
        let mut s = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut s) {
            return die(&format!("stdin: {}", e));
        }
        s
    } else {
        match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(e) => return die(&format!("{}: {}", path, e)),
        }
    };

    let formatted = match course_0018_final::format_program(input.trim(), width) {
        Ok(s) => s,
        Err(e) => return die(&format!("format: {}", e)),
    };

    if check_only {
        if formatted.trim() != input.trim() {
            eprintln!("{} would be reformatted", path);
            return ExitCode::from(1);
        }
        return ExitCode::SUCCESS;
    }

    let _ = writeln!(std::io::stdout(), "{}", formatted);
    ExitCode::SUCCESS
}

fn die(msg: &str) -> ExitCode {
    eprintln!("fmt-fomega: {}", msg);
    ExitCode::from(2)
}
