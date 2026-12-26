use std::env;
use std::fs;
use std::io::{self, Read};
use std::process::ExitCode;

use tipo_core::{
    check, check_module, check_resolved, eval, eval_module, no_double_delete, parse_module,
    parse_program, resolve, resource_safe, terminal_resources_match, validate_runtime_value,
    validate_trace, EvalOutcome, Type,
};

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

fn print_outcome(outcome: &EvalOutcome) {
    for event in &outcome.trace.events {
        println!("{event:?}");
    }
    println!("result={:?}", outcome.result);
    println!("no_double_delete={}", no_double_delete(&outcome.trace));
    println!("resource_safe={}", resource_safe(&outcome.trace));
}

fn raw_execute(outcome: EvalOutcome) -> Result<(), String> {
    print_outcome(&outcome);
    Ok(())
}

fn checked_execute(outcome: EvalOutcome, ty: &Type) -> Result<(), String> {
    print_outcome(&outcome);
    let value = outcome.result.as_ref().map_err(|error| error.to_string())?;
    validate_trace(&outcome.trace).map_err(|error| error.to_string())?;
    validate_runtime_value(value, ty, &outcome.terminal_state)
        .map_err(|error| error.to_string())?;
    let terminal_match = terminal_resources_match(&outcome.terminal_state, value);
    println!("runtime_type_safe=true");
    println!("terminal_resources_match={terminal_match}");
    if !terminal_match {
        return Err("terminal resources do not match the returned value".into());
    }
    Ok(())
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        return Err(
            "usage: tipo <check|run|run-raw|check-module|run-module|run-raw-module> [file]".into(),
        );
    }
    let mode = args[0].as_str();
    let path = args.get(1).map(String::as_str);
    let input = read_input(path)?;

    match mode {
        "check" => {
            let program = parse_program(&input)?;
            check(&program).map_err(|error| error.to_string())?;
            println!("ok");
            Ok(())
        }
        "run" => {
            let program = parse_program(&input)?;
            let resolved = resolve(&program).map_err(|error| error.to_string())?;
            let typed = check_resolved(&resolved).map_err(|error| error.to_string())?;
            checked_execute(eval(&program), &typed.ty)
        }
        "run-raw" => raw_execute(eval(&parse_program(&input)?)),
        "check-module" => {
            let module = parse_module(&input)?;
            check_module(&module).map_err(|error| error.to_string())?;
            println!("ok");
            Ok(())
        }
        "run-module" => {
            let module = parse_module(&input)?;
            let typed = check_module(&module).map_err(|error| error.to_string())?;
            checked_execute(eval_module(&module), &typed.body.ty)
        }
        "run-raw-module" => raw_execute(eval_module(&parse_module(&input)?)),
        _ => Err(
            "usage: tipo <check|run|run-raw|check-module|run-module|run-raw-module> [file]".into(),
        ),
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
