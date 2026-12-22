use tipo_core::{check, eval, no_double_delete, parse_program, TypeError};

#[test]
fn accepts_single_delete() {
    let program = parse_program("(let ((h (new-handle))) (delete h))").unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(no_double_delete(&outcome.trace));
}

#[test]
fn accepts_scoped_read_only_borrow() {
    let program =
        parse_program("(let ((h (new-handle))) (with-borrow h borrowed (read borrowed)))").unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(no_double_delete(&outcome.trace));
}

#[test]
fn rejects_double_delete_statically() {
    let program = parse_program("(let ((h (new-handle))) (begin (delete h) (delete h)))").unwrap();
    assert!(matches!(check(&program), Err(TypeError::UseAfterDelete(_))));
}

#[test]
fn raw_semantics_records_double_delete() {
    let program = parse_program("(let ((h (new-handle))) (begin (delete h) (delete h)))").unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(!no_double_delete(&outcome.trace));
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::DoubleDelete(_))));
}

#[test]
fn rejects_delete_while_borrowed() {
    let program =
        parse_program("(let ((h (new-handle))) (with-borrow h borrowed (delete h)))").unwrap();
    assert!(matches!(
        check(&program),
        Err(TypeError::DeleteWhileBorrowed(_))
    ));
}

#[test]
fn raw_semantics_records_use_after_free() {
    let program = parse_program(
        "(let ((h (new-handle))) (with-borrow h borrowed (begin (delete h) (read borrowed))))",
    )
    .unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::UseAfterFree(_))));
}

#[test]
fn rejects_read_of_owned_handle() {
    let program = parse_program("(let ((h (new-handle))) (read h))").unwrap();
    assert!(matches!(check(&program), Err(TypeError::ExpectedBorrow(_))));
}

#[test]
fn move_transfers_ownership() {
    let program =
        parse_program("(let ((h (new-handle))) (let ((h2 (move h))) (delete h2)))").unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(no_double_delete(&outcome.trace));
}

#[test]
fn rejects_use_after_move() {
    let program = parse_program("(let ((h (new-handle))) (begin (move h) (delete h)))").unwrap();
    assert!(matches!(check(&program), Err(TypeError::UseAfterMove(_))));
}

#[test]
fn raw_semantics_records_use_after_move() {
    let program = parse_program("(let ((h (new-handle))) (begin (move h) (delete h)))").unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::UseAfterMove(_))));
}

#[test]
fn logical_resource_ids_are_distinct() {
    let program = parse_program(
        "(let ((h1 (new-handle))) (let ((h2 (new-handle))) (begin (delete h1) (delete h2))))",
    )
    .unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    let allocated: Vec<_> = outcome
        .trace
        .events
        .iter()
        .filter_map(|event| match event {
            tipo_core::TraceEvent::Allocate(id) => Some(*id),
            _ => None,
        })
        .collect();
    assert_eq!(allocated.len(), 2);
    assert_ne!(allocated[0], allocated[1]);
}

#[test]
fn terminal_state_records_deleted_resources() {
    let program = parse_program("(let ((h (new-handle))) (delete h))").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.terminal_state.ownership.len(), 1);
    assert!(outcome
        .terminal_state
        .ownership
        .values()
        .all(|state| *state == tipo_core::ResourceState::Deleted));
}

#[test]
fn core_parser_rejects_lambda_in_m0() {
    assert!(parse_program("(lambda (x) x)").is_err());
}
