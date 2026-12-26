use std::path::PathBuf;
use std::process::ExitCode;
use travlyng_build::{build_db, build_site, run_validate};

fn usage() -> ExitCode {
    eprintln!("usage: travlyng-build [validate|db|site|all] [--data <dir>] [--out <dir>]");
    ExitCode::from(2)
}

fn finish(r: Result<(), String>) -> ExitCode {
    match r {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let mut cmd = None;
    let mut data = PathBuf::from("data");
    let mut out = PathBuf::from("build");
    while let Some(a) = args.next() {
        match a.as_str() {
            "--data" => match args.next() {
                Some(d) => data = PathBuf::from(d),
                None => return usage(),
            },
            "--out" => match args.next() {
                Some(d) => out = PathBuf::from(d),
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
        "db" => finish(build_db(&data, &out)),
        "site" => finish(build_site(&out)),
        "all" => finish(build_db(&data, &out).and_then(|()| build_site(&out))),
        _ => usage(),
    }
}
