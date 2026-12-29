use std::path::PathBuf;

use tipo_core::proof_core::{run, ProofConfig, ProofExpr, ProofState, ProofType};
use tipo_core::proof_core_certificate::{
    check_proof_core_certificate, proof_core_certificate_from_run, ProofCoreCertificate,
};
use tipo_core::proof_core_receipt::{
    generate_proof_core_certificate_receipt, proof_core_receipt_theorem_type_matches,
    verify_proof_core_certificate_receipt, ProofCoreCertificateReceipt, ProofCoreReceiptError,
    PROOF_CORE_RECEIPT_THEOREM,
};
use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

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

fn base_source() -> String {
    std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap()
}

fn real_config() -> AnttConfig {
    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
    config
}

#[test]
fn unit_delete_and_borrow_receipts_generate_and_verify() {
    let base = base_source();
    let config = real_config();
    for certificate in [
        unit_certificate(),
        delete_certificate(),
        borrow_certificate(),
    ] {
        let binding =
            generate_proof_core_certificate_receipt(&base, &certificate, &config).unwrap();
        assert_eq!(binding.receipt.theorem_name, PROOF_CORE_RECEIPT_THEOREM);
        assert!(proof_core_receipt_theorem_type_matches(
            &certificate,
            &binding.receipt.theorem_type
        )
        .unwrap());
        verify_proof_core_certificate_receipt(&base, &binding, &config).unwrap();
    }
}

#[test]
fn receipt_json_round_trip_preserves_verification() {
    let base = base_source();
    let config = real_config();
    let binding =
        generate_proof_core_certificate_receipt(&base, &unit_certificate(), &config).unwrap();
    let json = serde_json::to_string(&binding).unwrap();
    let decoded: ProofCoreCertificateReceipt = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, binding);
    verify_proof_core_certificate_receipt(&base, &decoded, &config).unwrap();
}

#[test]
fn receipt_rejects_wrong_theorem_name_and_product_type() {
    let base = base_source();
    let config = real_config();
    let binding =
        generate_proof_core_certificate_receipt(&base, &unit_certificate(), &config).unwrap();

    let mut wrong_name = binding.clone();
    wrong_name.receipt.theorem_name = "programCorrectSemanticSafety".into();
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &wrong_name, &config),
        Err(ProofCoreReceiptError::TheoremNameMismatch)
    ));

    let mut product_type = binding.clone();
    product_type.receipt.theorem_type = "CommittedProofCoreSafety × ProofCoreCertificateOK".into();
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &product_type, &config),
        Err(ProofCoreReceiptError::TheoremTypeMismatch)
    ));
}

#[test]
fn receipt_rejects_swapped_certificate_and_tampered_digests() {
    let base = base_source();
    let config = real_config();
    let unit_binding =
        generate_proof_core_certificate_receipt(&base, &unit_certificate(), &config).unwrap();
    let delete_binding =
        generate_proof_core_certificate_receipt(&base, &delete_certificate(), &config).unwrap();

    let mut swapped = unit_binding.clone();
    swapped.certificate = delete_binding.certificate.clone();
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &swapped, &config),
        Err(ProofCoreReceiptError::SourceDigestMismatch)
    ));

    let mut source_digest = unit_binding.clone();
    source_digest.receipt.source_digest[0] ^= 0xff;
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &source_digest, &config),
        Err(ProofCoreReceiptError::SourceDigestMismatch)
    ));

    let mut type_digest = unit_binding;
    type_digest.receipt.theorem_type_digest[0] ^= 0xff;
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &type_digest, &config),
        Err(ProofCoreReceiptError::TheoremTypeDigestMismatch)
    ));
}

#[test]
fn receipt_rejects_tampered_counts_and_checker_identity() {
    let base = base_source();
    let config = real_config();
    let binding =
        generate_proof_core_certificate_receipt(&base, &unit_certificate(), &config).unwrap();

    let mut counts = binding.clone();
    counts.receipt.rejected = 1;
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &counts, &config),
        Err(ProofCoreReceiptError::ReceiptMismatch)
    ));

    let mut version = binding.clone();
    version.receipt.checker_version.push_str(" tampered");
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &version, &config),
        Err(ProofCoreReceiptError::ReceiptMismatch)
    ));

    let mut commit = binding;
    commit.receipt.source_commit = Some("0".repeat(40));
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &commit, &config),
        Err(ProofCoreReceiptError::ReceiptMismatch)
    ));
}

#[test]
fn receipt_rejects_tampered_certificate() {
    let base = base_source();
    let config = real_config();
    let mut binding =
        generate_proof_core_certificate_receipt(&base, &unit_certificate(), &config).unwrap();
    binding.certificate.run.step_events[0]
        .push(tipo_core::TraceEvent::Allocate(tipo_core::ResourceId(0)));
    assert!(matches!(
        verify_proof_core_certificate_receipt(&base, &binding, &config),
        Err(ProofCoreReceiptError::Certificate(_))
    ));
}

#[test]
fn generation_rejects_decoy_theorem_type_from_facade() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!(
        "tipo-proof-core-receipt-fake-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1330 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedProofCoreSafety × ProofCoreCertificateOK"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let result = generate_proof_core_certificate_receipt(
        &base_source(),
        &unit_certificate(),
        &AnttConfig::new(binary),
    );
    assert!(matches!(
        result,
        Err(ProofCoreReceiptError::TheoremTypeMismatch)
    ));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn real_receipt_matches_facade_output() {
    let base = base_source();
    let certificate = delete_certificate();
    let source =
        tipo_core::proof_core_certificate::emit_proof_core_certificate_source(&base, &certificate)
            .unwrap();
    let receipt = check_antt_proof(&real_config(), &source, PROOF_CORE_RECEIPT_THEOREM).unwrap();
    assert!(proof_core_receipt_theorem_type_matches(&certificate, &receipt.theorem_type).unwrap());
    check_proof_core_certificate(&certificate).unwrap();
}
