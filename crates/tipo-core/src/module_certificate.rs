use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};

use crate::ast::Module;
use crate::certificate::{digest_coverage, required_obligations, Digest, Env, ProofObligation};
use crate::contract::{
    bind_module_contract, module_specification_digest, ModuleContract, ModuleContractError,
};
use crate::coverage::check_coverage_module;
use crate::effect_ir::{digest_effect_ir, EffectIr};
use crate::eval::{runtime_value_matches_type, terminal_resources_match, EvalOutcome, Value};
use crate::lower::lower_typed_module;
use crate::module_contract::{check_module_contract, ModuleContractReport};
use crate::ownership::OwnedProgram;
use crate::resolve::BindingId;
use crate::safety::{computational_digest, SemanticSafety};
use crate::trace::{validate_trace, ValidatedTrace};
use crate::typecheck::{check_module, Type, TypedExpr, TypedModule};

pub const MODULE_CERTIFICATE_VERSION: u32 = 2;
pub const MODULE_CERTIFICATE_THEOREM: &str = "ModuleDerivationCorrect/2";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleCertificate {
    pub version: u32,
    pub specification_name: String,
    pub specification_digest: Digest,
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub coverage_digest: Digest,
    pub computational_digest: Digest,
    pub env: Env,
    pub obligations: Vec<ProofObligation>,
    pub theorem: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModuleCertificateError {
    ModuleContract(ModuleContractError),
    VersionMismatch,
    EnvironmentMismatch,
    SpecificationNameMismatch,
    SpecificationMismatch,
    TypedIrDigestMismatch,
    EffectIrDigestMismatch,
    OwnershipIrDigestMismatch,
    CoverageDigestMismatch,
    ComputationalDigestMismatch,
    ObligationsMismatch,
    TheoremMismatch,
    ErasureMismatch(String),
}

impl fmt::Display for ModuleCertificateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ModuleContract(error) => {
                write!(f, "module certificate contract failure: {error}")
            }
            Self::VersionMismatch => write!(f, "module certificate version mismatch"),
            Self::EnvironmentMismatch => write!(f, "module certificate environment mismatch"),
            Self::SpecificationNameMismatch => {
                write!(f, "module certificate specification name mismatch")
            }
            Self::SpecificationMismatch => write!(f, "module specification digest mismatch"),
            Self::TypedIrDigestMismatch => write!(f, "module typed IR digest mismatch"),
            Self::EffectIrDigestMismatch => write!(f, "module effect IR digest mismatch"),
            Self::OwnershipIrDigestMismatch => write!(f, "module ownership IR digest mismatch"),
            Self::CoverageDigestMismatch => write!(f, "module coverage digest mismatch"),
            Self::ComputationalDigestMismatch => write!(f, "module computational digest mismatch"),
            Self::ObligationsMismatch => write!(f, "module proof obligation set mismatch"),
            Self::TheoremMismatch => write!(f, "module theorem mismatch"),
            Self::ErasureMismatch(message) => write!(f, "module erasure mismatch: {message}"),
        }
    }
}

impl std::error::Error for ModuleCertificateError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleCertificateReport {
    pub specification_digest: Digest,
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub coverage_digest: Digest,
    pub computational_digest: Digest,
    pub declaration_count: usize,
    pub cleanup_count: usize,
    pub trace_events: usize,
    pub result_type: String,
    pub specification_satisfied: bool,
}

pub struct ModuleCorrect {
    pub report: ModuleCertificateReport,
    pub specification_digest: Digest,
    pub typed: TypedModule,
    pub effect_ir: EffectIr,
    pub ownership_ir: OwnedProgram,
    pub outcome: EvalOutcome,
    pub validated_trace: ValidatedTrace,
    pub contract_report: ModuleContractReport,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErasedModule {
    pub typed_ir_digest: Digest,
    pub effect_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub coverage_digest: Digest,
    pub computational_digest: Digest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModuleErasureReport {
    pub erased: ErasedModule,
    pub module_execution_equal: bool,
    pub declaration_checks_equal: bool,
    pub semantic_safety: SemanticSafety,
}

#[derive(Serialize)]
struct CanonicalNamedDeclaration<'a> {
    name: &'a str,
    binder: BindingId,
    ty: &'a Type,
    value: &'a TypedExpr,
}

#[derive(Serialize)]
struct CanonicalNamedModule<'a> {
    declarations: Vec<CanonicalNamedDeclaration<'a>>,
    body: &'a TypedExpr,
}

pub fn digest_named_typed_module(module: &Module, typed: &TypedModule) -> Digest {
    assert_eq!(module.declarations.len(), typed.declarations.len());
    let canonical = CanonicalNamedModule {
        declarations: module
            .declarations
            .iter()
            .zip(&typed.declarations)
            .map(|(source, typed)| CanonicalNamedDeclaration {
                name: &source.name,
                binder: typed.binder,
                ty: &typed.ty,
                value: &typed.value,
            })
            .collect(),
        body: &typed.body,
    };
    let bytes = serde_json::to_vec(&canonical).expect("named typed module must serialize");
    let mut hasher = Sha256::new();
    hasher.update(b"tipo-named-typed-module-v1\0");
    hasher.update(bytes);
    hasher.finalize().into()
}

pub fn digest_ownership_module(ir: &OwnedProgram) -> Digest {
    let bytes = serde_json::to_vec(ir).expect("module ownership IR must serialize");
    let mut hasher = Sha256::new();
    hasher.update(b"tipo-ownership-module-v1\0");
    hasher.update(bytes);
    hasher.finalize().into()
}

fn rebuild_module_evidence(
    module: &Module,
    env: &Env,
    contract: &ModuleContract,
) -> Result<(ModuleCertificate, ModuleCorrect), ModuleCertificateError> {
    let typed = check_module(module)
        .map_err(ModuleContractError::Module)
        .map_err(ModuleCertificateError::ModuleContract)?;
    bind_module_contract(module, &typed, contract)
        .map_err(ModuleCertificateError::ModuleContract)?;
    let ownership_ir = lower_typed_module(&typed);
    let coverage = check_coverage_module(&typed, &ownership_ir)
        .map_err(ModuleContractError::Coverage)
        .map_err(ModuleCertificateError::ModuleContract)?;
    let contract_report =
        check_module_contract(module, contract).map_err(ModuleCertificateError::ModuleContract)?;

    let specification_digest = module_specification_digest(contract);
    let typed_ir_digest = digest_named_typed_module(module, &typed);
    let effect_ir = EffectIr::infer_module(&typed);
    let effect_ir_digest = digest_effect_ir(&effect_ir);
    let ownership_ir_digest = digest_ownership_module(&ownership_ir);
    let coverage_digest = digest_coverage(&coverage);
    let outcome = contract_report.body.outcome.clone();
    let computational_digest = computational_digest(&outcome);
    let certificate = ModuleCertificate {
        version: MODULE_CERTIFICATE_VERSION,
        specification_name: contract.name.clone(),
        specification_digest,
        typed_ir_digest,
        effect_ir_digest,
        ownership_ir_digest,
        coverage_digest,
        computational_digest,
        env: env.clone(),
        obligations: required_obligations(),
        theorem: MODULE_CERTIFICATE_THEOREM.into(),
    };
    let report = ModuleCertificateReport {
        specification_digest,
        typed_ir_digest,
        effect_ir_digest,
        ownership_ir_digest,
        coverage_digest,
        computational_digest,
        declaration_count: typed.declarations.len(),
        cleanup_count: coverage.cleanups,
        trace_events: outcome.trace.events.len(),
        result_type: format!("{:?}", typed.body.ty),
        specification_satisfied: contract_report.specification_satisfied(),
    };
    let correct = ModuleCorrect {
        report,
        specification_digest,
        typed,
        effect_ir,
        ownership_ir,
        outcome,
        validated_trace: contract_report.body.validated_trace.clone(),
        contract_report,
    };
    Ok((certificate, correct))
}

pub fn generate_module_certificate(
    module: &Module,
    env: &Env,
    contract: &ModuleContract,
) -> Result<ModuleCertificate, ModuleCertificateError> {
    rebuild_module_evidence(module, env, contract).map(|(certificate, _)| certificate)
}

pub fn check_module_certificate(
    module: &Module,
    env: &Env,
    contract: &ModuleContract,
    certificate: &ModuleCertificate,
) -> Result<ModuleCorrect, ModuleCertificateError> {
    let (expected, correct) = rebuild_module_evidence(module, env, contract)?;
    if certificate.version != expected.version {
        return Err(ModuleCertificateError::VersionMismatch);
    }
    if certificate.env != expected.env {
        return Err(ModuleCertificateError::EnvironmentMismatch);
    }
    if certificate.specification_name != expected.specification_name {
        return Err(ModuleCertificateError::SpecificationNameMismatch);
    }
    if certificate.specification_digest != expected.specification_digest {
        return Err(ModuleCertificateError::SpecificationMismatch);
    }
    if certificate.typed_ir_digest != expected.typed_ir_digest {
        return Err(ModuleCertificateError::TypedIrDigestMismatch);
    }
    if certificate.effect_ir_digest != expected.effect_ir_digest {
        return Err(ModuleCertificateError::EffectIrDigestMismatch);
    }
    if certificate.ownership_ir_digest != expected.ownership_ir_digest {
        return Err(ModuleCertificateError::OwnershipIrDigestMismatch);
    }
    if certificate.coverage_digest != expected.coverage_digest {
        return Err(ModuleCertificateError::CoverageDigestMismatch);
    }
    if certificate.computational_digest != expected.computational_digest {
        return Err(ModuleCertificateError::ComputationalDigestMismatch);
    }
    if certificate.obligations != expected.obligations {
        return Err(ModuleCertificateError::ObligationsMismatch);
    }
    if certificate.theorem != expected.theorem {
        return Err(ModuleCertificateError::TheoremMismatch);
    }
    Ok(correct)
}

pub fn erase_module_correct(correct: &ModuleCorrect) -> ErasedModule {
    ErasedModule {
        typed_ir_digest: correct.report.typed_ir_digest,
        effect_ir_digest: correct.report.effect_ir_digest,
        ownership_ir_digest: correct.report.ownership_ir_digest,
        specification_digest: correct.specification_digest,
        coverage_digest: correct.report.coverage_digest,
        computational_digest: correct.report.computational_digest,
    }
}

pub fn derive_module_semantic_safety(correct: &ModuleCorrect) -> SemanticSafety {
    let result = correct.outcome.result.as_ref().ok();
    SemanticSafety {
        trace_safe: validate_trace(&correct.outcome.trace).is_ok(),
        runtime_type_safe: result
            .map(|value| match value {
                Value::Function { .. } => matches!(correct.typed.body.ty, Type::Arrow { .. }),
                _ => runtime_value_matches_type(
                    value,
                    &correct.typed.body.ty,
                    &correct.outcome.terminal_state,
                ),
            })
            .unwrap_or(false),
        terminal_resources_match: result
            .map(|value| terminal_resources_match(&correct.outcome.terminal_state, value))
            .unwrap_or(false),
        specification_satisfied: correct.contract_report.specification_satisfied(),
        effect_safe: correct.effect_ir.is_safe(&correct.outcome.trace),
    }
}

pub fn verify_module_erasure(
    module: &Module,
    env: &Env,
    contract: &ModuleContract,
    certificate: &ModuleCertificate,
) -> Result<ModuleErasureReport, ModuleCertificateError> {
    let first = check_module_certificate(module, env, contract, certificate)?;
    let second = check_module_certificate(module, env, contract, certificate)?;
    let erased = erase_module_correct(&first);
    let second_erased = erase_module_correct(&second);
    if erased != second_erased {
        return Err(ModuleCertificateError::ErasureMismatch(
            "module commitments changed across erasure".into(),
        ));
    }
    let module_execution_equal = first.outcome.trace == second.outcome.trace
        && first.outcome.result == second.outcome.result
        && first.outcome.terminal_state == second.outcome.terminal_state;
    if !module_execution_equal {
        return Err(ModuleCertificateError::ErasureMismatch(
            "module execution changed across erasure".into(),
        ));
    }
    let declaration_checks_equal =
        first.contract_report.declarations == second.contract_report.declarations;
    if !declaration_checks_equal {
        return Err(ModuleCertificateError::ErasureMismatch(
            "declaration contract checks changed across erasure".into(),
        ));
    }
    Ok(ModuleErasureReport {
        erased,
        module_execution_equal,
        declaration_checks_equal,
        semantic_safety: derive_module_semantic_safety(&second),
    })
}
