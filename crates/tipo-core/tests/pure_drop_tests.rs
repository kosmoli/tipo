use std::collections::HashSet;

use tipo_core::{eval, eval_module, parse_module, parse_program, ResourceId, ResourceState, Value};

fn live_resources(state: &tipo_core::State) -> HashSet<ResourceId> {
    state
        .ownership
        .iter()
        .filter_map(|(id, state)| match state {
            ResourceState::Owned => Some(*id),
            ResourceState::Deleted => None,
        })
        .collect()
}

#[test]
fn local_binding_is_dropped_at_scope_exit() {
    let program = parse_program("(let ((h (new-handle))) (unit))").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Unit));
    assert!(live_resources(&outcome.terminal_state).is_empty());
    assert!(matches!(
        outcome.trace.events.as_slice(),
        [
            tipo_core::TraceEvent::Allocate(ResourceId(0)),
            tipo_core::TraceEvent::Drop(ResourceId(0)),
        ]
    ));
}

#[test]
fn function_parameter_is_dropped_at_return() {
    let module = parse_module(
        "(declare ignore (-> Handle Unit))\n(define ignore (lambda (h) (unit)))\n(ignore (new-handle))",
    )
    .unwrap();
    let outcome = eval_module(&module);
    assert_eq!(outcome.result, Ok(Value::Unit));
    assert!(live_resources(&outcome.terminal_state).is_empty());
    assert!(matches!(
        outcome.trace.events.as_slice(),
        [
            tipo_core::TraceEvent::Allocate(ResourceId(0)),
            tipo_core::TraceEvent::Drop(ResourceId(0)),
        ]
    ));
}

#[test]
fn temporary_results_are_dropped() {
    let program = parse_program("(begin (new-handle) (new-handle) (unit))").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Unit));
    assert!(live_resources(&outcome.terminal_state).is_empty());
    assert!(matches!(
        outcome.trace.events.as_slice(),
        [
            tipo_core::TraceEvent::Allocate(ResourceId(0)),
            tipo_core::TraceEvent::Drop(ResourceId(0)),
            tipo_core::TraceEvent::Allocate(ResourceId(1)),
            tipo_core::TraceEvent::Drop(ResourceId(1)),
        ]
    ));
}

#[test]
fn moved_result_is_not_dropped() {
    let program = parse_program("(let ((h (new-handle))) (move h))").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Handle(ResourceId(0))));
    assert_eq!(
        live_resources(&outcome.terminal_state),
        HashSet::from([ResourceId(0)])
    );
    assert!(!outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::Drop(_))));
}

#[test]
fn returned_handle_is_not_dropped() {
    let module = parse_module(
        "(declare make (-> Unit Handle))\n(define make (lambda (u) (new-handle)))\n(make (unit))",
    )
    .unwrap();
    let outcome = eval_module(&module);
    assert_eq!(outcome.result, Ok(Value::Handle(ResourceId(0))));
    assert_eq!(
        live_resources(&outcome.terminal_state),
        HashSet::from([ResourceId(0)])
    );
    assert!(!outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::Drop(_))));
}

#[test]
fn deleted_binding_is_not_dropped_twice() {
    let program = parse_program("(let ((h (new-handle))) (delete h))").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Unit));
    assert!(live_resources(&outcome.terminal_state).is_empty());
    let deletes = outcome
        .trace
        .events
        .iter()
        .filter(|event| matches!(event, tipo_core::TraceEvent::Delete(_)))
        .count();
    assert_eq!(deletes, 1);
    let drops = outcome
        .trace
        .events
        .iter()
        .filter(|event| matches!(event, tipo_core::TraceEvent::Drop(_)))
        .count();
    assert_eq!(drops, 0);
}

#[test]
fn raw_returned_binding_is_not_dropped() {
    let program = parse_program("(let ((h (new-handle))) h)").unwrap();
    let outcome = eval(&program);
    assert_eq!(outcome.result, Ok(Value::Handle(ResourceId(0))));
    assert_eq!(
        live_resources(&outcome.terminal_state),
        HashSet::from([ResourceId(0)])
    );
    assert!(!outcome
        .trace
        .events
        .iter()
        .any(|event| matches!(event, tipo_core::TraceEvent::Drop(_))));
}

#[test]
fn raw_error_still_cleans_exiting_scope() {
    let program = parse_program("(let ((h (new-handle))) (begin (read h) (unit)))").unwrap();
    let outcome = eval(&program);
    assert!(outcome.result.is_err());
    assert!(live_resources(&outcome.terminal_state).is_empty());
    let invalid_read = outcome
        .trace
        .events
        .iter()
        .position(|event| matches!(event, tipo_core::TraceEvent::InvalidRead(_)))
        .unwrap();
    let drop = outcome
        .trace
        .events
        .iter()
        .position(|event| matches!(event, tipo_core::TraceEvent::Drop(_)))
        .unwrap();
    assert!(invalid_read < drop);
}
