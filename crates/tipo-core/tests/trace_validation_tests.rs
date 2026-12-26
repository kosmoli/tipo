use tipo_core::{resource_safe, validate_trace, LoanId, ResourceId, Trace, TraceEvent};

fn trace(events: Vec<TraceEvent>) -> Trace {
    Trace { events }
}

#[test]
fn validator_accepts_clean_resource_trace() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::ReadBorrow {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::BorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::Delete(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_ok());
}

#[test]
fn validator_rejects_read_after_borrow_end_without_error_event() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::BorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::ReadBorrow {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
    ]);
    assert!(validate_trace(&trace).is_err());
    assert!(!resource_safe(&trace));
}

#[test]
fn validator_rejects_unknown_borrow_end() {
    let trace = trace(vec![TraceEvent::BorrowEnd {
        resource: ResourceId(0),
        loan: LoanId(0),
    }]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_loan_resource_mismatch() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Allocate(ResourceId(1)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::ReadBorrow {
            resource: ResourceId(1),
            loan: LoanId(0),
        },
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_delete_with_active_borrow() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::Delete(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_move_with_active_borrow() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::Move(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_delete_of_unallocated_resource() {
    let trace = trace(vec![TraceEvent::Delete(ResourceId(0))]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_duplicate_allocation() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Allocate(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_duplicate_delete() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Delete(ResourceId(0)),
        TraceEvent::Delete(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_accepts_multiple_moves_of_one_live_resource() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Move(ResourceId(0)),
        TraceEvent::Move(ResourceId(0)),
        TraceEvent::Delete(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_ok());
}

#[test]
fn validator_accepts_drop_trace() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Drop(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_ok());
}

#[test]
fn validator_rejects_drop_of_unallocated_resource() {
    let trace = trace(vec![TraceEvent::Drop(ResourceId(0))]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_drop_with_active_borrow() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::Drop(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_duplicate_drop() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Drop(ResourceId(0)),
        TraceEvent::Drop(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}

#[test]
fn validator_rejects_delete_then_drop() {
    let trace = trace(vec![
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Delete(ResourceId(0)),
        TraceEvent::Drop(ResourceId(0)),
    ]);
    assert!(validate_trace(&trace).is_err());
}
