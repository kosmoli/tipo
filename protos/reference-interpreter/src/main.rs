use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use tipo_core::{check, eval, no_double_delete, parse_program};

fn read_input(path: Option<&str>) -> Result<String, String> {
    match path {
        Some(path) => fs::read_to_string(path).map_err(|error| format!("{path}: {error}")),
        None => {
            let mut input = String::new();
            io::stdin()
                .read_to_string(&mut input)
                .map_err(|error| format!("stdin: {error}"))?;
            Ok(input)
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return Err("usage: tipo <check|run> [file]".into());
    }
    let mode = args[0].as_str();
    let path = args.get(1).map(String::as_str);
    let input = read_input(path)?;
    let program = parse_program(&input)?;

    match mode {
        "check" => {
            check(&program).map_err(|error| error.to_string())?;
            println!("ok");
            Ok(())
        }
        "run" => {
            let outcome = eval(&program);
            for event in &outcome.trace.events {
                println!("{event:?}");
            }
            println!("result={:?}", outcome.result);
            println!("no_double_delete={}", no_double_delete(&outcome.trace));
            if outcome.result.is_err() || !no_double_delete(&outcome.trace) {
                return Err("resource trace violated safety".into());
            }
            Ok(())
        }
        _ => Err("usage: tipo <check|run> [file]".into()),
    }
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
