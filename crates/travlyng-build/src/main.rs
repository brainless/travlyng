use std::path::{Path, PathBuf};
use std::process::ExitCode;
use travlyng_build::validate::{Options, validate};

fn usage() -> ExitCode {
    eprintln!("usage: travlyng-build [validate|db|site|all] [--data <dir>]");
    ExitCode::from(2)
}

fn run_validate(data: &Path) -> bool {
    let report = validate(data, &Options::default());
    for e in &report.errors {
        println!("{e}");
    }
    for w in &report.warnings {
        println!("warning: {w}");
    }
    println!(
        "{} error(s), {} warning(s)",
        report.errors.len(),
        report.warnings.len()
    );
    report.errors.is_empty()
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut cmd = None;
    let mut data = PathBuf::from("data");
    while let Some(a) = args.next() {
        match a.as_str() {
            "--data" => match args.next() {
                Some(d) => data = PathBuf::from(d),
                None => return usage(),
            },
            c if cmd.is_none() && !c.starts_with('-') => cmd = Some(c.to_string()),
            _ => return usage(),
        }
    }
    match cmd.as_deref().unwrap_or("all") {
        "validate" => {
            if run_validate(&data) {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        "db" | "site" => {
            eprintln!("not implemented yet");
            ExitCode::FAILURE
        }
        "all" => {
            if !run_validate(&data) {
                return ExitCode::FAILURE;
            }
            eprintln!("db and site: not implemented yet");
            ExitCode::FAILURE
        }
        _ => usage(),
    }
}

// Dependencies used by the library modules and by the steps that follow.
use askama as _;
use rusqlite as _;
use serde_json as _;
use serde_yaml_ng as _;
use travlyng_model as _;
