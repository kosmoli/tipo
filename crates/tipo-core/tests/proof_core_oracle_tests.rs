#[path = "support/proof_core_oracle.rs"]
mod proof_core_oracle;

use proof_core_oracle::{oracle_has_type, oracle_infer, oracle_run, oracle_step};
use tipo_core::proof_core::{
    has_type, run, step, ProofBinding, ProofConfig, ProofCont, ProofExpr, ProofSlot, ProofState,
    ProofType, ProofValue,
};
use tipo_core::{LoanId, ResourceId, TraceEvent};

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

#[test]
fn oracle_infer_matches_literals_variables_and_control_flow() {
    let cases = [
        (vec![], ProofExpr::Unit, ProofType::Unit),
        (vec![], ProofExpr::Bool(true), ProofType::Bool),
        (vec![], ProofExpr::Int(7), ProofType::Int),
        (vec![], ProofExpr::NewHandle, ProofType::Handle),
        (vec![ProofBinding::Bool], ProofExpr::Var(0), ProofType::Bool),
        (
            vec![],
            ProofExpr::Let {
                ty: ProofType::Int,
                value: Box::new(ProofExpr::Int(1)),
                body: Box::new(ProofExpr::Var(0)),
            },
            ProofType::Int,
        ),
        (
            vec![],
            ProofExpr::Begin(Box::new(ProofExpr::Unit), Box::new(ProofExpr::Int(2))),
            ProofType::Int,
        ),
        (
            vec![],
            ProofExpr::If(
                Box::new(ProofExpr::Bool(true)),
                Box::new(ProofExpr::Int(1)),
                Box::new(ProofExpr::Int(2)),
            ),
            ProofType::Int,
        ),
    ];
    for (bindings, expr, expected) in cases {
        assert_eq!(oracle_infer(&bindings, &expr), Ok(expected));
        assert_eq!(oracle_has_type(&bindings, &expr, expected), Ok(()));
    }
}

#[test]
fn oracle_infer_preserves_exact_errors() {
    assert_eq!(
        oracle_infer(&[], &ProofExpr::Var(3)),
        Err(tipo_core::proof_core::ProofTypeError::UnboundVariable(3))
    );
    assert_eq!(
        oracle_infer(&[ProofBinding::Owned], &ProofExpr::Var(0)),
        Err(tipo_core::proof_core::ProofTypeError::ExpectedMove(0))
    );
    assert_eq!(
        oracle_infer(&[ProofBinding::Borrowed], &ProofExpr::Var(0)),
        Err(tipo_core::proof_core::ProofTypeError::ExpectedBorrow(0))
    );
    assert_eq!(
        oracle_infer(
            &[],
            &ProofExpr::Let {
                ty: ProofType::Bool,
                value: Box::new(ProofExpr::Int(1)),
                body: Box::new(ProofExpr::Unit),
            },
        ),
        Err(tipo_core::proof_core::ProofTypeError::TypeMismatch {
            expected: ProofType::Bool,
            found: ProofType::Int,
        })
    );
}

#[test]
fn oracle_step_matches_literals_allocation_and_lookup() {
    let state = ProofState::initial();
    assert_eq!(
        oracle_step(&eval(vec![], ProofExpr::Unit, state.clone(), vec![])),
        Ok((
            vec![],
            done(vec![], ProofValue::Unit, state.clone(), vec![])
        ))
    );
    assert_eq!(
        oracle_step(&eval(vec![], ProofExpr::NewHandle, state.clone(), vec![])),
        Ok((
            vec![TraceEvent::Allocate(ResourceId(0))],
            done(
                vec![],
                ProofValue::Handle(ResourceId(0)),
                ProofState {
                    next_id: 1,
                    allocated: vec![ResourceId(0)],
                    ..state.clone()
                },
                vec![],
            )
        ))
    );
    assert_eq!(
        oracle_step(&eval(
            vec![ProofSlot::Int(9)],
            ProofExpr::Var(0),
            state.clone(),
            vec![],
        )),
        Ok((
            vec![],
            done(vec![ProofSlot::Int(9)], ProofValue::Int(9), state, vec![],)
        ))
    );
}

#[test]
fn oracle_step_matches_move_delete_and_guard_order() {
    let live = ProofState {
        next_id: 1,
        allocated: vec![ResourceId(0)],
        ..ProofState::initial()
    };
    assert_eq!(
        oracle_step(&eval(
            vec![ProofSlot::Owned(ResourceId(0))],
            ProofExpr::Move(0),
            live.clone(),
            vec![],
        )),
        Ok((
            vec![],
            done(
                vec![ProofSlot::Moved(ResourceId(0))],
                ProofValue::Handle(ResourceId(0)),
                live.clone(),
                vec![],
            )
        ))
    );
    assert_eq!(
        oracle_step(&eval(
            vec![ProofSlot::Owned(ResourceId(0))],
            ProofExpr::Delete(0),
            live.clone(),
            vec![],
        )),
        Ok((
            vec![TraceEvent::Delete(ResourceId(0))],
            done(
                vec![ProofSlot::Deleted(ResourceId(0))],
                ProofValue::Unit,
                ProofState {
                    deleted: vec![ResourceId(0)],
                    ..live
                },
                vec![],
            )
        ))
    );
    assert_eq!(
        oracle_step(&eval(
            vec![ProofSlot::Owned(ResourceId(0))],
            ProofExpr::Delete(0),
            ProofState::initial(),
            vec![],
        )),
        Err(tipo_core::proof_core::ProofStepError::DeadResource(
            ResourceId(0)
        ))
    );
}

#[test]
fn oracle_step_matches_let_cleanup_and_begin_discard() {
    let state = ProofState {
        next_id: 1,
        allocated: vec![ResourceId(0)],
        ..ProofState::initial()
    };
    assert_eq!(
        oracle_step(&done(
            vec![ProofSlot::Owned(ResourceId(0))],
            ProofValue::Unit,
            state.clone(),
            vec![ProofCont::LetBody {
                ctx: vec![],
                ty: ProofType::Handle,
                body: ProofExpr::Unit,
            }],
        )),
        Ok((
            vec![TraceEvent::Drop(ResourceId(0))],
            done(
                vec![],
                ProofValue::Unit,
                ProofState {
                    deleted: vec![ResourceId(0)],
                    ..state.clone()
                },
                vec![],
            )
        ))
    );
    assert_eq!(
        oracle_step(&done(
            vec![],
            ProofValue::Handle(ResourceId(0)),
            state.clone(),
            vec![ProofCont::Begin {
                ctx: vec![],
                body: ProofExpr::Unit,
            }],
        )),
        Ok((
            vec![TraceEvent::Drop(ResourceId(0))],
            eval(
                vec![],
                ProofExpr::Unit,
                ProofState {
                    deleted: vec![ResourceId(0)],
                    ..state
                },
                vec![],
            )
        ))
    );
}

#[test]
fn oracle_step_matches_borrow_read_and_return() {
    let state = ProofState {
        next_id: 1,
        next_loan: 1,
        allocated: vec![ResourceId(0)],
        active: vec![tipo_core::proof_core::ProofLoan {
            resource: ResourceId(0),
            loan: LoanId(0),
        }],
        seen: vec![tipo_core::proof_core::ProofLoan {
            resource: ResourceId(0),
            loan: LoanId(0),
        }],
        ..ProofState::initial()
    };
    assert_eq!(
        oracle_step(&eval(
            vec![ProofSlot::Borrowed {
                resource: ResourceId(0),
                loan: LoanId(0),
            }],
            ProofExpr::Read(0),
            state.clone(),
            vec![],
        )),
        Ok((
            vec![TraceEvent::ReadBorrow {
                resource: ResourceId(0),
                loan: LoanId(0),
            }],
            done(
                vec![ProofSlot::Borrowed {
                    resource: ResourceId(0),
                    loan: LoanId(0),
                }],
                ProofValue::Unit,
                state,
                vec![],
            )
        ))
    );
}

#[test]
fn oracle_run_matches_complete_history_and_step_limit() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Delete(0)),
    };
    let initial = eval(vec![], expr, ProofState::initial(), vec![]);
    assert_eq!(oracle_run(initial.clone()), run(initial));
}

fn next_random(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    *state
}

fn random_expr(state: &mut u64, depth: usize) -> ProofExpr {
    let choice = next_random(state) % if depth == 0 { 5 } else { 11 };
    match choice {
        0 => ProofExpr::Unit,
        1 => ProofExpr::Bool(next_random(state) & 1 == 0),
        2 => ProofExpr::Int(next_random(state) % 8),
        3 => ProofExpr::NewHandle,
        4 => ProofExpr::Var((next_random(state) % 5) as usize),
        5 => ProofExpr::Let {
            ty: match next_random(state) % 5 {
                0 => ProofType::Unit,
                1 => ProofType::Bool,
                2 => ProofType::Int,
                3 => ProofType::Handle,
                _ => ProofType::Ref,
            },
            value: Box::new(random_expr(state, depth - 1)),
            body: Box::new(random_expr(state, depth - 1)),
        },
        6 => ProofExpr::Begin(
            Box::new(random_expr(state, depth - 1)),
            Box::new(random_expr(state, depth - 1)),
        ),
        7 => ProofExpr::If(
            Box::new(random_expr(state, depth - 1)),
            Box::new(random_expr(state, depth - 1)),
            Box::new(random_expr(state, depth - 1)),
        ),
        8 => ProofExpr::Move((next_random(state) % 5) as usize),
        9 => ProofExpr::Delete((next_random(state) % 5) as usize),
        _ => ProofExpr::WithBorrow {
            owner: (next_random(state) % 5) as usize,
            body: Box::new(random_expr(state, depth - 1)),
        },
    }
}

fn random_binding(state: &mut u64) -> ProofBinding {
    match next_random(state) % 8 {
        0 => ProofBinding::Unit,
        1 => ProofBinding::Bool,
        2 => ProofBinding::Int,
        3 => ProofBinding::Owned,
        4 => ProofBinding::BorrowedOwner,
        5 => ProofBinding::Moved,
        6 => ProofBinding::Deleted,
        _ => ProofBinding::Borrowed,
    }
}

fn random_slot(state: &mut u64) -> ProofSlot {
    match next_random(state) % 8 {
        0 => ProofSlot::Unit,
        1 => ProofSlot::Bool(next_random(state) & 1 == 0),
        2 => ProofSlot::Int(next_random(state) % 8),
        3 => ProofSlot::Owned(ResourceId(next_random(state) % 4)),
        4 => ProofSlot::BorrowedOwner(ResourceId(next_random(state) % 4)),
        5 => ProofSlot::Moved(ResourceId(next_random(state) % 4)),
        6 => ProofSlot::Deleted(ResourceId(next_random(state) % 4)),
        _ => ProofSlot::Borrowed {
            resource: ResourceId(next_random(state) % 4),
            loan: LoanId(next_random(state) % 4),
        },
    }
}

fn random_ctx(state: &mut u64) -> Vec<ProofSlot> {
    let len = (next_random(state) % 5) as usize;
    (0..len).map(|_| random_slot(state)).collect()
}

fn random_state(state: &mut u64) -> ProofState {
    let allocated_len = (next_random(state) % 4) as usize;
    let deleted_len = (next_random(state) % 4) as usize;
    let active_len = (next_random(state) % 4) as usize;
    let seen_len = (next_random(state) % 4) as usize;
    ProofState {
        next_id: next_random(state) % 4,
        next_loan: next_random(state) % 4,
        allocated: (0..allocated_len)
            .map(|_| ResourceId(next_random(state) % 4))
            .collect(),
        deleted: (0..deleted_len)
            .map(|_| ResourceId(next_random(state) % 4))
            .collect(),
        active: (0..active_len)
            .map(|_| tipo_core::proof_core::ProofLoan {
                resource: ResourceId(next_random(state) % 4),
                loan: LoanId(next_random(state) % 4),
            })
            .collect(),
        seen: (0..seen_len)
            .map(|_| tipo_core::proof_core::ProofLoan {
                resource: ResourceId(next_random(state) % 4),
                loan: LoanId(next_random(state) % 4),
            })
            .collect(),
    }
}

fn random_kont(state: &mut u64) -> Vec<ProofCont> {
    let len = (next_random(state) % 3) as usize;
    (0..len)
        .map(|_| match next_random(state) % 5 {
            0 => ProofCont::Let {
                ctx: random_ctx(state),
                ty: match next_random(state) % 5 {
                    0 => ProofType::Unit,
                    1 => ProofType::Bool,
                    2 => ProofType::Int,
                    3 => ProofType::Handle,
                    _ => ProofType::Ref,
                },
                body: random_expr(state, 1),
            },
            1 => ProofCont::LetBody {
                ctx: random_ctx(state),
                ty: ProofType::Handle,
                body: random_expr(state, 1),
            },
            2 => ProofCont::Begin {
                ctx: random_ctx(state),
                body: random_expr(state, 1),
            },
            3 => ProofCont::If {
                ctx: random_ctx(state),
                then_expr: random_expr(state, 1),
                else_expr: random_expr(state, 1),
            },
            _ => ProofCont::Borrow {
                outer: random_ctx(state),
                inner_outer: random_ctx(state),
                resource: ResourceId(next_random(state) % 4),
                loan: LoanId(next_random(state) % 4),
            },
        })
        .collect()
}

fn random_config(state: &mut u64) -> ProofConfig {
    if next_random(state) & 1 == 0 {
        eval(
            random_ctx(state),
            random_expr(state, 3),
            random_state(state),
            random_kont(state),
        )
    } else {
        done(
            random_ctx(state),
            match next_random(state) % 4 {
                0 => ProofValue::Unit,
                1 => ProofValue::Bool(next_random(state) & 1 == 0),
                2 => ProofValue::Int(next_random(state) % 8),
                _ => ProofValue::Handle(ResourceId(next_random(state) % 4)),
            },
            random_state(state),
            random_kont(state),
        )
    }
}

#[test]
fn deterministic_differential_matches_exact_typing_and_steps() {
    let mut state = 0x5eed_c0de_2191_4a17;
    for _ in 0..2_000 {
        let bindings = (0..(next_random(&mut state) % 5) as usize)
            .map(|_| random_binding(&mut state))
            .collect::<Vec<_>>();
        let expr = random_expr(&mut state, 3);
        for expected in [
            ProofType::Unit,
            ProofType::Bool,
            ProofType::Int,
            ProofType::Handle,
            ProofType::Ref,
        ] {
            assert_eq!(
                oracle_has_type(&bindings, &expr, expected),
                has_type(&bindings, &expr, expected),
                "expr={expr:?}, bindings={bindings:?}, expected={expected:?}"
            );
        }
    }
    for _ in 0..5_000 {
        let config = random_config(&mut state);
        assert_eq!(oracle_step(&config), step(&config), "config={config:?}");
    }
}

fn nest_begin(count: usize, body: ProofExpr) -> ProofExpr {
    let mut expr = body;
    for _ in 0..count {
        expr = ProofExpr::Begin(Box::new(ProofExpr::Unit), Box::new(expr));
    }
    expr
}

#[test]
fn oracle_run_pins_the_1024_step_boundary() {
    let success = eval(
        vec![],
        nest_begin(340, ProofExpr::Unit),
        ProofState::initial(),
        vec![],
    );
    assert_eq!(oracle_run(success.clone()), run(success));

    let limit = eval(
        vec![],
        nest_begin(341, ProofExpr::Unit),
        ProofState::initial(),
        vec![],
    );
    assert_eq!(
        oracle_run(limit.clone()),
        Err(tipo_core::proof_core::ProofStepError::StepLimit)
    );
    assert_eq!(
        run(limit),
        Err(tipo_core::proof_core::ProofStepError::StepLimit)
    );
}

#[test]
fn oracle_run_pins_terminal_and_stuck_precedence() {
    let last_success = eval(
        vec![],
        ProofExpr::Unit,
        ProofState::initial(),
        (0..511)
            .map(|_| ProofCont::Begin {
                ctx: vec![],
                body: ProofExpr::Unit,
            })
            .collect(),
    );
    let expected = oracle_run(last_success.clone());
    assert!(expected.is_ok(), "1023-transition run must succeed");
    let expected = expected.unwrap();
    assert_eq!(expected.steps.len(), 1024);
    assert_eq!(expected.step_events.len(), 1023);
    assert!(expected.events.is_empty());
    assert_eq!(run(last_success), Ok(expected));

    let initial = done(vec![], ProofValue::Unit, ProofState::initial(), vec![]);
    let initial_run = oracle_run(initial.clone());
    assert!(initial_run.is_ok(), "initial Done must succeed");
    let initial_run = initial_run.unwrap();
    assert_eq!(initial_run.steps, vec![initial.clone()]);
    assert!(initial_run.events.is_empty());
    assert!(initial_run.step_events.is_empty());
    assert_eq!(initial_run.config, initial);
    assert_eq!(run(initial), Ok(initial_run));

    let immediate = eval(vec![], ProofExpr::Delete(0), ProofState::initial(), vec![]);
    assert_eq!(
        oracle_run(immediate.clone()),
        Err(tipo_core::proof_core::ProofStepError::UnboundVariable(0))
    );
    assert_eq!(
        run(immediate),
        Err(tipo_core::proof_core::ProofStepError::UnboundVariable(0))
    );

    let last_stuck = eval(
        vec![],
        nest_begin(341, ProofExpr::Delete(0)),
        ProofState::initial(),
        vec![],
    );
    assert_eq!(
        oracle_run(last_stuck.clone()),
        Err(tipo_core::proof_core::ProofStepError::UnboundVariable(0))
    );
    assert_eq!(
        run(last_stuck),
        Err(tipo_core::proof_core::ProofStepError::UnboundVariable(0))
    );
}

#[test]
fn continuation_returns_preserve_rust_context_semantics() {
    let invalid = tipo_core::proof_core::ProofStepError::InvalidContext;
    let successful = vec![
        (
            done(
                vec![ProofSlot::Unit],
                ProofValue::Int(1),
                ProofState::initial(),
                vec![ProofCont::Let {
                    ctx: vec![],
                    ty: ProofType::Int,
                    body: ProofExpr::Int(2),
                }],
            ),
            eval(
                vec![ProofSlot::Int(1)],
                ProofExpr::Int(2),
                ProofState::initial(),
                vec![ProofCont::LetBody {
                    ctx: vec![],
                    ty: ProofType::Int,
                    body: ProofExpr::Int(2),
                }],
            ),
        ),
        (
            done(
                vec![ProofSlot::Unit],
                ProofValue::Unit,
                ProofState::initial(),
                vec![ProofCont::Begin {
                    ctx: vec![],
                    body: ProofExpr::Unit,
                }],
            ),
            eval(vec![], ProofExpr::Unit, ProofState::initial(), vec![]),
        ),
        (
            done(
                vec![ProofSlot::Unit],
                ProofValue::Bool(true),
                ProofState::initial(),
                vec![ProofCont::If {
                    ctx: vec![],
                    then_expr: ProofExpr::Int(1),
                    else_expr: ProofExpr::Int(2),
                }],
            ),
            eval(vec![], ProofExpr::Int(1), ProofState::initial(), vec![]),
        ),
        (
            done(
                vec![ProofSlot::Int(1), ProofSlot::Unit],
                ProofValue::Int(1),
                ProofState::initial(),
                vec![ProofCont::LetBody {
                    ctx: vec![],
                    ty: ProofType::Int,
                    body: ProofExpr::Unit,
                }],
            ),
            done(
                vec![ProofSlot::Unit],
                ProofValue::Int(1),
                ProofState::initial(),
                vec![],
            ),
        ),
    ];
    for (config, expected) in successful {
        assert_eq!(step(&config), Ok((vec![], expected.clone())), "{config:?}");
        assert_eq!(oracle_step(&config), Ok((vec![], expected)), "{config:?}");
    }

    let rejected = vec![
        done(
            vec![ProofSlot::BorrowedOwner(ResourceId(0))],
            ProofValue::Unit,
            ProofState::initial(),
            vec![ProofCont::LetBody {
                ctx: vec![],
                ty: ProofType::Handle,
                body: ProofExpr::Unit,
            }],
        ),
        done(
            vec![ProofSlot::Borrowed {
                resource: ResourceId(1),
                loan: LoanId(0),
            }],
            ProofValue::Unit,
            ProofState {
                active: vec![tipo_core::proof_core::ProofLoan {
                    resource: ResourceId(0),
                    loan: LoanId(0),
                }],
                ..ProofState::initial()
            },
            vec![ProofCont::Borrow {
                outer: vec![],
                inner_outer: vec![],
                resource: ResourceId(0),
                loan: LoanId(0),
            }],
        ),
        done(
            vec![
                ProofSlot::Borrowed {
                    resource: ResourceId(0),
                    loan: LoanId(0),
                },
                ProofSlot::Unit,
            ],
            ProofValue::Unit,
            ProofState {
                active: vec![tipo_core::proof_core::ProofLoan {
                    resource: ResourceId(0),
                    loan: LoanId(0),
                }],
                ..ProofState::initial()
            },
            vec![ProofCont::Borrow {
                outer: vec![],
                inner_outer: vec![],
                resource: ResourceId(0),
                loan: LoanId(0),
            }],
        ),
    ];
    for config in rejected {
        assert_eq!(step(&config), Err(invalid.clone()), "{config:?}");
        assert_eq!(oracle_step(&config), Err(invalid.clone()), "{config:?}");
    }
}
