mod printer;

use clap::{Parser, ValueEnum};
use serde_json::Value;
use std::process::ExitCode;
use std::{
    fs,
    io::{self, IsTerminal, Read},
    path::{Path, PathBuf},
    println,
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

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    // let input = fs::read_to_string("sample.json")?;
    let input = read_input(cli.file.as_deref())?;
    let value: Value = serde_json::from_str(&input)?;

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

    let text = printer::Printer::new(&opts).print(&value);
    println!("{text}");

    Ok(())
}

fn read_input(path: Option<&Path>) -> io::Result<String> {
    match path {
        Some(p) if p != Path::new("-") => fs::read_to_string(p),
        _ => {
            let mut buf = String::new();
            io::stdin().read_to_string(&mut buf)?;
            Ok(buf)
        }
    }
}
