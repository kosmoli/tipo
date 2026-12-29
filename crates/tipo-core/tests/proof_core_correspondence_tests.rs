use tipo_core::proof_core::{
    run, ProofConfig, ProofExpr, ProofRun, ProofState, ProofType, ProofValue,
};
use tipo_core::proof_core_correspondence::{
    check_proof_core_source, emit_proof_core_proof, encode_proof_core_run, ProofCoreError,
    PROOF_CORE_THEOREM,
};
use tipo_core::TraceEvent;

fn initial_config(expr: ProofExpr) -> ProofConfig {
    ProofConfig::Eval {
        ctx: Vec::new(),
        expr,
        state: ProofState::initial(),
        kont: Vec::new(),
    }
}

fn assert_real_antt(initial: ProofConfig, result: ProofType) {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, result, &executed).unwrap();
    let proof = emit_proof_core_proof(&base, &manifest);
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
    let receipt = check_antt_proof(&config, &proof, PROOF_CORE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1338);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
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

fn nested_borrow_program() -> ProofExpr {
    ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::WithBorrow {
            owner: 0,
            body: Box::new(ProofExpr::WithBorrow {
                owner: 1,
                body: Box::new(ProofExpr::Read(0)),
            }),
        }),
    }
}

#[test]
fn encodes_delete_run_manifest() {
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();

    assert_eq!(manifest.expression, "t-let tt-handle t-new (t-delete zero)");
    assert_eq!(manifest.result, "tt-unit");
    assert_eq!(
        manifest.events,
        "(cons (resource-event (ev-allocate zero)) (cons (resource-event (ev-delete zero)) nil))"
    );
    assert_eq!(manifest.value, "tv-unit");
    assert!(manifest.final_state.contains("allocated = (cons zero nil)"));
    assert!(manifest.final_state.contains("deleted = (cons zero nil)"));
    assert!(manifest.typing.contains("th-let"));
    assert!(manifest.steps.contains("t-step-new"));
    assert!(manifest.steps.contains("t-step-delete"));
    assert!(manifest.steps.contains("t-let-clean-deleted"));
    assert_eq!(manifest.theorem_name, PROOF_CORE_THEOREM);
}

#[test]
fn emits_commitment_and_correctness_theorem() {
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof("-- base --\n", &manifest);

    assert!(proof.starts_with("-- base --\n"));
    assert!(proof.contains("mk-proof-core-commitment"));
    assert!(proof.contains("committed-proof-core-safe"));
    assert!(proof.contains("tipoProofRunCorrect"));
    assert!(proof.contains("tClosedRunSafe"));
    assert!(proof.contains("tClosedRunValueHasType"));
}

#[test]
fn rejects_open_initial_configuration() {
    let initial = ProofConfig::Done {
        ctx: Vec::new(),
        value: ProofValue::Unit,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    let executed = run(initial.clone()).unwrap();
    assert!(matches!(
        encode_proof_core_run(&initial, ProofType::Unit, &executed),
        Err(ProofCoreError::NotClosed)
    ));
}

#[test]
fn rejects_non_initial_state() {
    let mut state = ProofState::initial();
    state.next_id = 1;
    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: ProofExpr::Unit,
        state,
        kont: Vec::new(),
    };
    let executed = run(initial.clone()).unwrap();
    assert!(matches!(
        encode_proof_core_run(&initial, ProofType::Unit, &executed),
        Err(ProofCoreError::BadInitialState)
    ));
}

#[test]
fn rejects_ill_typed_initial_expression() {
    let initial = initial_config(ProofExpr::Delete(0));
    let done = ProofConfig::Done {
        ctx: Vec::new(),
        value: ProofValue::Unit,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    let executed = ProofRun {
        events: Vec::new(),
        step_events: vec![Vec::new()],
        steps: vec![initial.clone(), done.clone()],
        config: done,
    };
    assert!(matches!(
        encode_proof_core_run(&initial, ProofType::Unit, &executed),
        Err(ProofCoreError::Typing(_))
    ));
}

#[test]
fn rejects_incomplete_step_recording() {
    let initial = initial_config(delete_program());
    let mut executed = run(initial.clone()).unwrap();
    executed.steps.pop();
    assert!(matches!(
        encode_proof_core_run(&initial, ProofType::Unit, &executed),
        Err(ProofCoreError::InvalidRun(_))
    ));
}

#[test]
fn canonical_source_round_trip_and_tamper_rejection() {
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof("-- base --\n", &manifest);

    let checked = check_proof_core_source(
        &initial,
        ProofType::Unit,
        &executed,
        "-- base --\n",
        PROOF_CORE_THEOREM,
        &proof,
    )
    .unwrap();
    assert_eq!(checked, manifest);

    let tampered = proof.replace("t-step-delete", "t-step-unit");
    assert!(matches!(
        check_proof_core_source(
            &initial,
            ProofType::Unit,
            &executed,
            "-- base --\n",
            PROOF_CORE_THEOREM,
            &tampered,
        ),
        Err(ProofCoreError::ProofSourceMismatch)
    ));
}

#[test]
fn rejects_wrong_theorem_name() {
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof("-- base --\n", &manifest);
    assert!(matches!(
        check_proof_core_source(
            &initial,
            ProofType::Unit,
            &executed,
            "-- base --\n",
            "wrongTheorem",
            &proof,
        ),
        Err(ProofCoreError::TheoremMismatch)
    ));
}

#[test]
fn delete_proof_is_accepted_by_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let initial = initial_config(delete_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof(&base, &manifest);
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());

    let receipt = check_antt_proof(&config, &proof, PROOF_CORE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1338);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
    assert!(receipt.theorem_type.contains("TConfigHasType"));
    assert!(receipt.theorem_type.contains("BorrowTraceSafeFrom"));
}

#[test]
fn borrow_proof_is_accepted_by_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let initial = initial_config(borrow_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof(&base, &manifest);
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());

    let receipt = check_antt_proof(&config, &proof, PROOF_CORE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1338);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}

#[test]
fn nested_borrow_proof_is_accepted_by_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let initial = initial_config(nested_borrow_program());
    let executed = run(initial.clone()).unwrap();
    let manifest = encode_proof_core_run(&initial, ProofType::Unit, &executed).unwrap();
    let proof = emit_proof_core_proof(&base, &manifest);
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());

    let receipt = check_antt_proof(&config, &proof, PROOF_CORE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1338);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}

#[test]
fn control_flow_and_move_proof_is_accepted_by_real_antt() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Begin(
            Box::new(ProofExpr::If(
                Box::new(ProofExpr::Bool(true)),
                Box::new(ProofExpr::Unit),
                Box::new(ProofExpr::Unit),
            )),
            Box::new(ProofExpr::Move(0)),
        )),
    };
    assert_real_antt(initial_config(expr), ProofType::Handle);
}

#[test]
fn shadowed_let_proof_is_accepted_by_real_antt() {
    let expr = ProofExpr::Let {
        ty: ProofType::Handle,
        value: Box::new(ProofExpr::NewHandle),
        body: Box::new(ProofExpr::Let {
            ty: ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Move(0)),
        }),
    };
    assert_real_antt(initial_config(expr), ProofType::Handle);
}

#[test]
fn copy_variable_proof_is_accepted_by_real_antt() {
    let expr = ProofExpr::Let {
        ty: ProofType::Bool,
        value: Box::new(ProofExpr::Bool(true)),
        body: Box::new(ProofExpr::Begin(
            Box::new(ProofExpr::Var(0)),
            Box::new(ProofExpr::Unit),
        )),
    };
    assert_real_antt(initial_config(expr), ProofType::Unit);
}

#[test]
fn delete_run_has_no_move_events() {
    let initial = initial_config(delete_program());
    let executed = run(initial).unwrap();
    assert!(executed
        .events
        .iter()
        .all(|event| !matches!(event, TraceEvent::Move(_))));
    assert_eq!(executed.events.len(), 2);
}
