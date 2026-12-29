use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};

use crate::antt::{check_antt_proof, verify_antt_receipt, AnttConfig, AnttError, AnttReceipt};
use crate::proof_core_certificate::{
    check_proof_core_certificate, emit_proof_core_certificate_source, ProofCoreCertificate,
    ProofCoreCertificateError, ProofCoreCertificateReport, PROOF_CORE_CERTIFICATE_THEOREM,
};
use crate::proof_core_correspondence::{
    render_events, render_expr, render_state, render_type, render_value, ProofCoreError,
};

pub const PROOF_CORE_RECEIPT_THEOREM: &str = PROOF_CORE_CERTIFICATE_THEOREM;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofCoreCertificateReceipt {
    pub certificate: ProofCoreCertificate,
    pub receipt: AnttReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofCoreReceiptError {
    Certificate(ProofCoreCertificateError),
    Antt(AnttError),
    SourceMismatch,
    SourceDigestMismatch,
    TheoremNameMismatch,
    TheoremTypeMismatch,
    TheoremTypeDigestMismatch,
    ReceiptMismatch,
}

impl fmt::Display for ProofCoreReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Certificate(error) => write!(f, "proof-core receipt certificate error: {error}"),
            Self::Antt(error) => write!(f, "proof-core receipt AnTT error: {error}"),
            Self::SourceMismatch => write!(
                f,
                "proof-core receipt source does not match canonical regeneration"
            ),
            Self::SourceDigestMismatch => write!(f, "proof-core receipt source digest mismatch"),
            Self::TheoremNameMismatch => write!(f, "proof-core receipt theorem name mismatch"),
            Self::TheoremTypeMismatch => write!(f, "proof-core receipt theorem type mismatch"),
            Self::TheoremTypeDigestMismatch => {
                write!(f, "proof-core receipt theorem-type digest mismatch")
            }
            Self::ReceiptMismatch => write!(
                f,
                "proof-core receipt does not match facade re-verification"
            ),
        }
    }
}

impl std::error::Error for ProofCoreReceiptError {}

fn digest(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

fn map_render_error(error: ProofCoreError) -> ProofCoreReceiptError {
    match error {
        ProofCoreError::UnsupportedEvent(event) => {
            ProofCoreReceiptError::Certificate(ProofCoreCertificateError::UnsupportedEvent(event))
        }
        other => ProofCoreReceiptError::Certificate(ProofCoreCertificateError::Encoding(other)),
    }
}

fn render_theorem_state(state: &crate::proof_core::ProofState) -> String {
    let rendered = render_state(state);
    let fields = rendered
        .strip_prefix("record bInitial ")
        .expect("proof-state renderer must use the canonical record prefix");
    format!("(let x : BState = bInitial in record {fields})")
}

pub fn proof_core_receipt_theorem_type(
    certificate: &ProofCoreCertificate,
) -> Result<String, ProofCoreReceiptError> {
    Ok(format!(
        "CommittedProofCoreSafety m226ProofCoreCommitment {} {} {} {} {}",
        render_expr(&certificate.commitment.expr),
        render_type(certificate.commitment.result_type),
        render_events(&certificate.commitment.events).map_err(map_render_error)?,
        render_value(&certificate.commitment.value),
        render_theorem_state(&certificate.commitment.final_state)
    ))
}

fn normalize_theorem_type(value: &str) -> String {
    value
        .chars()
        .filter(|character| !character.is_whitespace() && *character != '(' && *character != ')')
        .collect()
}

pub fn proof_core_receipt_theorem_type_matches(
    certificate: &ProofCoreCertificate,
    actual: &str,
) -> Result<bool, ProofCoreReceiptError> {
    Ok(
        normalize_theorem_type(&proof_core_receipt_theorem_type(certificate)?)
            == normalize_theorem_type(actual),
    )
}

fn validate_receipt_identity(
    certificate: &ProofCoreCertificate,
    source: &str,
    receipt: &AnttReceipt,
) -> Result<(), ProofCoreReceiptError> {
    if receipt.theorem_name != PROOF_CORE_RECEIPT_THEOREM {
        return Err(ProofCoreReceiptError::TheoremNameMismatch);
    }
    if receipt.source_digest != digest(source.as_bytes()) {
        return Err(ProofCoreReceiptError::SourceDigestMismatch);
    }
    if !proof_core_receipt_theorem_type_matches(certificate, &receipt.theorem_type)? {
        return Err(ProofCoreReceiptError::TheoremTypeMismatch);
    }
    if receipt.theorem_type_digest != digest(receipt.theorem_type.as_bytes()) {
        return Err(ProofCoreReceiptError::TheoremTypeDigestMismatch);
    }
    Ok(())
}

fn map_antt_error(error: AnttError) -> ProofCoreReceiptError {
    match error {
        AnttError::ReceiptMismatch(_) => ProofCoreReceiptError::ReceiptMismatch,
        other => ProofCoreReceiptError::Antt(other),
    }
}

pub fn generate_proof_core_certificate_receipt(
    base: &str,
    certificate: &ProofCoreCertificate,
    config: &AnttConfig,
) -> Result<ProofCoreCertificateReceipt, ProofCoreReceiptError> {
    check_proof_core_certificate(certificate).map_err(ProofCoreReceiptError::Certificate)?;
    let source = emit_proof_core_certificate_source(base, certificate)
        .map_err(ProofCoreReceiptError::Certificate)?;
    let receipt =
        check_antt_proof(config, &source, PROOF_CORE_RECEIPT_THEOREM).map_err(map_antt_error)?;
    validate_receipt_identity(certificate, &source, &receipt)?;
    Ok(ProofCoreCertificateReceipt {
        certificate: certificate.clone(),
        receipt,
    })
}

pub fn verify_proof_core_certificate_receipt(
    base: &str,
    binding: &ProofCoreCertificateReceipt,
    config: &AnttConfig,
) -> Result<ProofCoreCertificateReport, ProofCoreReceiptError> {
    let report = check_proof_core_certificate(&binding.certificate)
        .map_err(ProofCoreReceiptError::Certificate)?;
    let source = emit_proof_core_certificate_source(base, &binding.certificate)
        .map_err(ProofCoreReceiptError::Certificate)?;
    validate_receipt_identity(&binding.certificate, &source, &binding.receipt)?;
    verify_antt_receipt(
        config,
        &source,
        PROOF_CORE_RECEIPT_THEOREM,
        &binding.receipt,
    )
    .map_err(map_antt_error)?;
    Ok(report)
}
