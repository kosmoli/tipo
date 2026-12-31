use tipo_core::proof_core::{
    step, step_f, step_fails, ProofConfig, ProofCont, ProofExpr, ProofLoan, ProofSlot, ProofState,
    ProofStepError, ProofStepFails, ProofStepFailure, ProofStepResult, ProofType, ProofValue,
};
use tipo_core::{LoanId, ResourceId};

fn empty_state() -> ProofState {
    ProofState::default()
}

fn eval(
    ctx: Vec<ProofSlot>,
    expr: ProofExpr,
    state: ProofState,
    kont: Vec<ProofCont>,
) -> ProofConfig {
    ProofConfig::Eval {
        ctx,
        expr,
        state,
        kont,
    }
}

fn done(
    ctx: Vec<ProofSlot>,
    value: ProofValue,
    state: ProofState,
    kont: Vec<ProofCont>,
) -> ProofConfig {
    ProofConfig::Done {
        ctx,
        value,
        state,
        kont,
    }
}

fn assert_failure(config: &ProofConfig, expected: ProofStepFails, legacy: ProofStepError) {
    assert_eq!(step_fails(config), Some(expected));
    assert_eq!(step(config), Err(legacy));
    assert!(matches!(step_f(config), ProofStepResult::Stuck));
    if let Some(ProofStepFails::Failure(ProofStepFailure::Legacy(_))) = step_fails(config) {
        panic!("known fixture unexpectedly used the legacy fallback: {config:?}");
    }
}

#[test]
fn unbound_variable_preserves_the_requested_index() {
    let config = eval(Vec::new(), ProofExpr::Var(3), empty_state(), Vec::new());
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::VarUnbound { index: 3 }),
        ProofStepError::UnboundVariable(3),
    );
}

#[test]
fn variable_slot_shapes_remain_distinct_and_keep_legacy_zero_index() {
    let cases = [
        (
            ProofSlot::Owned(ResourceId(7)),
            ProofStepFailure::VarOwned {
                index: 0,
                resource: ResourceId(7),
            },
            ProofStepError::ExpectedMove(0),
        ),
        (
            ProofSlot::BorrowedOwner(ResourceId(7)),
            ProofStepFailure::VarBorrowedOwner {
                index: 0,
                resource: ResourceId(7),
            },
            ProofStepError::ExpectedMove(0),
        ),
        (
            ProofSlot::Moved(ResourceId(7)),
            ProofStepFailure::VarMoved {
                index: 0,
                resource: ResourceId(7),
            },
            ProofStepError::ExpectedMove(0),
        ),
        (
            ProofSlot::Deleted(ResourceId(7)),
            ProofStepFailure::VarDeleted {
                index: 0,
                resource: ResourceId(7),
            },
            ProofStepError::ExpectedMove(0),
        ),
        (
            ProofSlot::Borrowed {
                resource: ResourceId(7),
                loan: LoanId(9),
            },
            ProofStepFailure::VarBorrowed {
                index: 0,
                resource: ResourceId(7),
                loan: LoanId(9),
            },
            ProofStepError::ExpectedBorrow(0),
        ),
    ];
    for (slot, failure, legacy) in cases {
        let config = eval(vec![slot], ProofExpr::Var(0), empty_state(), Vec::new());
        assert_failure(&config, ProofStepFails::Failure(failure), legacy);
    }
}

#[test]
fn duplicate_resource_preserves_history_reason_and_allocated_precedence() {
    let deleted = ProofState {
        next_id: 7,
        deleted: vec![ResourceId(7)],
        ..empty_state()
    };
    let config = eval(Vec::new(), ProofExpr::NewHandle, deleted, Vec::new());
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::NewDuplicateResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DuplicateResourceReason::Deleted,
        }),
        ProofStepError::DuplicateResource(ResourceId(7)),
    );

    let both = ProofState {
        next_id: 7,
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        ..empty_state()
    };
    let config = eval(Vec::new(), ProofExpr::NewHandle, both, Vec::new());
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::NewDuplicateResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DuplicateResourceReason::Allocated,
        }),
        ProofStepError::DuplicateResource(ResourceId(7)),
    );
}

#[test]
fn delete_checks_liveness_before_active_loans() {
    let state = ProofState {
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        active: vec![ProofLoan {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ..empty_state()
    };
    let config = eval(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofExpr::Delete(0),
        state,
        Vec::new(),
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::DeleteDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Deleted,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );

    let live = ProofState {
        allocated: vec![ResourceId(7)],
        active: vec![ProofLoan {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ..empty_state()
    };
    let config = eval(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofExpr::Delete(0),
        live,
        Vec::new(),
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::DeleteActiveLoan {
            resource: ResourceId(7),
        }),
        ProofStepError::ActiveLoan(ResourceId(7)),
    );
}

#[test]
fn let_return_checks_binding_before_value_shape() {
    let config = done(
        Vec::new(),
        ProofValue::Unit,
        empty_state(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: ProofType::Ref,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::LetReturnNoBinding { ty: ProofType::Ref }),
        ProofStepError::InvalidContext,
    );

    let config = done(
        Vec::new(),
        ProofValue::Bool(true),
        empty_state(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: ProofType::Int,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::LetReturnValueMismatch {
            expected: ProofType::Int,
            found: ProofType::Bool,
        }),
        ProofStepError::TypeMismatch {
            expected: ProofType::Int,
            found: ProofType::Bool,
        },
    );
}

#[test]
fn let_body_distinguishes_empty_context_from_cleanup_failure() {
    let config = done(
        Vec::new(),
        ProofValue::Unit,
        empty_state(),
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: ProofType::Unit,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::LetBodyNoContext),
        ProofStepError::InvalidContext,
    );

    let state = ProofState {
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        active: vec![ProofLoan {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ..empty_state()
    };
    let config = done(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofValue::Unit,
        state,
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::LetBodyCleanupDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Deleted,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );
}

#[test]
fn same_handle_keep_precedes_cleanup_failure() {
    let state = ProofState {
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        active: vec![ProofLoan {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ..empty_state()
    };
    let config = done(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofValue::Handle(ResourceId(7)),
        state.clone(),
        vec![ProofCont::LetBody {
            ctx: vec![ProofSlot::Unit],
            ty: ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    assert_eq!(
        step(&config),
        Ok((
            Vec::new(),
            done(
                Vec::new(),
                ProofValue::Handle(ResourceId(7)),
                state,
                Vec::new(),
            ),
        ))
    );
    assert_eq!(step_fails(&config), None);
    assert!(matches!(
        step_f(&config),
        ProofStepResult::Step { events, .. } if events.is_empty()
    ));
}

#[test]
fn if_non_bool_preserves_the_found_type() {
    let config = done(
        Vec::new(),
        ProofValue::Int(9),
        empty_state(),
        vec![ProofCont::If {
            ctx: Vec::new(),
            then_expr: ProofExpr::Unit,
            else_expr: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::IfNonBool {
            found: ProofType::Int,
        }),
        ProofStepError::TypeMismatch {
            expected: ProofType::Bool,
            found: ProofType::Int,
        },
    );
}

#[test]
fn borrow_start_checks_liveness_before_duplicate_loan() {
    let state = ProofState {
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        seen: vec![ProofLoan {
            resource: ResourceId(7),
            loan: LoanId(0),
        }],
        ..empty_state()
    };
    let config = eval(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::Unit),
        },
        state,
        Vec::new(),
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::BorrowStartDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Deleted,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );
}

#[test]
fn read_checks_liveness_before_unknown_loan() {
    let state = ProofState {
        allocated: vec![ResourceId(7)],
        deleted: vec![ResourceId(7)],
        ..empty_state()
    };
    let config = eval(
        vec![ProofSlot::Borrowed {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ProofExpr::Read(0),
        state,
        Vec::new(),
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::ReadDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Deleted,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );
}

#[test]
fn borrow_return_checks_shape_before_unknown_loan() {
    let state = ProofState {
        active: vec![ProofLoan {
            resource: ResourceId(8),
            loan: LoanId(9),
        }],
        ..empty_state()
    };
    let config = done(
        vec![ProofSlot::Borrowed {
            resource: ResourceId(8),
            loan: LoanId(9),
        }],
        ProofValue::Unit,
        state,
        vec![ProofCont::Borrow {
            outer: vec![ProofSlot::Owned(ResourceId(7))],
            inner_outer: vec![ProofSlot::Owned(ResourceId(7))],
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnWrongResource {
            expected: ResourceId(7),
            actual: ResourceId(8),
        }),
        ProofStepError::InvalidContext,
    );
}

#[test]
fn terminal_already_done_is_separate_from_nonterminal_failure() {
    let terminal = done(Vec::new(), ProofValue::Unit, empty_state(), Vec::new());
    assert_eq!(step_fails(&terminal), Some(ProofStepFails::AlreadyDone));
    assert_eq!(step(&terminal), Err(ProofStepError::AlreadyDone));
    assert!(matches!(step_f(&terminal), ProofStepResult::Stuck));

    let nonterminal = done(
        Vec::new(),
        ProofValue::Int(1),
        empty_state(),
        vec![ProofCont::If {
            ctx: Vec::new(),
            then_expr: ProofExpr::Unit,
            else_expr: ProofExpr::Unit,
        }],
    );
    assert_eq!(
        step_fails(&nonterminal),
        Some(ProofStepFails::Failure(ProofStepFailure::IfNonBool {
            found: ProofType::Int,
        }))
    );
}

#[test]
fn move_and_delete_lookup_and_shape_failures_are_distinct() {
    let move_unbound = eval(Vec::new(), ProofExpr::Move(3), empty_state(), Vec::new());
    assert_failure(
        &move_unbound,
        ProofStepFails::Failure(ProofStepFailure::MoveUnbound { index: 3 }),
        ProofStepError::UnboundVariable(3),
    );

    let move_not_owned = eval(
        vec![ProofSlot::Unit],
        ProofExpr::Move(0),
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &move_not_owned,
        ProofStepFails::Failure(ProofStepFailure::MoveNotOwned {
            index: 0,
            slot: ProofSlot::Unit,
        }),
        ProofStepError::ExpectedOwned(0),
    );

    let delete_unbound = eval(Vec::new(), ProofExpr::Delete(2), empty_state(), Vec::new());
    assert_failure(
        &delete_unbound,
        ProofStepFails::Failure(ProofStepFailure::DeleteUnbound { index: 2 }),
        ProofStepError::UnboundVariable(2),
    );

    let delete_not_owned = eval(
        vec![ProofSlot::Unit],
        ProofExpr::Delete(0),
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &delete_not_owned,
        ProofStepFails::Failure(ProofStepFailure::DeleteNotOwned {
            index: 0,
            slot: ProofSlot::Unit,
        }),
        ProofStepError::ExpectedOwned(0),
    );
}

#[test]
fn move_dead_resource_distinguishes_unallocated_from_deleted() {
    let config = eval(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofExpr::Move(0),
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &config,
        ProofStepFails::Failure(ProofStepFailure::MoveDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Unallocated,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );
}

#[test]
fn let_body_cleanup_distinguishes_invalid_slot_from_active_loan() {
    let invalid = done(
        vec![ProofSlot::BorrowedOwner(ResourceId(7))],
        ProofValue::Unit,
        empty_state(),
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &invalid,
        ProofStepFails::Failure(ProofStepFailure::LetBodyCleanupInvalidSlot {
            slot: ProofSlot::BorrowedOwner(ResourceId(7)),
            value: ProofValue::Unit,
        }),
        ProofStepError::InvalidContext,
    );

    let active = done(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofValue::Unit,
        ProofState {
            allocated: vec![ResourceId(7)],
            active: vec![ProofLoan {
                resource: ResourceId(7),
                loan: LoanId(9),
            }],
            ..empty_state()
        },
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &active,
        ProofStepFails::Failure(ProofStepFailure::LetBodyCleanupActiveLoan {
            resource: ResourceId(7),
        }),
        ProofStepError::ActiveLoan(ResourceId(7)),
    );
}

#[test]
fn begin_discard_distinguishes_dead_resource_from_active_loan() {
    let dead = done(
        Vec::new(),
        ProofValue::Handle(ResourceId(7)),
        ProofState {
            allocated: vec![ResourceId(7)],
            deleted: vec![ResourceId(7)],
            ..empty_state()
        },
        vec![ProofCont::Begin {
            ctx: Vec::new(),
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &dead,
        ProofStepFails::Failure(ProofStepFailure::BeginDiscardDeadResource {
            resource: ResourceId(7),
            reason: tipo_core::proof_core::DeadResourceReason::Deleted,
        }),
        ProofStepError::DeadResource(ResourceId(7)),
    );

    let active = done(
        Vec::new(),
        ProofValue::Handle(ResourceId(7)),
        ProofState {
            allocated: vec![ResourceId(7)],
            active: vec![ProofLoan {
                resource: ResourceId(7),
                loan: LoanId(9),
            }],
            ..empty_state()
        },
        vec![ProofCont::Begin {
            ctx: Vec::new(),
            body: ProofExpr::Unit,
        }],
    );
    assert_failure(
        &active,
        ProofStepFails::Failure(ProofStepFailure::BeginDiscardActiveLoan {
            resource: ResourceId(7),
        }),
        ProofStepError::ActiveLoan(ResourceId(7)),
    );
}

#[test]
fn borrow_start_lookup_shape_and_duplicate_loan_are_distinct() {
    let unbound = eval(
        Vec::new(),
        ProofExpr::WithBorrow {
            owner: 3,
            body: Box::new(ProofExpr::Unit),
        },
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &unbound,
        ProofStepFails::Failure(ProofStepFailure::BorrowStartUnbound { index: 3 }),
        ProofStepError::UnboundVariable(3),
    );

    let not_ownable = eval(
        vec![ProofSlot::Unit],
        ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::Unit),
        },
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &not_ownable,
        ProofStepFails::Failure(ProofStepFailure::BorrowStartNotOwnable {
            index: 0,
            slot: ProofSlot::Unit,
        }),
        ProofStepError::ExpectedOwned(0),
    );

    let duplicate = eval(
        vec![ProofSlot::Owned(ResourceId(7))],
        ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::Unit),
        },
        ProofState {
            allocated: vec![ResourceId(7)],
            seen: vec![ProofLoan {
                resource: ResourceId(7),
                loan: LoanId(0),
            }],
            ..empty_state()
        },
        Vec::new(),
    );
    assert_failure(
        &duplicate,
        ProofStepFails::Failure(ProofStepFailure::BorrowStartDuplicateLoan { loan: LoanId(0) }),
        ProofStepError::DuplicateLoan(LoanId(0)),
    );
}

#[test]
fn read_lookup_shape_and_unknown_loan_are_distinct() {
    let unbound = eval(Vec::new(), ProofExpr::Read(3), empty_state(), Vec::new());
    assert_failure(
        &unbound,
        ProofStepFails::Failure(ProofStepFailure::ReadUnbound { index: 3 }),
        ProofStepError::UnboundVariable(3),
    );

    let not_borrow = eval(
        vec![ProofSlot::Unit],
        ProofExpr::Read(0),
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &not_borrow,
        ProofStepFails::Failure(ProofStepFailure::ReadNotBorrow {
            index: 0,
            slot: ProofSlot::Unit,
        }),
        ProofStepError::ExpectedBorrow(0),
    );

    let unknown = eval(
        vec![ProofSlot::Borrowed {
            resource: ResourceId(7),
            loan: LoanId(9),
        }],
        ProofExpr::Read(0),
        ProofState {
            allocated: vec![ResourceId(7)],
            ..empty_state()
        },
        Vec::new(),
    );
    assert_failure(
        &unknown,
        ProofStepFails::Failure(ProofStepFailure::ReadUnknownLoan { loan: LoanId(9) }),
        ProofStepError::UnknownLoan(LoanId(9)),
    );
}

#[test]
fn borrow_return_all_shape_failures_precede_unknown_loan() {
    let cont = ProofCont::Borrow {
        outer: vec![ProofSlot::Owned(ResourceId(7))],
        inner_outer: vec![ProofSlot::Unit],
        resource: ResourceId(7),
        loan: LoanId(9),
    };
    let no_context = done(
        Vec::new(),
        ProofValue::Unit,
        empty_state(),
        vec![cont.clone()],
    );
    assert_failure(
        &no_context,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnNoContext),
        ProofStepError::InvalidContext,
    );

    let invalid_head = done(
        vec![ProofSlot::Unit],
        ProofValue::Unit,
        empty_state(),
        vec![cont.clone()],
    );
    assert_failure(
        &invalid_head,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnInvalidHead {
            actual: ProofSlot::Unit,
        }),
        ProofStepError::InvalidContext,
    );

    let wrong_loan = done(
        vec![
            ProofSlot::Borrowed {
                resource: ResourceId(7),
                loan: LoanId(8),
            },
            ProofSlot::Unit,
        ],
        ProofValue::Unit,
        empty_state(),
        vec![cont.clone()],
    );
    assert_failure(
        &wrong_loan,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnWrongLoan {
            expected: LoanId(9),
            actual: LoanId(8),
        }),
        ProofStepError::InvalidContext,
    );

    let wrong_inner = done(
        vec![
            ProofSlot::Borrowed {
                resource: ResourceId(7),
                loan: LoanId(9),
            },
            ProofSlot::Int(1),
        ],
        ProofValue::Unit,
        empty_state(),
        vec![cont.clone()],
    );
    assert_failure(
        &wrong_inner,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnWrongInnerContext {
            expected: vec![ProofSlot::Unit],
            actual: vec![ProofSlot::Int(1)],
        }),
        ProofStepError::InvalidContext,
    );

    let unknown = done(
        vec![
            ProofSlot::Borrowed {
                resource: ResourceId(7),
                loan: LoanId(9),
            },
            ProofSlot::Unit,
        ],
        ProofValue::Unit,
        empty_state(),
        vec![cont],
    );
    assert_failure(
        &unknown,
        ProofStepFails::Failure(ProofStepFailure::BorrowReturnUnknownLoan { loan: LoanId(9) }),
        ProofStepError::UnknownLoan(LoanId(9)),
    );
}

#[test]
fn legacy_zero_index_and_display_quirks_are_preserved() {
    let var = eval(
        vec![
            ProofSlot::Unit,
            ProofSlot::Unit,
            ProofSlot::Unit,
            ProofSlot::Moved(ResourceId(7)),
        ],
        ProofExpr::Var(3),
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &var,
        ProofStepFails::Failure(ProofStepFailure::VarMoved {
            index: 3,
            resource: ResourceId(7),
        }),
        ProofStepError::ExpectedMove(0),
    );
    assert_eq!(
        ProofStepError::ExpectedMove(0).to_string(),
        "handle at 0 requires move"
    );

    let borrow = eval(
        vec![
            ProofSlot::Unit,
            ProofSlot::Unit,
            ProofSlot::Unit,
            ProofSlot::Unit,
        ],
        ProofExpr::WithBorrow {
            owner: 3,
            body: Box::new(ProofExpr::Unit),
        },
        empty_state(),
        Vec::new(),
    );
    assert_failure(
        &borrow,
        ProofStepFails::Failure(ProofStepFailure::BorrowStartNotOwnable {
            index: 3,
            slot: ProofSlot::Unit,
        }),
        ProofStepError::ExpectedOwned(0),
    );
    assert_eq!(
        ProofStepError::InvalidContext.to_string(),
        "invalid runtime context"
    );
}

#[test]
fn successful_steps_have_no_structured_failure() {
    let configs = vec![
        eval(Vec::new(), ProofExpr::Unit, empty_state(), Vec::new()),
        eval(Vec::new(), ProofExpr::NewHandle, empty_state(), Vec::new()),
        eval(
            vec![ProofSlot::Owned(ResourceId(7))],
            ProofExpr::Delete(0),
            ProofState {
                allocated: vec![ResourceId(7)],
                ..empty_state()
            },
            Vec::new(),
        ),
    ];
    for config in configs {
        assert_eq!(step_fails(&config), None);
        assert!(matches!(step_f(&config), ProofStepResult::Step { .. }));
    }
}

#[test]
fn classifier_agrees_with_step_and_never_uses_legacy_fallback_for_known_cases() {
    let configs = vec![
        eval(Vec::new(), ProofExpr::Var(3), empty_state(), Vec::new()),
        eval(
            vec![ProofSlot::Owned(ResourceId(7))],
            ProofExpr::Delete(0),
            ProofState {
                allocated: vec![ResourceId(7)],
                deleted: vec![ResourceId(7)],
                active: vec![ProofLoan {
                    resource: ResourceId(7),
                    loan: LoanId(9),
                }],
                ..empty_state()
            },
            Vec::new(),
        ),
        done(Vec::new(), ProofValue::Unit, empty_state(), Vec::new()),
    ];
    for config in configs {
        assert_eq!(step_f(&config).is_stuck(), step_fails(&config).is_some());
        assert_eq!(
            step_fails(&config) == Some(ProofStepFails::AlreadyDone),
            config.is_terminal()
        );
        if let Some(ProofStepFails::Failure(ProofStepFailure::Legacy(_))) = step_fails(&config) {
            panic!("known fixture unexpectedly used the legacy fallback: {config:?}");
        }
    }
}
