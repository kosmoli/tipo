use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};

use crate::antt::{
    check_antt_proof, verify_antt_receipt, AnttConfig, AnttError, AnttReceipt,
    ANTT_SAFETY_THEOREM_FRAGMENT,
};
use crate::borrow_correspondence::{
    emit_borrow_correspondence_proof, emit_borrow_lowering_proof, encode_borrow_correspondence,
    encode_borrow_lowering, BorrowCorrespondenceError, BORROW_CORRESPONDENCE_THEOREM,
    BORROW_LOWERING_THEOREM,
};
use crate::contract::{
    check_contract, specification_digest, Contract, ContractError, ContractReport,
};
use crate::correspondence::{
    emit_correspondence_proof, encode_correspondence, CorrespondenceError, CORRESPONDENCE_THEOREM,
};
use crate::coverage::{check_coverage_expr, CoverageError, CoverageReport};
use crate::effect_ir::{digest_effect_ir, EffectIr};
use crate::eval::{eval_typed, validate_execution, EvalOutcome};
use crate::lower::lower_typed;
use crate::ownership::{OwnedExpr, OwnedExprKind, OwnedStmt};
use crate::resolve::ResolvedExpr;
use crate::trace::{replay_trace, ValidatedTrace};
use crate::typecheck::{check_resolved, TypedExpr};

pub type Digest = [u8; 32];

pub const CERTIFICATE_VERSION: u32 = 2;
pub const CERTIFICATE_THEOREM: &str = "DerivationCorrect/2";
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Env {
    pub dependency_digest: Digest,
    pub semantics_version: Digest,
    pub axiom_set: Digest,
    pub kernel_configuration: Digest,
}

impl Env {
    pub fn fixture() -> Self {
        Self {
            dependency_digest: digest_bytes(b"tipo-dependencies-m2.2-v1"),
            semantics_version: digest_bytes(b"tipo-semantics-m2.23-v2"),
            axiom_set: digest_bytes(b"antt-no-extra-axioms"),
            kernel_configuration: digest_bytes(b"antt-3237c1496bb7566637d2bacf51c67d8c984d4e56"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ProofObligation {
    WellTyped,
    OwnershipSafe,
    BorrowSafe,
    EffectSafe,
    LoweringCovered,
    Satisfies,
}

pub fn required_obligations() -> Vec<ProofObligation> {
    vec![
        ProofObligation::WellTyped,
        ProofObligation::OwnershipSafe,
        ProofObligation::BorrowSafe,
        ProofObligation::EffectSafe,
        ProofObligation::LoweringCovered,
        ProofObligation::Satisfies,
    ]
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnttBinding {
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub coverage_digest: Digest,
    pub theorem_fragment: String,
    pub receipt: AnttReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Certificate {
    pub version: u32,
    pub declaration_id: u64,
    pub specification_name: String,
    pub specification_digest: Digest,
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub coverage_digest: Digest,
    pub env: Env,
    pub obligations: Vec<ProofObligation>,
    pub theorem: String,
    #[serde(default)]
    pub antt_binding: Option<AnttBinding>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Forgery {
    OmitDrop,
    TamperLowering,
    ForgedCoverageDigest,
    TamperEffectDigest,
    WrongEnv,
    MissingObligation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CertificateError {
    VersionMismatch,
    EnvironmentMismatch,
    SpecificationMismatch,
    SpecificationNameMismatch,
    ObligationsMismatch,
    TheoremMismatch,
    TypedIrDigestMismatch,
    EffectIrDigestMismatch,
    OwnershipIrDigestMismatch,
    CoverageDigestMismatch,
    Coverage(CoverageError),
    Contract(ContractError),
    AnttBindingMissing,
    AnttBindingRequiresFacade,
    AnttBindingMismatch(String),
    Antt(AnttError),
    Correspondence(CorrespondenceError),
    BorrowCorrespondence(BorrowCorrespondenceError),
    ErasureMismatch(String),
    Execution(String),
    TypeCheck(String),
}

impl fmt::Display for CertificateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CertificateError::VersionMismatch => write!(f, "certificate version mismatch"),
            CertificateError::EnvironmentMismatch => write!(f, "certificate environment mismatch"),
            CertificateError::SpecificationMismatch => write!(f, "specification digest mismatch"),
            CertificateError::SpecificationNameMismatch => write!(f, "specification name mismatch"),
            CertificateError::ObligationsMismatch => write!(f, "proof obligation set mismatch"),
            CertificateError::TheoremMismatch => write!(f, "certificate theorem mismatch"),
            CertificateError::TypedIrDigestMismatch => write!(f, "typed IR digest mismatch"),
            CertificateError::EffectIrDigestMismatch => write!(f, "effect IR digest mismatch"),
            CertificateError::OwnershipIrDigestMismatch => {
                write!(f, "ownership IR digest mismatch")
            }
            CertificateError::CoverageDigestMismatch => write!(f, "coverage digest mismatch"),
            CertificateError::Coverage(error) => write!(f, "coverage failure: {error}"),
            CertificateError::Contract(error) => write!(f, "contract failure: {error}"),
            CertificateError::AnttBindingMissing => write!(f, "missing AnTT receipt binding"),
            CertificateError::AnttBindingRequiresFacade => {
                write!(f, "AnTT binding requires facade verification")
            }
            CertificateError::AnttBindingMismatch(message) => {
                write!(f, "AnTT binding mismatch: {message}")
            }
            CertificateError::Antt(error) => write!(f, "AnTT facade failure: {error}"),
            CertificateError::Correspondence(error) => {
                write!(f, "correspondence failure: {error}")
            }
            CertificateError::BorrowCorrespondence(error) => {
                write!(f, "borrow correspondence failure: {error}")
            }
            CertificateError::ErasureMismatch(message) => write!(f, "erasure mismatch: {message}"),
            CertificateError::Execution(error) => {
                write!(f, "execution validation failure: {error}")
            }
            CertificateError::TypeCheck(error) => {
                write!(f, "resolved input typecheck failed: {error}")
            }
        }
    }
}

impl std::error::Error for CertificateError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CertificateReport {
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub coverage_digest: Digest,
    pub cleanup_count: usize,
    pub trace_events: usize,
    pub result_type: String,
    pub specification_bound: bool,
    pub specification_satisfied: bool,
}

pub struct ProgramCorrect {
    pub report: CertificateReport,
    pub specification_digest: Digest,
    pub typed: TypedExpr,
    pub effect_ir: EffectIr,
    pub ownership_ir: OwnedExpr,
    pub outcome: EvalOutcome,
    pub validated_trace: ValidatedTrace,
    pub contract_report: ContractReport,
    pub antt_binding_verified: bool,
}

fn digest_bytes(bytes: &[u8]) -> Digest {
    Sha256::digest(bytes).into()
}

fn digest_json<T: Serialize>(value: &T) -> Digest {
    let bytes = serde_json::to_vec(value).expect("certificate input must serialize");
    digest_bytes(&bytes)
}

pub fn digest_typed(typed: &TypedExpr) -> Digest {
    digest_json(typed)
}

pub fn digest_ownership(ir: &OwnedExpr) -> Digest {
    digest_json(ir)
}

pub fn digest_coverage(report: &CoverageReport) -> Digest {
    digest_json(&(report.obligations, report.cleanups))
}

pub(crate) fn validate_contract_outcome(
    outcome: &EvalOutcome,
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<ValidatedTrace, String> {
    if contract.parameter.is_some() {
        replay_trace(&outcome.trace).map_err(|error| error.to_string())
    } else {
        validate_execution(outcome, &typed.ty)
    }
}

pub fn digest_to_hex(digest: Digest) -> String {
    let mut output = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write;
        write!(&mut output, "{byte:02x}").expect("hex write");
    }
    output
}

pub fn parse_digest_hex(input: &str) -> Result<Digest, String> {
    if input.len() != 64 {
        return Err("digest must contain exactly 64 hexadecimal characters".into());
    }
    let mut output = [0u8; 32];
    for (index, byte) in output.iter_mut().enumerate() {
        let start = index * 2;
        *byte = u8::from_str_radix(&input[start..start + 2], 16)
            .map_err(|error| format!("invalid digest hex: {error}"))?;
    }
    Ok(output)
}

fn remove_first_cleanup(expr: &mut OwnedExpr) -> bool {
    match &mut expr.kind {
        OwnedExprKind::Lambda {
            return_cleanup,
            body,
            ..
        } => {
            if !return_cleanup.is_empty() {
                return_cleanup.remove(0);
                true
            } else {
                remove_first_cleanup(body)
            }
        }
        OwnedExprKind::Apply {
            on_callee_error,
            on_non_callable,
            func,
            arg,
            ..
        } => {
            if !on_callee_error.is_empty() {
                on_callee_error.remove(0);
                true
            } else if !on_non_callable.is_empty() {
                on_non_callable.remove(0);
                true
            } else {
                remove_first_cleanup(func) || remove_first_cleanup(arg)
            }
        }
        OwnedExprKind::Let {
            cleanup,
            value,
            body,
            ..
        } => {
            if !cleanup.is_empty() {
                cleanup.remove(0);
                true
            } else {
                remove_first_cleanup(value) || remove_first_cleanup(body)
            }
        }
        OwnedExprKind::If {
            bad_cond_cleanup,
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            if !bad_cond_cleanup.is_empty() {
                bad_cond_cleanup.remove(0);
                true
            } else {
                remove_first_cleanup(cond)
                    || remove_first_cleanup(then_expr)
                    || remove_first_cleanup(else_expr)
            }
        }
        OwnedExprKind::Begin {
            steps,
            tail,
            error_tail_cleanup,
            ..
        } => {
            for step in steps {
                match step {
                    OwnedStmt::Eval(expr) => {
                        if remove_first_cleanup(expr) {
                            return true;
                        }
                    }
                    OwnedStmt::Cleanup(plan) if !plan.is_empty() => {
                        plan.remove(0);
                        return true;
                    }
                    _ => {}
                }
            }
            if !error_tail_cleanup.is_empty() {
                error_tail_cleanup.remove(0);
                return true;
            }
            remove_first_cleanup(tail)
        }
        OwnedExprKind::WithBorrow { cleanup, body, .. } => {
            if !cleanup.is_empty() {
                cleanup.remove(0);
                true
            } else {
                remove_first_cleanup(body)
            }
        }
        _ => false,
    }
}

fn tamper_first_new_handle(expr: &mut OwnedExpr) -> bool {
    match &mut expr.kind {
        OwnedExprKind::NewHandle => {
            expr.kind = OwnedExprKind::Int(0);
            true
        }
        OwnedExprKind::Lambda { body, .. } => tamper_first_new_handle(body),
        OwnedExprKind::Apply { func, arg, .. } => {
            tamper_first_new_handle(func) || tamper_first_new_handle(arg)
        }
        OwnedExprKind::Let { value, body, .. } => {
            tamper_first_new_handle(value) || tamper_first_new_handle(body)
        }
        OwnedExprKind::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => {
            tamper_first_new_handle(cond)
                || tamper_first_new_handle(then_expr)
                || tamper_first_new_handle(else_expr)
        }
        OwnedExprKind::Begin { steps, tail, .. } => {
            for step in steps {
                if let OwnedStmt::Eval(expr) = step {
                    if tamper_first_new_handle(expr) {
                        return true;
                    }
                }
            }
            tamper_first_new_handle(tail)
        }
        OwnedExprKind::WithBorrow { body, .. } => tamper_first_new_handle(body),
        _ => false,
    }
}

pub fn generate_certificate(typed: &TypedExpr, env: &Env, contract: &Contract) -> Certificate {
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir).expect("canonical lowering must cover cleanup");
    let effect_ir = EffectIr::infer_expr(typed);
    Certificate {
        version: CERTIFICATE_VERSION,
        declaration_id: 0,
        specification_name: contract.name.clone(),
        specification_digest: specification_digest(contract),
        typed_ir_digest: digest_typed(typed),
        effect_ir_digest: digest_effect_ir(&effect_ir),
        ownership_ir_digest: digest_ownership(&ir),
        coverage_digest: digest_coverage(&coverage),
        env: env.clone(),
        obligations: required_obligations(),
        theorem: CERTIFICATE_THEOREM.into(),
        antt_binding: None,
    }
}

pub fn generate_certificate_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
) -> Result<Certificate, CertificateError> {
    let typed =
        check_resolved(resolved).map_err(|error| CertificateError::TypeCheck(error.to_string()))?;
    Ok(generate_certificate(&typed, env, contract))
}

pub fn check_certificate_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<CertificateReport, CertificateError> {
    let typed =
        check_resolved(resolved).map_err(|error| CertificateError::TypeCheck(error.to_string()))?;
    check_certificate(&typed, env, contract, certificate)
}

pub fn generate_certificate_with_antt(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    config: &AnttConfig,
    proof_source: &str,
    theorem: &str,
) -> Result<Certificate, CertificateError> {
    let mut certificate = generate_certificate(typed, env, contract);
    let receipt =
        check_antt_proof(config, proof_source, theorem).map_err(CertificateError::Antt)?;
    if receipt.theorem_name != theorem
        || !receipt.theorem_type.contains(ANTT_SAFETY_THEOREM_FRAGMENT)
    {
        return Err(CertificateError::AnttBindingMismatch(
            "requested theorem does not have the expected safety fragment".into(),
        ));
    }
    certificate.antt_binding = Some(AnttBinding {
        typed_ir_digest: certificate.typed_ir_digest,
        effect_ir_digest: certificate.effect_ir_digest,
        ownership_ir_digest: certificate.ownership_ir_digest,
        specification_digest: certificate.specification_digest,
        coverage_digest: certificate.coverage_digest,
        theorem_fragment: ANTT_SAFETY_THEOREM_FRAGMENT.into(),
        receipt,
    });
    Ok(certificate)
}

pub fn forge_certificate(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    forgery: Forgery,
) -> Certificate {
    let mut certificate = generate_certificate(typed, env, contract);
    match forgery {
        Forgery::OmitDrop => {
            let mut ir = lower_typed(typed);
            assert!(remove_first_cleanup(&mut ir));
            certificate.ownership_ir_digest = digest_ownership(&ir);
            certificate.coverage_digest[0] ^= 0xff;
        }
        Forgery::TamperLowering => {
            let mut ir = lower_typed(typed);
            assert!(tamper_first_new_handle(&mut ir));
            certificate.ownership_ir_digest = digest_ownership(&ir);
        }
        Forgery::ForgedCoverageDigest => certificate.coverage_digest[0] ^= 0xff,
        Forgery::TamperEffectDigest => certificate.effect_ir_digest[0] ^= 0xff,
        Forgery::WrongEnv => certificate.env.semantics_version[0] ^= 0xff,
        Forgery::MissingObligation => {
            certificate
                .obligations
                .retain(|obligation| *obligation != ProofObligation::LoweringCovered);
        }
    }
    certificate
}

pub fn check_program_correct(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<ProgramCorrect, CertificateError> {
    if certificate.version != CERTIFICATE_VERSION {
        return Err(CertificateError::VersionMismatch);
    }
    if &certificate.env != env {
        return Err(CertificateError::EnvironmentMismatch);
    }
    if certificate.specification_name != contract.name {
        return Err(CertificateError::SpecificationNameMismatch);
    }
    if certificate.specification_digest != specification_digest(contract) {
        return Err(CertificateError::SpecificationMismatch);
    }
    let mut obligations = certificate.obligations.clone();
    obligations.sort();
    if obligations != required_obligations() {
        return Err(CertificateError::ObligationsMismatch);
    }
    if certificate.theorem != CERTIFICATE_THEOREM {
        return Err(CertificateError::TheoremMismatch);
    }
    let typed_ir_digest = digest_typed(typed);
    if certificate.typed_ir_digest != typed_ir_digest {
        return Err(CertificateError::TypedIrDigestMismatch);
    }
    let effect_ir = EffectIr::infer_expr(typed);
    let effect_ir_digest = digest_effect_ir(&effect_ir);
    if certificate.effect_ir_digest != effect_ir_digest {
        return Err(CertificateError::EffectIrDigestMismatch);
    }
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir).map_err(CertificateError::Coverage)?;
    let ownership_ir_digest = digest_ownership(&ir);
    if certificate.ownership_ir_digest != ownership_ir_digest {
        return Err(CertificateError::OwnershipIrDigestMismatch);
    }
    let coverage_digest = digest_coverage(&coverage);
    if certificate.coverage_digest != coverage_digest {
        return Err(CertificateError::CoverageDigestMismatch);
    }
    let outcome = eval_typed(typed);
    let validated_trace = validate_contract_outcome(&outcome, typed, contract)
        .map_err(CertificateError::Execution)?;
    let contract_report = check_contract(typed, contract).map_err(CertificateError::Contract)?;
    let report = CertificateReport {
        typed_ir_digest,
        effect_ir_digest,
        ownership_ir_digest,
        coverage_digest,
        cleanup_count: coverage.cleanups,
        trace_events: outcome.trace.events.len(),
        result_type: format!("{:?}", typed.ty),
        specification_bound: true,
        specification_satisfied: contract_report.require_satisfied
            && contract_report.ensure_satisfied,
    };
    Ok(ProgramCorrect {
        report,
        specification_digest: certificate.specification_digest,
        typed: typed.clone(),
        effect_ir,
        ownership_ir: ir,
        outcome,
        validated_trace,
        contract_report,
        antt_binding_verified: false,
    })
}

pub fn check_certificate(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<CertificateReport, CertificateError> {
    if certificate.antt_binding.is_some() {
        return Err(CertificateError::AnttBindingRequiresFacade);
    }
    Ok(check_program_correct(typed, env, contract, certificate)?.report)
}

pub fn check_program_correct_with_antt(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    proof_source: &str,
    theorem: &str,
) -> Result<ProgramCorrect, CertificateError> {
    let mut correct = check_program_correct(typed, env, contract, certificate)?;
    let binding = certificate
        .antt_binding
        .as_ref()
        .ok_or(CertificateError::AnttBindingMissing)?;
    if binding.typed_ir_digest != correct.report.typed_ir_digest
        || binding.effect_ir_digest != correct.report.effect_ir_digest
        || binding.ownership_ir_digest != correct.report.ownership_ir_digest
        || binding.specification_digest != correct.specification_digest
        || binding.coverage_digest != correct.report.coverage_digest
    {
        return Err(CertificateError::AnttBindingMismatch(
            "binding digests do not match authoritative program commitments".into(),
        ));
    }
    if binding.theorem_fragment != ANTT_SAFETY_THEOREM_FRAGMENT
        || binding.receipt.theorem_name != theorem
        || !binding
            .receipt
            .theorem_type
            .contains(ANTT_SAFETY_THEOREM_FRAGMENT)
    {
        return Err(CertificateError::AnttBindingMismatch(
            "binding theorem claim does not match the requested safety theorem".into(),
        ));
    }
    verify_antt_receipt(config, proof_source, theorem, &binding.receipt)
        .map_err(CertificateError::Antt)?;
    correct.antt_binding_verified = true;
    Ok(correct)
}

pub fn check_certificate_with_antt(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    proof_source: &str,
    theorem: &str,
) -> Result<CertificateReport, CertificateError> {
    Ok(check_program_correct_with_antt(
        typed,
        env,
        contract,
        certificate,
        config,
        proof_source,
        theorem,
    )?
    .report)
}

pub fn generate_certificate_with_correspondence(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    config: &AnttConfig,
    base_proof_source: &str,
    theorem: &str,
) -> Result<Certificate, CertificateError> {
    let proof_source = if theorem == BORROW_LOWERING_THEOREM {
        let manifest = encode_borrow_lowering(typed, contract)
            .map_err(CertificateError::BorrowCorrespondence)?;
        emit_borrow_lowering_proof(base_proof_source, &manifest)
    } else if theorem == BORROW_CORRESPONDENCE_THEOREM {
        let manifest = encode_borrow_correspondence(typed, contract)
            .map_err(CertificateError::BorrowCorrespondence)?;
        emit_borrow_correspondence_proof(base_proof_source, &manifest)
    } else if theorem == CORRESPONDENCE_THEOREM {
        let manifest =
            encode_correspondence(typed, contract).map_err(CertificateError::Correspondence)?;
        emit_correspondence_proof(base_proof_source, &manifest)
    } else {
        return Err(CertificateError::Correspondence(
            CorrespondenceError::TheoremMismatch,
        ));
    };
    generate_certificate_with_antt(typed, env, contract, config, &proof_source, theorem)
}

pub fn check_program_correct_with_correspondence(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    base_proof_source: &str,
    theorem: &str,
) -> Result<ProgramCorrect, CertificateError> {
    let proof_source = if theorem == BORROW_LOWERING_THEOREM {
        let manifest = encode_borrow_lowering(typed, contract)
            .map_err(CertificateError::BorrowCorrespondence)?;
        emit_borrow_lowering_proof(base_proof_source, &manifest)
    } else if theorem == BORROW_CORRESPONDENCE_THEOREM {
        let manifest = encode_borrow_correspondence(typed, contract)
            .map_err(CertificateError::BorrowCorrespondence)?;
        emit_borrow_correspondence_proof(base_proof_source, &manifest)
    } else if theorem == CORRESPONDENCE_THEOREM {
        let manifest =
            encode_correspondence(typed, contract).map_err(CertificateError::Correspondence)?;
        emit_correspondence_proof(base_proof_source, &manifest)
    } else {
        return Err(CertificateError::Correspondence(
            CorrespondenceError::TheoremMismatch,
        ));
    };
    check_program_correct_with_antt(
        typed,
        env,
        contract,
        certificate,
        config,
        &proof_source,
        theorem,
    )
}

pub fn check_certificate_with_correspondence(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    base_proof_source: &str,
    theorem: &str,
) -> Result<CertificateReport, CertificateError> {
    Ok(check_program_correct_with_correspondence(
        typed,
        env,
        contract,
        certificate,
        config,
        base_proof_source,
        theorem,
    )?
    .report)
}
