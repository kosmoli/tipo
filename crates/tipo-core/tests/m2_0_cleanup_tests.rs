use tipo_core::{eval, live_resources, parse_program, TraceEvent};

fn assert_raw_error_cleans_all_resources(program: &str, expected_drops: usize) {
    let program = parse_program(program).unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err(), "{program:#?}");
    assert!(
        live_resources(&outcome.terminal_state).is_empty(),
        "raw error leaked resources: {program:#?}\n{outcome:#?}"
    );
    let drops = outcome
        .trace
        .events
        .iter()
        .filter(|event| matches!(event, TraceEvent::Drop(_)))
        .count();
    assert_eq!(drops, expected_drops, "{program:#?}\n{outcome:#?}");
}

#[test]
fn raw_error_discards_last_begin_handle_after_move() {
    assert_raw_error_cleans_all_resources("(let ((h (new-handle))) (begin (read h) (move h)))", 1);
}

#[test]
fn raw_error_discards_last_begin_handle_after_allocation() {
    assert_raw_error_cleans_all_resources(
        "(let ((h (new-handle))) (begin (read h) (new-handle)))",
        2,
    );
}

#[test]
fn raw_error_discards_handle_condition() {
    assert_raw_error_cleans_all_resources("(if (new-handle) (unit) (unit))", 1);
}

#[test]
fn raw_error_discards_non_function_argument() {
    assert_raw_error_cleans_all_resources("(let ((f 1)) (f (new-handle)))", 1);
}

#[test]
fn raw_error_discards_argument_after_callee_error() {
    assert_raw_error_cleans_all_resources(
        "(let ((f (new-handle))) (begin (move f) (f (new-handle))))",
        2,
    );
}
