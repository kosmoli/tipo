use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tipo_core::{
    check_borrow_correspondence_source, check_certificate_with_correspondence, check_resolved,
    emit_borrow_correspondence_proof, encode_borrow_correspondence,
    generate_certificate_with_correspondence, parse_contract, parse_program, resolve,
    verify_erasure_with_correspondence, AnttConfig, Env, BORROW_CORRESPONDENCE_THEOREM,
};

const VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";
const THEOREM: &str = BORROW_CORRESPONDENCE_THEOREM;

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
        "tipo-borrow-correspondence-test-{}-{counter}",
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
  echo "Lib.antt: 4 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedBorrowSemanticSafety tipoProgramCommitment tipoBorrowTrace tipoBorrowFinal"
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
fn encodes_simple_borrow_trace() {
    let manifest = encode_borrow_correspondence(
        &typed("(let ((h (new-handle))) (with-borrow h b (read b)))"),
        &contract(),
    )
    .unwrap();
    assert_eq!(
        manifest.trace,
        "cons (resource-event (ev-allocate zero)) (cons (borrow-start zero zero) (cons (borrow-read zero zero) (cons (borrow-end zero zero) (cons (resource-event (ev-drop zero)) nil))))"
    );
    assert_eq!(
        manifest.final_state,
        "record bInitial { nextId = (suc zero); nextLoan = (suc zero); allocated = cons zero nil; deleted = cons zero nil; active = nil; seen = cons (mk-loan zero zero) nil }"
    );
    assert!(manifest.proof.contains("bts-start"));
    assert!(manifest.proof.contains("bts-read"));
    assert!(manifest.proof.contains("bts-end"));
    assert!(manifest.proof.contains("bts-drop"));
}

#[test]
fn encodes_nested_borrows_and_inner_delete() {
    let nested = encode_borrow_correspondence(
        &typed("(let ((h (new-handle))) (with-borrow h b1 (with-borrow h b2 (read b2))))"),
        &contract(),
    )
    .unwrap();
    assert!(nested.trace.contains("borrow-start zero zero"));
    assert!(nested.trace.contains("borrow-start zero (suc zero)"));
    assert!(nested.trace.contains("borrow-end zero (suc zero)"));
    assert!(nested.trace.contains("borrow-end zero zero"));
    assert!(nested.proof.contains("notMemLoanIdConsNe"));

    let inner = encode_borrow_correspondence(
        &typed("(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (delete x))))"),
        &contract(),
    )
    .unwrap();
    assert!(inner.trace.contains("borrow-start zero zero"));
    assert!(inner.trace.contains("ev-allocate (suc zero)"));
    assert!(inner.trace.contains("ev-delete (suc zero)"));
    assert!(inner.trace.contains("borrow-end zero zero"));
    assert!(inner.proof.contains("no-active-loan-cons"));
}

#[test]
fn emits_and_rechecks_canonical_borrow_proof() {
    let typed = typed("(let ((h (new-handle))) (with-borrow h b (read b)))");
    let contract = contract();
    let base = base_proof();
    let manifest = encode_borrow_correspondence(&typed, &contract).unwrap();
    let proof = emit_borrow_correspondence_proof(&base, &manifest);
    assert!(proof.contains("tipoBorrowSemanticSafety"));
    assert!(proof.contains("CommittedBorrowSemanticSafety"));
    assert_eq!(
        check_borrow_correspondence_source(&typed, &contract, &base, THEOREM, &proof).unwrap(),
        manifest
    );
}

#[test]
fn borrow_certificate_verifies_and_erases() {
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
