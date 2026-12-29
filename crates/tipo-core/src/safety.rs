use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};

use crate::antt::AnttConfig;
use crate::certificate::{
    check_program_correct, check_program_correct_with_antt,
    check_program_correct_with_correspondence, digest_ownership, digest_typed,
    validate_contract_outcome, Certificate, CertificateError, Digest, Env, ProgramCorrect,
};
use crate::contract::{check_contract, specification_digest, Contract};
use crate::effect_ir::{digest_effect_ir, EffectIr};
use crate::eval::{
    eval_typed, runtime_value_matches_type, terminal_resources_match, EvalError, EvalOutcome,
    ResourceState, State, Value,
};
use crate::lower::lower_typed;
use crate::resolve::{BindingId, ResolvedExpr};
use crate::trace::{validate_trace, LoanId, ResourceId, Trace};
use crate::typecheck::{check_resolved, Type, TypedExpr};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticSafety {
    pub trace_safe: bool,
    pub runtime_type_safe: bool,
    pub terminal_resources_match: bool,
    pub specification_satisfied: bool,
    pub effect_safe: bool,
}

impl SemanticSafety {
    pub fn all(&self) -> bool {
        self.trace_safe
            && self.runtime_type_safe
            && self.terminal_resources_match
            && self.specification_satisfied
            && self.effect_safe
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErasedProgram {
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub computational_digest: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErasureReport {
    pub erased: ErasedProgram,
    pub trace_equal: bool,
    pub result_equal: bool,
    pub terminal_state_equal: bool,
    pub semantic_safety: SemanticSafety,
}

#[derive(Serialize)]
struct CanonicalFrame {
    values: Vec<(BindingId, Value)>,
}

#[derive(Serialize)]
struct CanonicalState {
    globals: Vec<(BindingId, Value)>,
    frames: Vec<CanonicalFrame>,
    ownership: Vec<(ResourceId, ResourceState)>,
    active_loans: Vec<(ResourceId, usize)>,
    active_loan_ids: Vec<LoanId>,
    moved_bindings: Vec<(BindingId, ResourceId)>,
    next_resource_id: u64,
    next_loan_id: u64,
}

#[derive(Serialize)]
struct CanonicalOutcome {
    result: Result<Value, EvalError>,
    trace: Trace,
    terminal_state: CanonicalState,
}

fn canonical_state(state: &State) -> CanonicalState {
    let mut globals: Vec<_> = state
        .globals
        .iter()
        .map(|(id, value)| (*id, value.clone()))
        .collect();
    globals.sort_by_key(|(id, _)| *id);
    let frames = state
        .frames
        .iter()
        .map(|frame| {
            let mut values: Vec<_> = frame
                .values
                .iter()
                .map(|(id, value)| (*id, value.clone()))
                .collect();
            values.sort_by_key(|(id, _)| *id);
            CanonicalFrame { values }
        })
        .collect();
    let mut ownership: Vec<_> = state
        .ownership
        .iter()
        .map(|(id, value)| (*id, *value))
        .collect();
    ownership.sort_by_key(|(id, _)| *id);
    let mut active_loans: Vec<_> = state
        .active_loans
        .iter()
        .map(|(id, count)| (*id, *count))
        .collect();
    active_loans.sort_by_key(|(id, _)| *id);
    let mut active_loan_ids: Vec<_> = state.active_loan_ids.iter().copied().collect();
    active_loan_ids.sort();
    let mut moved_bindings: Vec<_> = state
        .moved_bindings
        .iter()
        .map(|(id, resource)| (*id, *resource))
        .collect();
    moved_bindings.sort_by_key(|(id, _)| *id);
    CanonicalState {
        globals,
        frames,
        ownership,
        active_loans,
        active_loan_ids,
        moved_bindings,
        next_resource_id: state.next_resource_id,
        next_loan_id: state.next_loan_id,
    }
}

pub fn computational_digest(outcome: &EvalOutcome) -> Digest {
    let canonical = CanonicalOutcome {
        result: outcome.result.clone(),
        trace: outcome.trace.clone(),
        terminal_state: canonical_state(&outcome.terminal_state),
    };
    let bytes = serde_json::to_vec(&canonical).expect("evaluation outcome must serialize");
    Sha256::digest(bytes).into()
}

pub fn derive_semantic_safety(correct: &ProgramCorrect) -> SemanticSafety {
    let result = correct.outcome.result.as_ref().ok();
    SemanticSafety {
        trace_safe: validate_trace(&correct.outcome.trace).is_ok(),
        runtime_type_safe: result
            .map(|value| match value {
                Value::Function { .. } => matches!(correct.typed.ty, Type::Arrow { .. }),
                _ => runtime_value_matches_type(
                    value,
                    &correct.typed.ty,
                    &correct.outcome.terminal_state,
                ),
            })
            .unwrap_or(false),
        terminal_resources_match: result
            .map(|value| terminal_resources_match(&correct.outcome.terminal_state, value))
            .unwrap_or(false),
        specification_satisfied: correct.contract_report.require_satisfied
            && correct.contract_report.ensure_satisfied,
        effect_safe: correct.effect_ir.is_safe(&correct.outcome.trace),
    }
}

pub fn erase_program_correct(correct: &ProgramCorrect) -> ErasedProgram {
    ErasedProgram {
        typed_ir_digest: digest_typed(&correct.typed),
        effect_ir_digest: correct.report.effect_ir_digest,
        ownership_ir_digest: digest_ownership(&correct.ownership_ir),
        specification_digest: correct.specification_digest,
        computational_digest: computational_digest(&correct.outcome),
    }
}

pub fn verify_erasure(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<ErasureReport, CertificateError> {
    if certificate.antt_binding.is_some() {
        return Err(CertificateError::AnttBindingRequiresFacade);
    }
    let correct = check_program_correct(typed, env, contract, certificate)?;
    verify_erasure_from_correct(correct, typed, contract)
}

pub fn verify_erasure_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<ErasureReport, CertificateError> {
    let typed =
        check_resolved(resolved).map_err(|error| CertificateError::TypeCheck(error.to_string()))?;
    verify_erasure(&typed, env, contract, certificate)
}

pub fn verify_erasure_with_antt(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    proof_source: &str,
    theorem: &str,
) -> Result<ErasureReport, CertificateError> {
    let correct = check_program_correct_with_antt(
        typed,
        env,
        contract,
        certificate,
        config,
        proof_source,
        theorem,
    )?;
    verify_erasure_from_correct(correct, typed, contract)
}

pub fn verify_erasure_with_correspondence(
    typed: &TypedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
    config: &AnttConfig,
    base_proof_source: &str,
    theorem: &str,
) -> Result<ErasureReport, CertificateError> {
    let correct = check_program_correct_with_correspondence(
        typed,
        env,
        contract,
        certificate,
        config,
        base_proof_source,
        theorem,
    )?;
    verify_erasure_from_correct(correct, typed, contract)
}

fn verify_erasure_from_correct(
    correct: ProgramCorrect,
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<ErasureReport, CertificateError> {
    let erased = erase_program_correct(&correct);
    let outcome = eval_typed(typed);
    validate_contract_outcome(&outcome, typed, contract).map_err(CertificateError::Execution)?;
    check_contract(typed, contract).map_err(CertificateError::Contract)?;
    let ir = lower_typed(typed);
    let recomputed = ErasedProgram {
        typed_ir_digest: digest_typed(typed),
        effect_ir_digest: digest_effect_ir(&EffectIr::infer_expr(typed)),
        ownership_ir_digest: digest_ownership(&ir),
        specification_digest: specification_digest(contract),
        computational_digest: computational_digest(&outcome),
    };
    if erased != recomputed {
        return Err(CertificateError::ErasureMismatch(
            "erased commitments changed after re-execution".into(),
        ));
    }
    let trace_equal = correct.outcome.trace == outcome.trace;
    let result_equal = correct.outcome.result == outcome.result;
    let terminal_state_equal = correct.outcome.terminal_state == outcome.terminal_state;
    if !trace_equal || !result_equal || !terminal_state_equal {
        return Err(CertificateError::ErasureMismatch(
            "computational evidence changed after proof erasure".into(),
        ));
    }
    let semantic_safety = derive_semantic_safety(&correct);
    if !semantic_safety.all() {
        return Err(CertificateError::ErasureMismatch(
            "semantic safety is incomplete".into(),
        ));
    }
    Ok(ErasureReport {
        erased: recomputed,
        trace_equal,
        result_equal,
        terminal_state_equal,
        semantic_safety,
    })
}
