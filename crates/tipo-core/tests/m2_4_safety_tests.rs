use tipo_core::{
    check_program_correct, check_resolved, derive_semantic_safety, erase_program_correct,
    parse_contract, parse_program, resolve, verify_erasure, CertificateError, Env,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn contract() -> tipo_core::Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

#[test]
fn program_correct_derives_semantic_safety() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let cert = tipo_core::generate_certificate(&typed, &Env::default(), &contract);
    let correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    let safety = derive_semantic_safety(&correct);
    assert!(safety.trace_safe);
    assert!(safety.runtime_type_safe);
    assert!(safety.terminal_resources_match);
    assert!(safety.specification_satisfied);
    assert!(safety.all());
}

#[test]
fn erasure_preserves_computational_evidence() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let cert = tipo_core::generate_certificate(&typed, &Env::default(), &contract);
    let correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    let erased = erase_program_correct(&correct);
    let report = verify_erasure(&typed, &contract, &cert).unwrap();
    assert_eq!(erased.typed_ir_digest, report.erased.typed_ir_digest);
    assert_eq!(
        erased.ownership_ir_digest,
        report.erased.ownership_ir_digest
    );
    assert_eq!(
        erased.specification_digest,
        report.erased.specification_digest
    );
    assert_eq!(
        erased.computational_digest,
        report.erased.computational_digest
    );
    assert!(report.trace_equal);
    assert!(report.result_equal);
    assert!(report.terminal_state_equal);
    assert!(report.semantic_safety.all());
}

#[test]
fn erased_program_contains_no_proof_obligations() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let cert = tipo_core::generate_certificate(&typed, &Env::default(), &contract);
    let correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    let erased = erase_program_correct(&correct);
    let json = serde_json::to_string(&erased).unwrap();
    assert!(!json.contains("obligations"));
    assert!(!json.contains("theorem"));
    assert!(!json.contains("certificate"));
}

#[test]
fn semantic_safety_projection_rejects_corrupted_evidence() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let cert = tipo_core::generate_certificate(&typed, &Env::default(), &contract);

    let mut correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    correct
        .outcome
        .trace
        .events
        .push(tipo_core::TraceEvent::Drop(tipo_core::ResourceId(999)));
    assert!(!derive_semantic_safety(&correct).trace_safe);

    let mut correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    correct.typed.ty = tipo_core::Type::Handle;
    assert!(!derive_semantic_safety(&correct).runtime_type_safe);

    let mut correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    correct
        .outcome
        .terminal_state
        .ownership
        .insert(tipo_core::ResourceId(0), tipo_core::ResourceState::Owned);
    assert!(!derive_semantic_safety(&correct).terminal_resources_match);

    let mut correct = check_program_correct(&typed, &Env::default(), &contract, &cert).unwrap();
    correct.contract_report.ensure_satisfied = false;
    assert!(!derive_semantic_safety(&correct).specification_satisfied);
    assert!(!derive_semantic_safety(&correct).all());
}

#[test]
fn erasure_rejects_forged_certificate() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let cert = tipo_core::forge_certificate(
        &typed,
        &Env::default(),
        &contract,
        tipo_core::Forgery::OmitDrop,
    );
    assert!(matches!(
        verify_erasure(&typed, &contract, &cert),
        Err(CertificateError::OwnershipIrDigestMismatch)
    ));
}

#[test]
fn erasure_rejects_false_contract() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract =
        parse_contract("(contract false-ensure (require #t) (ensure (result) #f))").unwrap();
    let cert = tipo_core::generate_certificate(&typed, &Env::default(), &contract);
    assert!(matches!(
        verify_erasure(&typed, &contract, &cert),
        Err(CertificateError::Contract(_))
    ));
}
