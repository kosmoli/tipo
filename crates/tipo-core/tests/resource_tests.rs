use tipo_core::{check, eval, no_double_delete, parse_program, resource_safe, TypeError, Value};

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
fn raw_semantics_records_move_while_borrowed() {
    let program = parse_program("(let ((h (new-handle))) (with-borrow h b (move h)))").unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::MoveWhileBorrowed(_))));
}

#[test]
fn raw_semantics_records_invalid_read() {
    let program = parse_program("(let ((h (new-handle))) (read h))").unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::InvalidRead(_))));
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
fn core_parser_accepts_lambda_in_m1_1() {
    assert!(parse_program("(lambda (x) x)").is_ok());
}

#[test]
fn core_parser_rejects_non_core_datums() {
    assert!(parse_program("#(1 2)").is_err());
    assert!(parse_program("\"hello\"").is_err());
    assert!(parse_program("'(a b)").is_err());
}

#[test]
fn borrow_events_are_balanced() {
    let program = parse_program("(let ((h (new-handle))) (with-borrow h b (read b)))").unwrap();
    let outcome = eval(&program);
    let starts = outcome
        .trace
        .events
        .iter()
        .filter(|event| matches!(event, tipo_core::TraceEvent::BorrowStart { .. }))
        .count();
    let ends = outcome
        .trace
        .events
        .iter()
        .filter(|event| matches!(event, tipo_core::TraceEvent::BorrowEnd { .. }))
        .count();
    assert_eq!(starts, 1);
    assert_eq!(ends, 1);
}

#[test]
fn no_double_delete_rejects_duplicate_delete_events() {
    let mut trace = tipo_core::Trace::default();
    trace.push(tipo_core::TraceEvent::Delete(tipo_core::ResourceId(7)));
    trace.push(tipo_core::TraceEvent::Delete(tipo_core::ResourceId(7)));
    assert!(!no_double_delete(&trace));
}

#[test]
fn rejects_plain_binding_copy_of_handle() {
    let program =
        parse_program("(let ((x (new-handle))) (let ((y x)) (begin (delete x) (delete y))))")
            .unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_direct_read_after_move() {
    let program = parse_program("(let ((x (new-handle))) (begin (move x) x))").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_direct_read_after_delete() {
    let program = parse_program("(let ((x (new-handle))) (begin (delete x) x))").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_borrow_escape() {
    let program = parse_program(
        "(let ((x (new-handle))) (let ((escaped (with-borrow x b b))) (begin (delete x) (read escaped))))",
    )
    .unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_move_while_borrowed() {
    let program = parse_program("(let ((x (new-handle))) (with-borrow x b (move x)))").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_standalone_borrow_in_m1_1() {
    let program =
        parse_program("(let ((x (new-handle))) (let ((b (borrow x))) (delete x)))").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn accepts_if_both_branches_delete() {
    let program = parse_program("(let ((x (new-handle))) (if #t (delete x) (delete x)))").unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(no_double_delete(&outcome.trace));
}

#[test]
fn rejects_if_branch_resource_state_mismatch() {
    let program = parse_program("(let ((x (new-handle))) (if #t (delete x) (unit)))").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn rejects_let_variable_escape() {
    let program = parse_program("(begin (let ((x 42)) x) x)").unwrap();
    assert!(check(&program).is_err());
}

#[test]
fn shadowing_restores_outer_binding() {
    let program = parse_program("(let ((x 1)) (begin (let ((x 2)) x) x))").unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Int(1)));
}

#[test]
fn accepts_alpha_shadowed_binding_during_borrow() {
    let program = parse_program(
        "(let ((x (new-handle))) (with-borrow x b (let ((x (new-handle))) (delete x))))",
    )
    .unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(resource_safe(&outcome.trace));
}

#[test]
fn alpha_equivalent_programs_have_identical_traces() {
    let left = parse_program(
        "(let ((x (new-handle))) (with-borrow x b (let ((x (new-handle))) (delete x))))",
    )
    .unwrap();
    let right = parse_program(
        "(let ((outer (new-handle))) (with-borrow outer borrow (let ((inner (new-handle))) (delete inner))))",
    )
    .unwrap();
    assert!(check(&left).is_ok());
    assert!(check(&right).is_ok());
    let left_outcome = eval(&left);
    let right_outcome = eval(&right);
    assert_eq!(left_outcome.result, right_outcome.result);
    assert_eq!(left_outcome.trace, right_outcome.trace);
}

#[test]
fn accepts_if_with_scoped_borrow() {
    let program =
        parse_program("(let ((x (new-handle))) (if #t (with-borrow x b (read b)) (unit)))")
            .unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(resource_safe(&outcome.trace));
    assert!(outcome.terminal_state.active_loans.is_empty());
    assert!(outcome.terminal_state.active_loan_ids.is_empty());
}

#[test]
fn borrow_shadowing_restores_outer_binding() {
    let program = parse_program(
        "(let ((h (new-handle))) (let ((b 41)) (begin (with-borrow h b (read b)) b)))",
    )
    .unwrap();
    assert!(check(&program).is_ok());
    assert_eq!(eval(&program).result, Ok(Value::Int(41)));
}

#[test]
fn accepts_nested_borrows_of_same_resource() {
    let program = parse_program(
        "(let ((h (new-handle))) (with-borrow h outer (with-borrow h inner (read inner))))",
    )
    .unwrap();
    assert!(check(&program).is_ok());
    let outcome = eval(&program);
    assert!(outcome.result.is_ok());
    assert!(resource_safe(&outcome.trace));
}

#[test]
fn raw_semantics_rejects_expired_borrow() {
    let program = parse_program(
        "(let ((x (new-handle))) (let ((escaped (with-borrow x b b))) (read escaped)))",
    )
    .unwrap();
    assert!(check(&program).is_err());
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(!resource_safe(&outcome.trace));
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::UseAfterBorrowEnd { .. })));
}

#[test]
fn raw_semantics_rejects_expired_borrow_variable_read() {
    let program =
        parse_program("(let ((x (new-handle))) (let ((escaped (with-borrow x b b))) escaped))")
            .unwrap();
    assert!(check(&program).is_err());
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(!resource_safe(&outcome.trace));
}

#[test]
fn reborrow_does_not_revive_old_loan() {
    let program = parse_program(
        "(let ((x (new-handle))) (let ((old (with-borrow x b b))) (with-borrow x fresh (read old))))",
    )
    .unwrap();
    assert!(check(&program).is_err());
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::UseAfterBorrowEnd { .. })));
    assert!(!resource_safe(&outcome.trace));
}
