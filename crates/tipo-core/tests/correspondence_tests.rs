use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use tipo_core::{
    check_certificate_with_correspondence, check_correspondence_source, check_resolved,
    emit_correspondence_proof, encode_correspondence, generate_certificate_with_correspondence,
    parse_contract, parse_program, resolve, verify_erasure_with_correspondence, AnttConfig,
    CertificateError, CorrespondenceError, Env,
};

const VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";
const THEOREM: &str = "tipoSemanticSafety";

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
        "tipo-correspondence-test-{}-{counter}",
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
  echo "Lib.antt: 3 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedSemanticSafety tipoProgramCommitment tipoExpr tipoOps tipoResult tipoFinal"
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
fn encodes_let_drop_manifest() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let manifest = encode_correspondence(&typed, &contract()).unwrap();
    assert_eq!(manifest.expression, "e-let e-new e-unit");
    assert_eq!(
        manifest.ops,
        "cons alloc (cons (free implicit-drop zero) nil)"
    );
    assert_eq!(manifest.result, "r-unit");
    assert_eq!(manifest.final_state, "state2");
    assert_eq!(manifest.theorem_name, THEOREM);
    assert!(manifest.lowering.contains("clean-drop"));
    assert!(manifest.accounting.contains("accounted-deleted"));
}

#[test]
fn encodes_move_and_begin_shapes() {
    let handle =
        parse_contract("(contract handle-result (require #t) (ensure (result) (= result result)))")
            .unwrap();
    let moved =
        encode_correspondence(&typed("(let ((h (new-handle))) (move h))"), &handle).unwrap();
    assert_eq!(moved.expression, "e-let e-new (e-move zero)");
    assert_eq!(moved.result, "r-handle zero");
    assert!(moved.accounting.contains("accounted-allowed"));

    let unit =
        parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
            .unwrap();
    let begun = encode_correspondence(&typed("(begin (new-handle) (unit))"), &unit).unwrap();
    assert_eq!(begun.expression, "e-begin e-new e-unit");
    assert!(begun.lowering.contains("discard-handle"));
    assert!(begun.accounting.contains("accounted-deleted"));
}

#[test]
fn encodes_supported_resource_shapes() {
    let unit =
        parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
            .unwrap();
    let handle =
        parse_contract("(contract handle-result (require #t) (ensure (result) (= result result)))")
            .unwrap();
    for (source, contract) in [
        ("(unit)", &unit),
        ("(new-handle)", &handle),
        ("(let ((h (new-handle))) (move h))", &handle),
        ("(let ((h (new-handle))) (delete h))", &unit),
        ("(begin (new-handle) (unit))", &unit),
    ] {
        assert!(
            encode_correspondence(&typed(source), contract).is_ok(),
            "{source}"
        );
    }
}

#[test]
fn encodes_nested_let_cleanup() {
    let contract =
        parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
            .unwrap();
    let manifest = encode_correspondence(
        &typed("(let ((h1 (new-handle))) (let ((h2 (new-handle))) (unit)))"),
        &contract,
    )
    .unwrap();
    assert_eq!(manifest.expression, "e-let e-new (e-let e-new e-unit)");
    assert_eq!(manifest.final_state, "record initial { nextId = 2; allocated = cons 1 (cons 0 nil); deleted = cons 0 (cons 1 nil) }");
    assert!(manifest.accounting.contains("accounted-deleted"));
}

#[test]
fn encodes_nested_let_return_and_shadowing() {
    let handle =
        parse_contract("(contract handle-result (require #t) (ensure (result) (= result result)))")
            .unwrap();
    let outer = encode_correspondence(
        &typed("(let ((h1 (new-handle))) (let ((h2 (new-handle))) (move h1)))"),
        &handle,
    )
    .unwrap();
    assert_eq!(
        outer.expression,
        "e-let e-new (e-let e-new (e-move (suc zero)))"
    );
    assert_eq!(outer.result, "r-handle zero");
    assert_eq!(
        outer.final_state,
        "record initial { nextId = 2; allocated = cons 1 (cons 0 nil); deleted = cons 1 nil }"
    );

    let shadowed = encode_correspondence(
        &typed("(let ((h (new-handle))) (let ((h (new-handle))) (move h)))"),
        &handle,
    )
    .unwrap();
    assert_eq!(
        shadowed.expression,
        "e-let e-new (e-let e-new (e-move zero))"
    );
    assert_eq!(shadowed.result, "r-handle (suc zero)");
    assert_eq!(
        shadowed.final_state,
        "record initial { nextId = 2; allocated = cons 1 (cons 0 nil); deleted = cons 0 nil }"
    );
}

#[test]
fn encodes_nested_begin_discard_and_delete() {
    let unit =
        parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
            .unwrap();
    let handle =
        parse_contract("(contract handle-result (require #t) (ensure (result) (= result result)))")
            .unwrap();
    let begun = encode_correspondence(
        &typed("(begin (new-handle) (let ((h (new-handle))) (move h)) (unit))"),
        &unit,
    )
    .unwrap();
    assert_eq!(begun.final_state, "record initial { nextId = 2; allocated = cons 1 (cons 0 nil); deleted = cons 1 (cons 0 nil) }");

    let nested = encode_correspondence(
        &typed("(let ((h (new-handle))) (begin (let ((x (new-handle))) (delete x)) (move h)))"),
        &handle,
    )
    .unwrap();
    assert_eq!(nested.result, "r-handle zero");
    assert_eq!(
        nested.final_state,
        "record initial { nextId = 2; allocated = cons 1 (cons 0 nil); deleted = cons 1 nil }"
    );
}

#[test]
fn emits_canonical_proof() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let manifest = encode_correspondence(&typed, &contract()).unwrap();
    let proof = emit_correspondence_proof(&base_proof(), &manifest);
    assert!(proof.contains("tipoSemanticSafety"));
    assert!(proof.contains("mk-program-commitment"));
    assert!(proof.contains("covered-lower"));
    assert!(proof.contains("programCorrectSemanticSafety"));
}

#[test]
fn rejects_unsupported_expression() {
    let typed = typed("42");
    assert!(matches!(
        encode_correspondence(&typed, &contract()),
        Err(CorrespondenceError::UnsupportedExpression(_))
    ));
}

#[test]
fn canonical_source_verifies() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let base = base_proof();
    let manifest = encode_correspondence(&typed, &contract).unwrap();
    let proof = emit_correspondence_proof(&base, &manifest);
    let checked = check_correspondence_source(&typed, &contract, &base, THEOREM, &proof).unwrap();
    assert_eq!(checked, manifest);
}

#[test]
fn tampered_source_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let base = base_proof();
    let manifest = encode_correspondence(&typed, &contract).unwrap();
    let mut proof = emit_correspondence_proof(&base, &manifest);
    proof.push_str("\n-- tampered\n");
    assert!(matches!(
        check_correspondence_source(&typed, &contract, &base, THEOREM, &proof),
        Err(CorrespondenceError::ProofSourceMismatch)
    ));
}

#[test]
fn wrong_theorem_is_rejected() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let base = base_proof();
    let manifest = encode_correspondence(&typed, &contract).unwrap();
    let proof = emit_correspondence_proof(&base, &manifest);
    assert!(matches!(
        check_correspondence_source(&typed, &contract, &base, "otherTheorem", &proof),
        Err(CorrespondenceError::TheoremMismatch)
    ));
}

#[test]
fn correspondence_certificate_verifies() {
    let typed = typed("(let ((h (new-handle))) (unit))");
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
    let manifest = encode_correspondence(&typed, &contract).unwrap();
    let proof = emit_correspondence_proof(&base, &manifest);
    assert_eq!(
        cert.antt_binding.as_ref().unwrap().receipt.source_digest,
        tipo_core::correspondence_source_digest(&proof)
    );
}

#[test]
fn correspondence_erasure_verifies() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker();
    let base = base_proof();
    let cert =
        generate_certificate_with_correspondence(&typed, &env, &contract, &config, &base, THEOREM)
            .unwrap();
    let report =
        verify_erasure_with_correspondence(&typed, &env, &contract, &cert, &config, &base, THEOREM)
            .unwrap();
    assert!(report.semantic_safety.all());
}

#[test]
fn correspondence_rejects_wrong_program() {
    let program = typed("(let ((h (new-handle))) (unit))");
    let other = typed("(let ((h (new-handle))) (move h))");
    let contract = contract();
    let env = Env::fixture();
    let config = fake_checker();
    let base = base_proof();
    let cert = generate_certificate_with_correspondence(
        &program, &env, &contract, &config, &base, THEOREM,
    )
    .unwrap();
    assert!(matches!(
        check_certificate_with_correspondence(
            &other, &env, &contract, &cert, &config, &base, THEOREM,
        ),
        Err(CertificateError::TypedIrDigestMismatch)
    ));
}
