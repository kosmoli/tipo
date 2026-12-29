use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tipo_core::{
    check_borrow_lowering_source, check_certificate_with_correspondence, check_resolved,
    emit_borrow_lowering_proof, encode_borrow_lowering, generate_certificate_with_correspondence,
    parse_contract, parse_program, resolve, verify_erasure_with_correspondence, AnttConfig, Env,
    BORROW_LOWERING_THEOREM,
};

const VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";
const THEOREM: &str = BORROW_LOWERING_THEOREM;

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn contract() -> tipo_core::Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

fn base_proof() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    fs::read_to_string(path).unwrap()
}

fn fake_checker() -> AnttConfig {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let counter = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!(
        "tipo-borrow-lowering-test-{}-{counter}",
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
  echo "Lib.antt: 5 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedBorrowLowerSemanticSafety tipoProgramCommitment tipoBorrowExpr tipoBorrowTrace tipoBorrowResult tipoBorrowFinal"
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
fn encodes_structural_borrow_lowering() {
    let manifest = encode_borrow_lowering(
        &typed("(let ((h (new-handle))) (with-borrow h b (read b)))"),
        &contract(),
    )
    .unwrap();
    assert_eq!(
        manifest.expression,
        "b-let b-new (b-with-borrow zero zero (b-read zero))"
    );
    assert!(manifest.lowering.contains("bl-with-borrow"));
    assert!(manifest.lowering.contains("b-let-handle"));
    assert!(manifest.lowering.contains("bl-read"));
    assert!(manifest.lowering.contains("b-clean-drop"));
    assert!(manifest.lowering.contains("b-no-borrow-unit"));
    assert!(manifest.accounting.contains("b-accounted-deleted"));
    assert_eq!(manifest.theorem_name, THEOREM);
}

#[test]
fn encodes_nested_borrow_lowering() {
    let nested = encode_borrow_lowering(
        &typed("(let ((h (new-handle))) (with-borrow h b1 (with-borrow h b2 (read b2))))"),
        &contract(),
    )
    .unwrap();
    assert_eq!(nested.lowering.matches("bl-with-borrow").count(), 2);
    assert!(nested.lowering.contains("bl-with-borrow"));

    let inner = encode_borrow_lowering(
        &typed("(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (delete x))))"),
        &contract(),
    )
    .unwrap();
    assert!(inner.lowering.contains("bl-delete"));
    assert!(inner.lowering.contains("bl-with-borrow"));
}

#[test]
fn encodes_handle_result_liveness_and_accounting() {
    let handle =
        parse_contract("(contract handle-result (require #t) (ensure (result) (= result result)))")
            .unwrap();
    let manifest = encode_borrow_lowering(
        &typed("(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (move x))))"),
        &handle,
    )
    .unwrap();
    assert_eq!(manifest.result, "b-r-handle (suc zero)");
    assert!(manifest.accounting.contains("b-accounted-allowed"));
    assert!(manifest.accounting.contains("b-accounted-deleted"));
}

#[test]
fn encodes_shadowed_borrow_lowering() {
    let manifest = encode_borrow_lowering(
        &typed("(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (with-borrow h b2 (read b2)))))"),
        &contract(),
    )
    .unwrap();
    assert_eq!(manifest.lowering.matches("bl-with-borrow").count(), 2);
    assert!(manifest
        .expression
        .contains("b-with-borrow (suc (suc zero)) (suc zero)"));
    assert!(manifest.trace.contains("borrow-start zero (suc zero)"));
}

#[test]
fn emits_and_rechecks_borrow_lowering_proof() {
    let typed = typed("(let ((h (new-handle))) (with-borrow h b (read b)))");
    let contract = contract();
    let base = base_proof();
    let manifest = encode_borrow_lowering(&typed, &contract).unwrap();
    let proof = emit_borrow_lowering_proof(&base, &manifest);
    assert!(proof.contains("tipoBorrowLowerSemanticSafety"));
    assert!(proof.contains("CommittedBorrowLowerSemanticSafety"));
    assert!(proof.contains("BLiveRVal"));
    assert!(proof.contains("BAccounted"));
    assert!(proof.contains("borrowLowerResultLive"));
    assert!(proof.contains("BRawRuns"));
    assert!(proof.contains("(borrowLowerExecutes tipoBorrowLower)"));
    assert!(proof.contains("tipoBorrowAccountedEvidence =\n  b-accounted-deleted"));
    assert!(proof
        .contains("tipoBorrowAccounted =\n  borrowLowerAccounted b-accounted-nil tipoBorrowLower"));
    assert!(proof.contains("tipoBorrowResultLive =\n  borrowLowerResultLive"));
    assert_eq!(
        check_borrow_lowering_source(&typed, &contract, &base, THEOREM, &proof).unwrap(),
        manifest
    );
}

#[test]
fn borrow_lowering_certificate_verifies_and_erases() {
    let typed = typed("(let ((h (new-handle))) (with-borrow h b (read b)))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker();
    let base = base_proof();
    let cert =
        generate_certificate_with_correspondence(&typed, &env, &contract, &config, &base, THEOREM)
            .unwrap();
    let report = check_certificate_with_correspondence(
        &typed, &env, &contract, &cert, &config, &base, THEOREM,
    )
    .unwrap();
    assert!(report.specification_satisfied);
    let erased =
        verify_erasure_with_correspondence(&typed, &env, &contract, &cert, &config, &base, THEOREM)
            .unwrap();
    assert!(erased.semantic_safety.all());
}
