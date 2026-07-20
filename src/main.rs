//! `sp` — a small CLI that pretty-prints JSON using the Strictly Pretty engine.
//!
//! Usage:
//!   sp [--width N] [FILE]
//!
//! Reads JSON from FILE, or from stdin if no file is given, and writes the
//! pretty-printed result to stdout. `--width` (default 80) sets the target line
//! width the layout tries to stay within.

use std::fs;
use std::io::{self, Read, Write};
use std::process::ExitCode;

use strictly_pretty::json;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sp: {err}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let Config { width, file } = parse_args(std::env::args().skip(1))?;

    let input = match file {
        Some(path) => fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))?,
        None => read_stdin()?,
    };

    let value: serde_json::Value =
        serde_json::from_str(&input).map_err(|e| format!("invalid JSON: {e}"))?;

    let rendered = json::to_doc(&value).pretty(width);

    let stdout = io::stdout();
    let mut handle = stdout.lock();
    writeln!(handle, "{rendered}").map_err(|e| format!("write failed: {e}"))?;
    Ok(())
}

/// Parsed command-line configuration.
struct Config {
    width: usize,
    file: Option<String>,
}

/// Parse `--width N`/`--width=N`, an optional file path, and `-h`/`--help`.
fn parse_args<I>(args: I) -> Result<Config, String>
where
    I: IntoIterator<Item = String>,
{
    let mut width = 80usize;
    let mut file = None;
    let mut args = args.into_iter();

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "--width" => {
                let value = args.next().ok_or("--width requires a value")?;
                width = parse_width(&value)?;
            }
            _ if arg.starts_with("--width=") => {
                width = parse_width(&arg["--width=".len()..])?;
            }
            _ if arg.starts_with('-') && arg != "-" => {
                return Err(format!("unknown option: {arg}"));
            }
            _ => {
                if file.is_some() {
                    return Err("expected at most one input file".to_string());
                }
                file = Some(arg);
            }
        }
    }

    Ok(Config { width, file })
}

fn parse_width(s: &str) -> Result<usize, String> {
    s.parse::<usize>()
        .map_err(|_| format!("invalid width: {s}"))
}

fn read_stdin() -> Result<String, String> {
    let mut buf = String::new();
    io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| format!("cannot read stdin: {e}"))?;
    Ok(buf)
}

const HELP: &str = "\
sp — pretty-print JSON (Strictly Pretty engine)

USAGE:
    sp [--width N] [FILE]

ARGS:
    FILE            JSON file to read; reads stdin if omitted

OPTIONS:
    --width N       target line width (default: 80)
    -h, --help      show this help
";
