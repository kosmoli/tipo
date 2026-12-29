use tipo_core::{
    check_certificate, check_module, check_resolved, digest_to_hex, forge_certificate,
    generate_certificate, parse_contract, parse_module, parse_program, resolve,
    specification_digest, verify_erasure, CertificateError, Contract, Env, Forgery,
    ProofObligation,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn typed_function(source: &str) -> tipo_core::TypedExpr {
    let module = parse_module(source).unwrap();
    let typed = check_module(&module).unwrap();
    typed.declarations[0].value.clone()
}

fn contract() -> Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

fn other_contract() -> Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) #f))").unwrap()
}

#[test]
fn valid_certificate_is_accepted() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = generate_certificate(&typed, &env, &contract);
    let report = check_certificate(&typed, &env, &contract, &cert).unwrap();
    assert_eq!(report.cleanup_count, 1);
    assert_eq!(report.trace_events, 2);
    assert!(report.specification_satisfied);
    assert!(cert.obligations.contains(&ProofObligation::LoweringCovered));
    assert!(cert.obligations.contains(&ProofObligation::Satisfies));
}

#[test]
fn omitted_drop_certificate_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = forge_certificate(&typed, &env, &contract, Forgery::OmitDrop);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::OwnershipIrDigestMismatch)
    ));
}

#[test]
fn tampered_lowering_certificate_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = forge_certificate(&typed, &env, &contract, Forgery::TamperLowering);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::OwnershipIrDigestMismatch)
    ));
}

#[test]
fn forged_coverage_digest_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = forge_certificate(&typed, &env, &contract, Forgery::ForgedCoverageDigest);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::CoverageDigestMismatch)
    ));
}

#[test]
fn wrong_environment_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = forge_certificate(&typed, &env, &contract, Forgery::WrongEnv);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::EnvironmentMismatch)
    ));
}

#[test]
fn missing_obligation_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = forge_certificate(&typed, &env, &contract, Forgery::MissingObligation);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::ObligationsMismatch)
    ));
}

#[test]
fn missing_satisfies_obligation_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let mut cert = generate_certificate(&typed, &env, &contract);
    cert.obligations
        .retain(|obligation| *obligation != ProofObligation::Satisfies);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::ObligationsMismatch)
    ));
}

#[test]
fn wrong_specification_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = generate_certificate(&typed, &env, &contract);
    assert!(matches!(
        check_certificate(&typed, &env, &other_contract(), &cert),
        Err(CertificateError::SpecificationMismatch)
    ));
}

#[test]
fn wrong_specification_name_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let mut cert = generate_certificate(&typed, &env, &contract);
    cert.specification_name = "other".into();
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::SpecificationNameMismatch)
    ));
}

#[test]
fn false_ensure_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract =
        parse_contract("(contract false-ensure (require #t) (ensure (result) #f))").unwrap();
    let cert = generate_certificate(&typed, &env, &contract);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::Contract(_))
    ));
}

#[test]
fn unsupported_version_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let mut cert = generate_certificate(&typed, &env, &contract);
    cert.version += 1;
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::VersionMismatch)
    ));
}

#[test]
fn typed_ir_digest_mismatch_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let mut cert = generate_certificate(&typed, &env, &contract);
    cert.typed_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::TypedIrDigestMismatch)
    ));
}

#[test]
fn invalid_execution_certificate_is_rejected() {
    let typed = tipo_core::TypedExpr {
        kind: tipo_core::TypedExprKind::NewHandle,
        ty: tipo_core::Type::Unit,
        ownership: tipo_core::Ownership::Owned,
        span: tipo_syntax::Span { start: 0, end: 1 },
    };
    let env = Env::fixture();
    let contract = contract();
    let cert = generate_certificate(&typed, &env, &contract);
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::Execution(_))
    ));
}

#[test]
fn certificate_json_round_trip_preserves_verification() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let cert = generate_certificate(&typed, &env, &contract);
    let json = serde_json::to_string(&cert).unwrap();
    let decoded: tipo_core::Certificate = serde_json::from_str(&json).unwrap();
    assert_eq!(cert, decoded);
    assert!(check_certificate(&typed, &env, &contract, &decoded).is_ok());
    assert_eq!(
        digest_to_hex(decoded.specification_digest),
        digest_to_hex(specification_digest(&contract))
    );
}

#[test]
fn quantified_contract_certificate_and_erasure_round_trip() {
    let function = typed_function("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)");
    let contract = parse_contract(
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();
    let env = Env::fixture();
    let certificate = generate_certificate(&function, &env, &contract);
    let report = check_certificate(&function, &env, &contract, &certificate).unwrap();
    assert!(report.specification_bound);
    assert!(report.specification_satisfied);
    let erasure = verify_erasure(&function, &env, &contract, &certificate).unwrap();
    assert!(erasure.trace_equal);
    assert!(erasure.result_equal);
    assert!(erasure.terminal_state_equal);
    assert!(erasure.semantic_safety.all());
}
