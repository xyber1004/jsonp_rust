mod printer;

use clap::{Parser, ValueEnum};
use serde_json::Value;
use std::io::Write;
use std::process::ExitCode;
use std::{
    fs,
    io::{self, IsTerminal, Read},
    path::{Path, PathBuf},
};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    // Json file to read (reads stdin if omitted or "-")
    file: Option<PathBuf>,

    // Spaces per indent level
    #[arg(short, long, default_value_t = 2)]
    indent: usize,

    #[arg(short, long)]
    compact: bool,

    #[arg(short, long)]
    sort_keys: bool,

    #[arg(long, value_enum, default_value_t = ColorChoice::Auto)]
    color: ColorChoice,
}

#[derive(Clone, Copy, ValueEnum)]
enum ColorChoice {
    Auto,
    Always,
    Never,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("jsonp: {msg}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let cli: Cli = Cli::parse();

    // let input = fs::read_to_string("sample.json")?;
    let input = read_input(cli.file.as_deref())?;
    let value: Value = serde_json::from_str(&input)
        .map_err(|e| format!("invalid JSON: {e}{}", snippet(&input, e.line(), e.column())))?;

    let opts = printer::Options {
        indent: cli.indent,
        compact: cli.compact,
        sort_keys: cli.sort_keys,
        color: match cli.color {
            ColorChoice::Auto => {
                io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none()
            }
            ColorChoice::Always => true,
            ColorChoice::Never => false,
        },
    };

    let mut text = printer::Printer::new(&opts).print(&value);
    text.push('\n');

    match io::stdout().lock().write_all(text.as_bytes()) {
        Err(e) if e.kind() != io::ErrorKind::BrokenPipe => Err(format!("write failed: {e}")),
        _ => Ok(()),
    }
}

fn read_input(path: Option<&Path>) -> Result<String, String> {
    match path {
        Some(p) if p != Path::new("-") => {
            fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
        }
        _ => {
            // let mut buf = String::new();
            // io::stdin().read_to_string(&mut buf)?;
            // Ok(buf)
            if io::stdin().is_terminal() {
                return Err("no input: pass a file or pipe JSON in (see --help)".into());
            }
            let mut buf = String::new();
            io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| format!("reading stdin: {e}"))?;
            Ok(buf)
        }
    }
}

fn snippet(input: &str, line: usize, column: usize) -> String {
    let Some(text) = input.lines().nth(line.saturating_sub(1)) else {
        return String::new();
    };
    let byte_col = column.saturating_sub(1);
    let col = text
        .char_indices()
        .take_while(|&(i, _)| i < byte_col)
        .count();
    let chars: Vec<char> = text.chars().collect();
    let start = col.saturating_sub(40);
    let end = (col + 40).min(chars.len());
    let window: String = chars[start..end].iter().collect();
    format!("\n\n. {window}\n {}^", " ".repeat(col - start))
}
