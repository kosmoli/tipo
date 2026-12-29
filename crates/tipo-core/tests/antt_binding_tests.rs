use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::atomic::{AtomicU64, Ordering};

use tipo_core::{
    check_certificate, check_certificate_with_antt, check_program_correct_with_antt,
    check_resolved, generate_certificate, generate_certificate_with_antt, parse_contract,
    parse_program, resolve, verify_erasure, verify_erasure_with_antt, AnttConfig, CertificateError,
    Env,
};

const VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";
const PROOF: &str = "data Toy : Type 0 where\n  toy : Toy\n";
const THEOREM: &str = "toy";

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn contract() -> tipo_core::Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

fn fake_checker(theorem_type: &str) -> AnttConfig {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tipo-binding-test-{}-{counter}",
        std::process::id()
    ));
    fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    fs::write(
        &binary,
        format!(
            r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "{VERSION}"
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "{theorem_type}"
  exit 0
fi
exit 1
"#
        ),
    )
    .unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
    AnttConfig::new(binary)
}

#[test]
fn bound_certificate_verifies() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    assert!(cert.antt_binding.is_some());
    let report =
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM)
            .unwrap();
    assert!(report.specification_satisfied);
    let correct =
        check_program_correct_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM)
            .unwrap();
    assert!(correct.antt_binding_verified);
}

#[test]
fn missing_binding_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert = generate_certificate(&typed, &env, &contract);
    assert!(matches!(
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM),
        Err(CertificateError::AnttBindingMissing)
    ));
}

#[test]
fn tampered_binding_digest_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let mut cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    cert.antt_binding.as_mut().unwrap().typed_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM),
        Err(CertificateError::AnttBindingMismatch(_))
    ));
}

#[test]
fn tampered_binding_effect_digest_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let mut cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    cert.antt_binding.as_mut().unwrap().effect_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM),
        Err(CertificateError::AnttBindingMismatch(_))
    ));
}

#[test]
fn tampered_receipt_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let mut cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    cert.antt_binding.as_mut().unwrap().receipt.admitted = 99;
    assert!(matches!(
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM),
        Err(CertificateError::Antt(_))
    ));
}

#[test]
fn wrong_proof_source_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    assert!(matches!(
        check_certificate_with_antt(
            &typed,
            &env,
            &contract,
            &cert,
            &config,
            "data Other : Type 0 where\n  other : Other\n",
            THEOREM,
        ),
        Err(CertificateError::Antt(_))
    ));
}

#[test]
fn wrong_theorem_fragment_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("Nat → Nat");
    assert!(matches!(
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM),
        Err(CertificateError::AnttBindingMismatch(_))
    ));
}

#[test]
fn bound_certificate_with_wrong_fragment_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let mut cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    cert.antt_binding.as_mut().unwrap().theorem_fragment = "Other".into();
    assert!(matches!(
        check_certificate_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM),
        Err(CertificateError::AnttBindingMismatch(_))
    ));
}

#[test]
fn bound_certificate_requires_facade() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &cert),
        Err(CertificateError::AnttBindingRequiresFacade)
    ));
    assert!(matches!(
        verify_erasure(&typed, &env, &contract, &cert),
        Err(CertificateError::AnttBindingRequiresFacade)
    ));
}

#[test]
fn bound_erasure_verifies() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    let report =
        verify_erasure_with_antt(&typed, &env, &contract, &cert, &config, PROOF, THEOREM).unwrap();
    assert!(report.semantic_safety.all());
}

#[test]
fn bound_certificate_json_round_trip_preserves_verification() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker("SemanticSafety");
    let cert =
        generate_certificate_with_antt(&typed, &env, &contract, &config, PROOF, THEOREM).unwrap();
    let json = serde_json::to_string(&cert).unwrap();
    let decoded: tipo_core::Certificate = serde_json::from_str(&json).unwrap();
    assert_eq!(cert, decoded);
    assert!(check_certificate_with_antt(
        &typed, &env, &contract, &decoded, &config, PROOF, THEOREM,
    )
    .is_ok());
}
