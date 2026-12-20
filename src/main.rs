mod cli;
mod config;
#[cfg(any(windows, test))]
mod input;
mod menu;
mod monitor;
mod style;
#[cfg(windows)]
mod ui;

use crate::cli::CliOptions;
use crate::config::read_config_args;
use std::env;
use std::fmt;
use std::io::{self, BufRead, IsTerminal};
use std::process;

#[derive(Debug)]
enum AppError {
    Parse(String),
    Startup(String),
    NoSelection,
}

impl AppError {
    fn exit_code(&self) -> i32 {
        1
    }
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(err) => write!(f, "{err}"),
            Self::Startup(err) => write!(f, "Failed to start UI: {err}"),
            Self::NoSelection => write!(f, "No selection made"),
        }
    }
}

fn main() {
    match run() {
        Ok(Some(output)) => {
            println!("{output}");
            process::exit(0);
        }
        Ok(None) => process::exit(1),
        Err(err) => {
            eprintln!("{err}");
            process::exit(err.exit_code());
        }
    }
}

fn run() -> Result<Option<String>, AppError> {
    let options = parse_options()?;

    let input_piped = !io::stdin().is_terminal();
    let items = if input_piped {
        read_items(io::stdin().lock())
    } else {
        Vec::new()
    };

    if input_piped && items.is_empty() {
        return Err(AppError::NoSelection);
    }

    #[cfg(windows)]
    return ui::run(options, items)
        .map_err(|err| AppError::Startup(err.to_string()))?
        .map(Some)
        .ok_or(AppError::NoSelection);

    #[cfg(not(windows))]
    {
        let _ = options;
        Err(AppError::Startup("whoamenu requires Windows".into()))
    }
}

fn parse_options() -> Result<CliOptions, AppError> {
    let config_args = read_config_args();
    let cli_args = env::args().skip(1).collect::<Vec<_>>();
    let merged_args = config_args.into_iter().chain(cli_args).collect::<Vec<_>>();

    CliOptions::parse(&merged_args).map_err(AppError::Parse)
}

fn read_items<R: BufRead>(reader: R) -> Vec<String> {
    reader
        .lines()
        .filter_map(Result::ok)
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect()
}
