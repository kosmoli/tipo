use tipo_core::{
    check_certificate, check_resolved, digest_to_hex, forge_certificate, generate_certificate,
    parse_digest_hex, parse_program, resolve, CertificateError, Env, Forgery, ProofObligation,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn spec() -> [u8; 32] {
    parse_digest_hex(&"11".repeat(32)).unwrap()
}

#[test]
fn valid_certificate_is_accepted() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = generate_certificate(&typed, &env, spec());
    let report = check_certificate(&typed, &env, spec(), &cert).unwrap();
    assert_eq!(report.cleanup_count, 1);
    assert_eq!(report.trace_events, 2);
    assert!(cert.obligations.contains(&ProofObligation::LoweringCovered));
}

#[test]
fn omitted_drop_certificate_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = forge_certificate(&typed, &env, spec(), Forgery::OmitDrop);
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::OwnershipIrDigestMismatch)
    ));
}

#[test]
fn tampered_lowering_certificate_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = forge_certificate(&typed, &env, spec(), Forgery::TamperLowering);
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::OwnershipIrDigestMismatch)
    ));
}

#[test]
fn forged_coverage_digest_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = forge_certificate(&typed, &env, spec(), Forgery::ForgedCoverageDigest);
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::CoverageDigestMismatch)
    ));
}

#[test]
fn wrong_environment_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = forge_certificate(&typed, &env, spec(), Forgery::WrongEnv);
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::EnvironmentMismatch)
    ));
}

#[test]
fn missing_obligation_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = forge_certificate(&typed, &env, spec(), Forgery::MissingObligation);
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::ObligationsMismatch)
    ));
}

#[test]
fn wrong_specification_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = generate_certificate(&typed, &env, spec());
    let other_spec = parse_digest_hex(&"22".repeat(32)).unwrap();
    assert!(matches!(
        check_certificate(&typed, &env, other_spec, &cert),
        Err(CertificateError::SpecificationMismatch)
    ));
}

#[test]
fn unsupported_version_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let mut cert = generate_certificate(&typed, &env, spec());
    cert.version += 1;
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::VersionMismatch)
    ));
}

#[test]
fn typed_ir_digest_mismatch_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let mut cert = generate_certificate(&typed, &env, spec());
    cert.typed_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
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
    let env = Env::default();
    let cert = generate_certificate(&typed, &env, spec());
    assert!(matches!(
        check_certificate(&typed, &env, spec(), &cert),
        Err(CertificateError::Execution(_))
    ));
}

#[test]
fn certificate_json_round_trip_preserves_verification() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::default();
    let cert = generate_certificate(&typed, &env, spec());
    let json = serde_json::to_string(&cert).unwrap();
    let decoded: tipo_core::Certificate = serde_json::from_str(&json).unwrap();
    assert_eq!(cert, decoded);
    assert!(check_certificate(&typed, &env, spec(), &decoded).is_ok());
    assert_eq!(digest_to_hex(decoded.specification_digest), "11".repeat(32));
}
