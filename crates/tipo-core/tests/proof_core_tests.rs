use tipo_core::proof_core::{
    config_has_type, ctx_consistent, has_type, resource_safe, run, step, ProofBinding, ProofConfig,
    ProofExpr, ProofLoan, ProofSlot, ProofState, ProofStepError, ProofType, ProofTypeError,
    ProofValue,
};
use tipo_core::{LoanId, ResourceId, TraceEvent};

fn initial_config(expr: ProofExpr) -> ProofConfig {
    ProofConfig::Eval {
        ctx: Vec::new(),
        expr,
        state: ProofState::initial(),
        kont: Vec::new(),
    }
}

fn delete_program() -> ProofExpr {
    ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Delete(0)),
    }
}

fn borrow_program() -> ProofExpr {
    ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::Read(0)),
        }),
    }
}

#[test]
fn typed_delete_run_emits_allocation_and_delete() {
    let expr = delete_program();
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let config = initial_config(expr);
    assert!(config_has_type(&config, ProofType::Unit));

    let executed = run(config).unwrap();
    assert_eq!(
        executed.events,
        vec![
            TraceEvent::Allocate(ResourceId(0)),
            TraceEvent::Delete(ResourceId(0)),
        ]
    );
    assert!(resource_safe(&executed.events));
    let ProofConfig::Done { value, state, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert_eq!(value, ProofValue::Unit);
    assert_eq!(state.deleted, vec![ResourceId(0)]);
    assert!(state.active.is_empty());
}

#[test]
fn typed_borrow_run_emits_balanced_borrow_and_scope_drop() {
    let expr = borrow_program();
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert_eq!(
        executed.events,
        vec![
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
            TraceEvent::Drop(ResourceId(0)),
        ]
    );
    assert!(resource_safe(&executed.events));
    let ProofConfig::Done { state, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert!(state.active.is_empty());
    assert_eq!(state.deleted, vec![ResourceId(0)]);
}

#[test]
fn scope_drop_cleans_an_unused_handle() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Unit),
    };
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert_eq!(
        executed.events,
        vec![
            TraceEvent::Allocate(ResourceId(0)),
            TraceEvent::Drop(ResourceId(0)),
        ]
    );
    assert!(resource_safe(&executed.events));
}

#[test]
fn ill_typed_delete_and_plain_handle_copy_are_rejected() {
    assert_eq!(
        has_type(&[], &ProofExpr::Delete(0), ProofType::Unit),
        Err(ProofTypeError::UnboundVariable(0))
    );
    assert_eq!(
        has_type(
            &[ProofBinding::Owned],
            &ProofExpr::Var(0),
            ProofType::Handle
        ),
        Err(ProofTypeError::ExpectedMove(0))
    );
    assert_eq!(
        has_type(
            &[ProofBinding::BorrowedOwner],
            &ProofExpr::Delete(0),
            ProofType::Unit
        ),
        Err(ProofTypeError::ExpectedOwned(0))
    );
}

#[test]
fn plain_borrow_variable_is_rejected() {
    assert_eq!(
        has_type(
            &[ProofBinding::Borrowed],
            &ProofExpr::Var(0),
            ProofType::Ref
        ),
        Err(ProofTypeError::ExpectedBorrow(0))
    );
}

#[test]
fn every_step_of_a_typed_run_preserves_the_result_type() {
    let mut config = initial_config(borrow_program());
    assert!(config_has_type(&config, ProofType::Unit));
    for _ in 0..32 {
        if matches!(config, ProofConfig::Done { .. }) {
            break;
        }
        let (_, next) = step(&config).unwrap();
        assert!(config_has_type(&next, ProofType::Unit));
        config = next;
    }
    assert!(matches!(config, ProofConfig::Done { .. }));
}

#[test]
fn context_consistency_rejects_a_deleted_owned_slot() {
    let mut state = ProofState::initial();
    state.allocated.push(ResourceId(0));
    state.deleted.push(ResourceId(0));
    assert!(!ctx_consistent(
        &[tipo_core::proof_core::ProofSlot::Owned(ResourceId(0))],
        &state
    ));
}

#[test]
fn run_records_complete_trace() {
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    assert_eq!(executed.steps.len(), executed.step_events.len() + 1);
    assert_eq!(executed.steps.first(), Some(&initial));
    assert_eq!(executed.steps.last(), Some(&executed.config));
    let flattened: Vec<_> = executed.step_events.iter().flatten().cloned().collect();
    assert_eq!(flattened, executed.events);
}

#[test]
fn state_history_matches_antt_cons_order() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Let {
            ty: ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Delete(1)),
        }),
    };
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    let ProofConfig::Done { state, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert_eq!(state.allocated, vec![ResourceId(1), ResourceId(0)]);
    assert_eq!(state.deleted, vec![ResourceId(1), ResourceId(0)]);
}

#[test]
fn nested_loan_history_matches_antt_cons_order() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::WithBorrow {
                owner: 1,
                body: Box::new(ProofExpr::Read(0)),
            }),
        }),
    };
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    let ProofConfig::Done { state, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert!(state.active.is_empty());
    assert_eq!(
        state.seen,
        vec![
            ProofLoan {
                resource: ResourceId(0),
                loan: LoanId(1),
            },
            ProofLoan {
                resource: ResourceId(0),
                loan: LoanId(0),
            },
        ]
    );
}

#[test]
fn delete_with_active_loan_is_rejected() {
    let mut state = ProofState::initial();
    state.allocated.push(ResourceId(0));
    state.active.push(ProofLoan {
        resource: ResourceId(0),
        loan: LoanId(0),
    });
    let config = ProofConfig::Eval {
        ctx: vec![ProofSlot::Owned(ResourceId(0))],
        expr: ProofExpr::Delete(0),
        state,
        kont: Vec::new(),
    };
    assert_eq!(
        step(&config).unwrap_err(),
        ProofStepError::ActiveLoan(ResourceId(0))
    );
}

#[test]
fn bad_borrow_read_is_not_resource_safe() {
    assert!(!resource_safe(&[TraceEvent::ReadBorrow {
        resource: ResourceId(0),
        loan: LoanId(0),
    }]));
}

#[test]
fn begin_discards_a_temporary_handle() {
    let expr = ProofExpr::Begin(Box::new(ProofExpr::NewHandle), Box::new(ProofExpr::Unit));
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert_eq!(
        executed.events,
        vec![
            TraceEvent::Allocate(ResourceId(0)),
            TraceEvent::Drop(ResourceId(0)),
        ]
    );
    assert!(resource_safe(&executed.events));
}

#[test]
fn if_selects_the_typed_branch() {
    let expr = ProofExpr::If(
        Box::new(ProofExpr::Bool(true)),
        Box::new(ProofExpr::Int(7)),
        Box::new(ProofExpr::Int(9)),
    );
    has_type(&[], &expr, ProofType::Int).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert!(executed.events.is_empty());
    let ProofConfig::Done { value, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert_eq!(value, ProofValue::Int(7));
}

#[test]
fn moved_handle_escapes_without_being_dropped() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Move(0)),
    };
    has_type(&[], &expr, ProofType::Handle).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert_eq!(executed.events, vec![TraceEvent::Allocate(ResourceId(0))]);
    let ProofConfig::Done { value, state, .. } = executed.config else {
        panic!("expected done configuration");
    };
    assert_eq!(value, ProofValue::Handle(ResourceId(0)));
    assert!(state.deleted.is_empty());
}

#[test]
fn nested_borrows_keep_the_owner_unmovable_and_balance_loans() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::WithBorrow {
                owner: 1,
                body: Box::new(ProofExpr::Read(0)),
            }),
        }),
    };
    has_type(&[], &expr, ProofType::Unit).unwrap();
    let executed = run(initial_config(expr)).unwrap();
    assert_eq!(
        executed.events,
        vec![
            TraceEvent::Allocate(ResourceId(0)),
            TraceEvent::BorrowStart {
                resource: ResourceId(0),
                loan: LoanId(0),
            },
            TraceEvent::BorrowStart {
                resource: ResourceId(0),
                loan: LoanId(1),
            },
            TraceEvent::ReadBorrow {
                resource: ResourceId(0),
                loan: LoanId(1),
            },
            TraceEvent::BorrowEnd {
                resource: ResourceId(0),
                loan: LoanId(1),
            },
            TraceEvent::BorrowEnd {
                resource: ResourceId(0),
                loan: LoanId(0),
            },
            TraceEvent::Drop(ResourceId(0)),
        ]
    );
    assert!(resource_safe(&executed.events));
}
