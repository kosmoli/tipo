#[allow(dead_code)]
#[path = "support/proof_core_oracle.rs"]
mod proof_core_oracle;

use proof_core_oracle::oracle_run_f;
use tipo_core::proof_core::{
    run, run_f, ProofConfig, ProofCont, ProofExpr, ProofRunRecord, ProofRunResult, ProofSlot,
    ProofState, ProofStepError, ProofValue, PROOF_CORE_RUN_FUEL,
};
use tipo_core::{ResourceId, TraceEvent};

fn empty_state() -> ProofState {
    ProofState {
        next_id: 0,
        next_loan: 0,
        allocated: Vec::new(),
        deleted: Vec::new(),
        active: Vec::new(),
        seen: Vec::new(),
    }
}

fn state_after_new() -> ProofState {
    ProofState {
        next_id: 1,
        allocated: vec![ResourceId(0)],
        ..empty_state()
    }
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

fn unit_initial() -> ProofConfig {
    eval(Vec::new(), ProofExpr::Unit, empty_state(), Vec::new())
}

fn unit_final() -> ProofConfig {
    done(Vec::new(), ProofValue::Unit, empty_state(), Vec::new())
}

fn unit_record() -> ProofRunRecord {
    ProofRunRecord {
        steps: vec![unit_initial(), unit_final()],
        step_events: vec![Vec::new()],
    }
}

fn assert_record(record: &ProofRunRecord, initial: &ProofConfig) {
    assert!(record.is_well_formed());
    assert_eq!(record.initial(), Some(initial));
    assert_eq!(record.current(), record.steps.last());
    assert_eq!(record.count(), record.step_events.len());
    assert_eq!(record.configs(), record.steps.as_slice());
    assert_eq!(record.step_events(), record.step_events.as_slice());
    assert_eq!(
        record.events(),
        record
            .step_events
            .iter()
            .flat_map(|events| events.iter().cloned())
            .collect::<Vec<_>>()
    );
}

fn assert_outcome_shape(result: &ProofRunResult, fuel: usize, initial: &ProofConfig) {
    let record = result.record();
    assert_record(record, initial);
    match result {
        ProofRunResult::Done(_) | ProofRunResult::Stuck(_) => {
            assert!(record.count() < fuel, "result={result:?}, fuel={fuel}");
        }
        ProofRunResult::Limit(_) => {
            assert_eq!(record.count(), fuel, "result={result:?}, fuel={fuel}");
        }
    }
}

#[test]
fn zero_fuel_always_limits_without_terminal_or_step_checks() {
    let terminal = unit_final();
    let nonterminal = unit_initial();
    assert_eq!(
        run_f(0, terminal.clone()),
        ProofRunResult::Limit(ProofRunRecord {
            steps: vec![terminal.clone()],
            step_events: Vec::new(),
        })
    );
    assert_eq!(
        run_f(0, nonterminal.clone()),
        ProofRunResult::Limit(ProofRunRecord {
            steps: vec![nonterminal.clone()],
            step_events: Vec::new(),
        })
    );
}

#[test]
fn positive_fuel_checks_terminal_before_stepping() {
    let terminal = unit_final();
    assert_eq!(
        run_f(1, terminal.clone()),
        ProofRunResult::Done(ProofRunRecord {
            steps: vec![terminal.clone()],
            step_events: Vec::new(),
        })
    );
}

#[test]
fn unit_and_new_handle_pin_one_step_limit_and_two_step_done() {
    let unit = unit_initial();
    assert_eq!(run_f(1, unit.clone()), ProofRunResult::Limit(unit_record()));
    assert_eq!(run_f(2, unit.clone()), ProofRunResult::Done(unit_record()));

    let new_initial = eval(Vec::new(), ProofExpr::NewHandle, empty_state(), Vec::new());
    let new_final = done(
        Vec::new(),
        ProofValue::Handle(ResourceId(0)),
        state_after_new(),
        Vec::new(),
    );
    let new_record = ProofRunRecord {
        steps: vec![new_initial.clone(), new_final],
        step_events: vec![vec![TraceEvent::Allocate(ResourceId(0))]],
    };
    assert_eq!(
        run_f(1, new_initial.clone()),
        ProofRunResult::Limit(new_record.clone())
    );
    assert_eq!(run_f(2, new_initial), ProofRunResult::Done(new_record));
}

#[test]
fn immediate_stuck_preserves_the_empty_successful_prefix() {
    let initial = eval(Vec::new(), ProofExpr::Var(3), empty_state(), Vec::new());
    let expected = ProofRunRecord {
        steps: vec![initial.clone()],
        step_events: Vec::new(),
    };
    assert_eq!(
        run_f(1, initial.clone()),
        ProofRunResult::Stuck(expected.clone())
    );
    assert_eq!(oracle_run_f(1, initial), ProofRunResult::Stuck(expected));
}

#[test]
fn prefixed_stuck_preserves_three_successful_transitions() {
    let initial = eval(
        Vec::new(),
        ProofExpr::Let {
            ty: tipo_core::proof_core::ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Var(1)),
        },
        empty_state(),
        Vec::new(),
    );
    let new = eval(
        Vec::new(),
        ProofExpr::NewHandle,
        empty_state(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Var(1),
        }],
    );
    let handle = done(
        Vec::new(),
        ProofValue::Handle(ResourceId(0)),
        state_after_new(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Var(1),
        }],
    );
    let bad = eval(
        vec![ProofSlot::Owned(ResourceId(0))],
        ProofExpr::Var(1),
        state_after_new(),
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Var(1),
        }],
    );
    let record = ProofRunRecord {
        steps: vec![initial.clone(), new, handle, bad],
        step_events: vec![
            Vec::new(),
            vec![TraceEvent::Allocate(ResourceId(0))],
            Vec::new(),
        ],
    };
    assert_eq!(
        run_f(3, initial.clone()),
        ProofRunResult::Limit(record.clone())
    );
    assert_eq!(
        run_f(4, initial.clone()),
        ProofRunResult::Stuck(record.clone())
    );
    assert_eq!(oracle_run_f(4, initial), ProofRunResult::Stuck(record));
}

#[test]
fn let_drop_preserves_exact_step_events_and_terminal_state() {
    let initial = eval(
        Vec::new(),
        ProofExpr::Let {
            ty: tipo_core::proof_core::ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Unit),
        },
        empty_state(),
        Vec::new(),
    );
    let new = eval(
        Vec::new(),
        ProofExpr::NewHandle,
        empty_state(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    let handle = done(
        Vec::new(),
        ProofValue::Handle(ResourceId(0)),
        state_after_new(),
        vec![ProofCont::Let {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    let body = eval(
        vec![ProofSlot::Owned(ResourceId(0))],
        ProofExpr::Unit,
        state_after_new(),
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    let body_done = done(
        vec![ProofSlot::Owned(ResourceId(0))],
        ProofValue::Unit,
        state_after_new(),
        vec![ProofCont::LetBody {
            ctx: Vec::new(),
            ty: tipo_core::proof_core::ProofType::Handle,
            body: ProofExpr::Unit,
        }],
    );
    let final_state = ProofState {
        deleted: vec![ResourceId(0)],
        ..state_after_new()
    };
    let final_config = done(Vec::new(), ProofValue::Unit, final_state, Vec::new());
    let record = ProofRunRecord {
        steps: vec![initial.clone(), new, handle, body, body_done, final_config],
        step_events: vec![
            Vec::new(),
            vec![TraceEvent::Allocate(ResourceId(0))],
            Vec::new(),
            Vec::new(),
            vec![TraceEvent::Drop(ResourceId(0))],
        ],
    };
    assert_eq!(
        run_f(5, initial.clone()),
        ProofRunResult::Limit(record.clone())
    );
    assert_eq!(
        run_f(6, initial.clone()),
        ProofRunResult::Done(record.clone())
    );
    assert_eq!(oracle_run_f(6, initial), ProofRunResult::Done(record));
}

fn begin_konts(count: usize, last_body: ProofExpr) -> Vec<ProofCont> {
    (0..count)
        .map(|index| ProofCont::Begin {
            ctx: Vec::new(),
            body: if index + 1 == count {
                last_body.clone()
            } else {
                ProofExpr::Unit
            },
        })
        .collect()
}

#[test]
fn terminal_on_last_permitted_transition_is_limit_not_done() {
    let initial = eval(
        Vec::new(),
        ProofExpr::Unit,
        empty_state(),
        begin_konts(511, ProofExpr::Unit),
    );
    let at_limit = run_f(1023, initial.clone());
    assert!(matches!(at_limit, ProofRunResult::Limit(_)));
    assert_outcome_shape(&at_limit, 1023, &initial);
    assert!(matches!(
        at_limit.record().current(),
        Some(ProofConfig::Done { kont, .. }) if kont.is_empty()
    ));

    let done = run_f(1024, initial.clone());
    assert!(matches!(done, ProofRunResult::Done(_)));
    assert_outcome_shape(&done, 1024, &initial);
    assert_eq!(done.record().count(), 1023);
    assert_eq!(oracle_run_f(1024, initial), done);
}

#[test]
fn exact_1024_transitions_limit_without_post_exhaustion_terminal_check() {
    let initial = done(
        Vec::new(),
        ProofValue::Unit,
        empty_state(),
        begin_konts(512, ProofExpr::Unit),
    );
    let at_limit = run_f(1024, initial.clone());
    assert!(matches!(at_limit, ProofRunResult::Limit(_)));
    assert_outcome_shape(&at_limit, 1024, &initial);
    assert!(matches!(
        at_limit.record().current(),
        Some(ProofConfig::Done { kont, .. }) if kont.is_empty()
    ));
    let done = run_f(1025, initial.clone());
    assert!(matches!(done, ProofRunResult::Done(_)));
    assert_outcome_shape(&done, 1025, &initial);
    assert_eq!(done.record().count(), 1024);
    assert_eq!(oracle_run_f(1025, initial.clone()), done);
    assert_eq!(run(initial), Err(ProofStepError::StepLimit));
}

#[test]
fn stuck_on_last_permitted_iteration_is_stuck_not_limit() {
    let initial = done(
        Vec::new(),
        ProofValue::Unit,
        empty_state(),
        begin_konts(512, ProofExpr::Delete(0)),
    );
    let at_limit = run_f(1023, initial.clone());
    assert!(matches!(at_limit, ProofRunResult::Limit(_)));
    assert_outcome_shape(&at_limit, 1023, &initial);

    let stuck = run_f(1024, initial.clone());
    assert!(matches!(stuck, ProofRunResult::Stuck(_)));
    assert_outcome_shape(&stuck, 1024, &initial);
    assert_eq!(stuck.record().count(), 1023);
    assert_eq!(stuck.record().steps, at_limit.record().steps);
    assert_eq!(stuck.record().step_events, at_limit.record().step_events);
    assert_eq!(oracle_run_f(1024, initial), stuck);
}

#[test]
fn recorder_serde_round_trip_preserves_records_and_rejects_unknown_fields() {
    let record = unit_record();
    let json = serde_json::to_string(&record).expect("record must serialize");
    assert_eq!(
        serde_json::from_str::<ProofRunRecord>(&json).unwrap(),
        record
    );

    let result = ProofRunResult::Done(record.clone());
    let result_json = serde_json::to_string(&result).expect("result must serialize");
    assert_eq!(
        serde_json::from_str::<ProofRunResult>(&result_json).unwrap(),
        result
    );

    let unknown_record = r#"{"steps":[],"step_events":[],"extra":1}"#;
    assert!(serde_json::from_str::<ProofRunRecord>(unknown_record).is_err());
    let unknown_result = r#"{"Done":{"steps":[],"step_events":[],"extra":1}}"#;
    assert!(serde_json::from_str::<ProofRunResult>(unknown_result).is_err());
}

#[test]
fn malformed_records_are_not_well_formed() {
    let empty = ProofRunRecord {
        steps: Vec::new(),
        step_events: Vec::new(),
    };
    assert!(!empty.is_well_formed());
    assert_eq!(empty.initial(), None);
    assert_eq!(empty.current(), None);

    let missing_step = ProofRunRecord {
        steps: vec![unit_initial()],
        step_events: vec![Vec::new()],
    };
    assert!(!missing_step.is_well_formed());

    let missing_event_group = ProofRunRecord {
        steps: vec![unit_initial(), unit_final()],
        step_events: Vec::new(),
    };
    assert!(!missing_event_group.is_well_formed());
}

#[test]
fn result_accessors_expose_status_and_flattened_events() {
    let done = ProofRunResult::Done(unit_record());
    assert!(done.is_done());
    assert!(!done.is_stuck());
    assert!(!done.is_limit());
    assert!(done.events().is_empty());

    let stuck = ProofRunResult::Stuck(unit_record());
    assert!(stuck.is_stuck());
    assert!(!stuck.is_done());
    assert!(!stuck.is_limit());

    let limit = ProofRunResult::Limit(unit_record());
    assert!(limit.is_limit());
    assert!(!limit.is_done());
    assert!(!limit.is_stuck());
}

#[test]
fn fueled_differential_matrix_matches_independent_oracle() {
    let let_drop = eval(
        Vec::new(),
        ProofExpr::Let {
            ty: tipo_core::proof_core::ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Unit),
        },
        empty_state(),
        Vec::new(),
    );
    let prefixed_stuck = eval(
        Vec::new(),
        ProofExpr::Let {
            ty: tipo_core::proof_core::ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Var(1)),
        },
        empty_state(),
        Vec::new(),
    );
    let fixtures = vec![
        unit_initial(),
        unit_final(),
        eval(Vec::new(), ProofExpr::NewHandle, empty_state(), Vec::new()),
        eval(Vec::new(), ProofExpr::Var(3), empty_state(), Vec::new()),
        let_drop,
        prefixed_stuck,
    ];
    for config in fixtures {
        for fuel in 0..=8 {
            assert_eq!(
                run_f(fuel, config.clone()),
                oracle_run_f(fuel, config.clone()),
                "config={config:?}, fuel={fuel}"
            );
        }
    }
}

#[test]
fn legacy_run_keeps_exact_success_and_error_mapping() {
    assert_eq!(PROOF_CORE_RUN_FUEL, 1024);
    let success = run(unit_initial()).expect("unit must succeed");
    assert_eq!(success.steps, unit_record().steps);
    assert_eq!(success.step_events, unit_record().step_events);
    assert!(success.events.is_empty());

    let immediate = eval(Vec::new(), ProofExpr::Var(3), empty_state(), Vec::new());
    assert_eq!(run(immediate), Err(ProofStepError::UnboundVariable(3)));
}
