use tipo_core::{
    replay_trace, validate_execution, EvalOutcome, ResourceId, ResourceState, State, Trace,
    TraceEvent, Type, Value,
};

#[test]
fn trace_replay_rejects_terminal_state_mismatch() {
    let mut state = State::default();
    state
        .ownership
        .insert(ResourceId(0), ResourceState::Deleted);
    let mut trace = Trace::default();
    trace.events.push(TraceEvent::Allocate(ResourceId(0)));
    let outcome = EvalOutcome {
        trace,
        result: Ok(Value::Unit),
        terminal_state: state,
    };
    let error = validate_execution(&outcome, &Type::Unit).unwrap_err();
    assert!(error.contains("trace replay"), "{error}");
}

#[test]
fn trace_replay_rejects_returned_handle_mismatch() {
    let mut state = State::default();
    state.ownership.insert(ResourceId(0), ResourceState::Owned);
    let mut trace = Trace::default();
    trace.events.push(TraceEvent::Allocate(ResourceId(0)));
    trace.events.push(TraceEvent::Drop(ResourceId(0)));
    let outcome = EvalOutcome {
        trace,
        result: Ok(Value::Handle(ResourceId(0))),
        terminal_state: state,
    };
    let error = validate_execution(&outcome, &Type::Handle).unwrap_err();
    assert!(error.contains("trace replay"), "{error}");
}

#[test]
fn trace_replay_rejects_unreachable_live_resource() {
    let mut state = State::default();
    state.ownership.insert(ResourceId(0), ResourceState::Owned);
    let mut trace = Trace::default();
    trace.events.push(TraceEvent::Allocate(ResourceId(0)));
    let outcome = EvalOutcome {
        trace,
        result: Ok(Value::Unit),
        terminal_state: state,
    };
    let error = validate_execution(&outcome, &Type::Unit).unwrap_err();
    assert!(error.contains("terminal resources"), "{error}");
}

#[test]
fn replay_trace_exposes_allocated_freed_and_active_loans() {
    let mut trace = Trace::default();
    trace.events.push(TraceEvent::Allocate(ResourceId(0)));
    trace.events.push(TraceEvent::BorrowStart {
        resource: ResourceId(0),
        loan: tipo_core::LoanId(0),
    });
    trace.events.push(TraceEvent::BorrowEnd {
        resource: ResourceId(0),
        loan: tipo_core::LoanId(0),
    });
    trace.events.push(TraceEvent::Drop(ResourceId(0)));
    let replayed = replay_trace(&trace).unwrap();
    assert_eq!(replayed.allocated, [ResourceId(0)].into_iter().collect());
    assert_eq!(replayed.freed, [ResourceId(0)].into_iter().collect());
    assert!(replayed.active_loans.is_empty());
    assert!(replayed.live_resources().is_empty());
}
