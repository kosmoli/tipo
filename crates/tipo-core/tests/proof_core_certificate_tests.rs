use tipo_core::proof_core::{run, ProofConfig, ProofExpr, ProofState, ProofType, ProofValue};
use tipo_core::proof_core_certificate::{
    check_proof_core_certificate, check_proof_core_certificate_source,
    emit_proof_core_certificate_source, proof_core_certificate_from_run, ProofCoreCertificate,
    ProofCoreCertificateError, PROOF_CORE_CERTIFICATE_THEOREM, PROOF_CORE_CERTIFICATE_VERSION,
};
use tipo_core::{ResourceId, TraceEvent};

fn initial_config(expr: ProofExpr) -> ProofConfig {
    ProofConfig::Eval {
        ctx: Vec::new(),
        expr,
        state: ProofState::initial(),
        kont: Vec::new(),
    }
}

fn certificate(expr: ProofExpr, result: ProofType) -> ProofCoreCertificate {
    let initial = initial_config(expr);
    let executed = run(initial.clone()).unwrap();
    proof_core_certificate_from_run(&initial, result, &executed).unwrap()
}

fn unit_certificate() -> ProofCoreCertificate {
    certificate(ProofExpr::Unit, ProofType::Unit)
}

fn delete_certificate() -> ProofCoreCertificate {
    certificate(
        ProofExpr::Let {
            ty: ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::Delete(0)),
        },
        ProofType::Unit,
    )
}

fn borrow_certificate() -> ProofCoreCertificate {
    certificate(
        ProofExpr::Let {
            ty: ProofType::Handle,
            value: Box::new(ProofExpr::NewHandle),
            body: Box::new(ProofExpr::WithBorrow {
                owner: 0,
                body: Box::new(ProofExpr::Read(0)),
            }),
        },
        ProofType::Unit,
    )
}

#[test]
fn unit_delete_and_borrow_certificates_are_accepted() {
    for certificate in [
        unit_certificate(),
        delete_certificate(),
        borrow_certificate(),
    ] {
        assert_eq!(certificate.version, PROOF_CORE_CERTIFICATE_VERSION);
        let report = check_proof_core_certificate(&certificate).unwrap();
        assert_eq!(report.step_count, certificate.run.step_events.len());
        assert_eq!(report.event_count, certificate.commitment.events.len());
    }
}

#[test]
fn certificate_json_round_trip_preserves_checking() {
    let certificate = delete_certificate();
    let json = serde_json::to_string(&certificate).unwrap();
    let decoded: ProofCoreCertificate = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, certificate);
    check_proof_core_certificate(&decoded).unwrap();
}

#[test]
fn certificate_rejects_wrong_version_and_malformed_record_shapes() {
    let mut certificate = unit_certificate();
    certificate.version = 2;
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::VersionMismatch {
            expected: 1,
            found: 2
        })
    ));

    let mut certificate = unit_certificate();
    certificate.run.steps.clear();
    certificate.run.step_events.clear();
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::EmptyRun)
    ));

    let mut certificate = unit_certificate();
    certificate.run.step_events.clear();
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::ShapeMismatch {
            steps: 2,
            step_events: 0
        })
    ));
}

#[test]
fn certificate_rejects_wrong_endpoints_and_flattened_events() {
    let mut certificate = unit_certificate();
    certificate.run.steps[0] = ProofConfig::Done {
        ctx: Vec::new(),
        value: ProofValue::Unit,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::InitialConfiguration)
    ));

    let mut certificate = unit_certificate();
    let last = certificate.run.steps.len() - 1;
    certificate.run.steps[last] = initial_config(ProofExpr::Unit);
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::TerminalConfiguration)
    ));

    let mut certificate = unit_certificate();
    certificate
        .commitment
        .events
        .push(TraceEvent::Allocate(ResourceId(0)));
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::FlattenedEventsMismatch)
    ));
}

#[test]
fn certificate_rejects_forged_steps_and_extra_terminal_steps() {
    let mut certificate = unit_certificate();
    certificate.run.step_events[0].push(TraceEvent::Allocate(ResourceId(0)));
    certificate
        .commitment
        .events
        .push(TraceEvent::Allocate(ResourceId(0)));
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::StepMismatch { index: 0, .. })
    ));

    let mut certificate = unit_certificate();
    let final_config = certificate.run.steps.last().unwrap().clone();
    certificate.run.steps.push(final_config);
    certificate.run.step_events.push(Vec::new());
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::StepMismatch { index: 1, .. })
    ));
}

#[test]
fn certificate_rejects_ill_typed_input_and_unsupported_events() {
    let mut certificate = unit_certificate();
    certificate.commitment.expr = ProofExpr::Delete(0);
    certificate.run.steps[0] = initial_config(ProofExpr::Delete(0));
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::Typing(_))
    ));

    let mut certificate = unit_certificate();
    certificate
        .commitment
        .events
        .push(TraceEvent::Move(ResourceId(0)));
    certificate.run.step_events[0].push(TraceEvent::Move(ResourceId(0)));
    assert!(matches!(
        check_proof_core_certificate(&certificate),
        Err(ProofCoreCertificateError::UnsupportedEvent(_))
    ));
}

#[test]
fn canonical_certificate_source_regenerates_and_checks() {
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let certificate = delete_certificate();
    let source = emit_proof_core_certificate_source(&base, &certificate).unwrap();
    assert!(source.contains("mk-r-proof-core-certificate"));
    assert!(source.contains("rCheckCertificate"));
    assert!(source.contains(PROOF_CORE_CERTIFICATE_THEOREM));
    check_proof_core_certificate_source(
        &base,
        &certificate,
        PROOF_CORE_CERTIFICATE_THEOREM,
        &source,
    )
    .unwrap();
    assert!(check_proof_core_certificate_source(
        &base,
        &certificate,
        PROOF_CORE_CERTIFICATE_THEOREM,
        &format!("{source}\n-- tampered\n"),
    )
    .is_err());
}

#[test]
fn canonical_certificate_is_accepted_by_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let certificate = borrow_certificate();
    let source = emit_proof_core_certificate_source(&base, &certificate).unwrap();
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
    let receipt = check_antt_proof(&config, &source, PROOF_CORE_CERTIFICATE_THEOREM).unwrap();
    assert!(receipt.admitted > 1926);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}
