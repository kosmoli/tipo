mod antt;
mod ast;
pub mod authority;
mod borrow_correspondence;
mod certificate;
mod contract;
mod correspondence;
mod coverage;
mod effect_ir;
mod eval;
mod eval_ownership;
mod full_correspondence;
mod lower;
mod module_certificate;
mod module_contract;
mod ownership;
mod parser;
pub mod proof_core;
pub mod proof_core_certificate;
pub mod proof_core_correspondence;
pub mod proof_core_receipt;
mod resolve;
mod safety;
mod trace;
mod typecheck;

pub use antt::{
    check_antt_proof, verify_antt_receipt, AnttConfig, AnttError, AnttReceipt,
    ANTT_EXPECTED_COMMIT, ANTT_EXPECTED_VERSION, ANTT_SAFETY_THEOREM_FRAGMENT,
};
pub use ast::{Expr, ExprKind, Module, ModuleDecl, TypeExpr};
pub use authority::{
    find_project_root, AuthorityBundle, AuthorityError, AxiomSet, FileCommitment, KernelIdentity,
};
pub use borrow_correspondence::{
    borrow_correspondence_source_digest, borrow_lowering_source_digest,
    check_borrow_correspondence_source, check_borrow_lowering_source,
    emit_borrow_correspondence_proof, emit_borrow_lowering_proof, encode_borrow_correspondence,
    encode_borrow_lowering, BorrowCorrespondenceError, BorrowCorrespondenceManifest,
    BorrowLowerManifest, BORROW_CORRESPONDENCE_THEOREM, BORROW_LOWERING_THEOREM,
};
pub use certificate::{
    check_certificate, check_certificate_resolved, check_certificate_with_antt,
    check_certificate_with_correspondence, check_program_correct, check_program_correct_with_antt,
    check_program_correct_with_correspondence, digest_coverage, digest_ownership, digest_to_hex,
    digest_typed, forge_certificate, generate_certificate, generate_certificate_resolved,
    generate_certificate_with_antt, generate_certificate_with_correspondence, parse_digest_hex,
    required_obligations, AnttBinding, Certificate, CertificateError, CertificateReport, Digest,
    Env, Forgery, ProgramCorrect, ProofObligation, CERTIFICATE_THEOREM, CERTIFICATE_VERSION,
};
pub use contract::{
    bind_module_contract, check_contract, module_specification_digest, parse_contract,
    parse_module_contract, specification_digest, BoundModuleContract, BoundModuleDeclaration,
    Contract, ContractCallEvidence, ContractError, ContractExpr, ContractReport, ModuleContract,
    ModuleContractDeclaration, ModuleContractError, QuantifiedParameter, QuantifiedParameterType,
};
pub use correspondence::{
    check_correspondence_source, correspondence_source_digest, emit_correspondence_proof,
    encode_correspondence, CorrespondenceError, CorrespondenceManifest, CORRESPONDENCE_THEOREM,
};
pub use coverage::{
    check_coverage_expr, check_coverage_module, CleanupKey, CoverageError, CoverageReport,
};
pub use effect_ir::{digest_effect_ir, EffectIr, EffectSummary, EFFECT_IR_VERSION};
pub use eval::{
    apply_value, apply_value_with_globals, eval, eval_module, eval_owned, eval_owned_program,
    eval_typed, eval_typed_module, live_resources, reachable_resources, runtime_value_matches_type,
    terminal_resources_match, validate_execution, validate_runtime_value, EvalError, EvalOutcome,
    Frame, ResourceState, RuntimeTypeError, State, Value,
};
pub use full_correspondence::{
    check_module_correspondence_source, check_typed_proof_core_source,
    emit_module_correspondence_source, emit_typed_proof_core_source, encode_typed_proof_core_run,
    FullCorrespondenceError, ModuleCorrespondenceManifest, MODULE_CORRESPONDENCE_THEOREM,
};
pub use lower::{lower_resolved, lower_resolved_module, lower_typed, lower_typed_module};
pub use module_certificate::{
    check_module_certificate, derive_module_semantic_safety, digest_named_typed_module,
    digest_ownership_module, erase_module_correct, generate_module_certificate,
    verify_module_erasure, ErasedModule, ModuleCertificate, ModuleCertificateError,
    ModuleCertificateReport, ModuleCorrect, ModuleErasureReport, MODULE_CERTIFICATE_THEOREM,
    MODULE_CERTIFICATE_VERSION,
};
pub use module_contract::{check_module_contract, ModuleContractCheck, ModuleContractReport};
pub use ownership::{
    CleanupAction, CleanupNode, CleanupPlan, CleanupReason, OwnedDecl, OwnedExpr, OwnedExprKind,
    OwnedProgram, OwnedStmt,
};
pub use parser::{parse_expr, parse_module, parse_type_expr, ParseExprError};
pub use resolve::{
    resolve, resolve_module, BindingId, ResolveError, ResolvedExpr, ResolvedExprKind,
    ResolvedModule, ResolvedModuleDecl,
};
pub use safety::{
    computational_digest, derive_semantic_safety, erase_program_correct, verify_erasure,
    verify_erasure_resolved, verify_erasure_with_antt, verify_erasure_with_correspondence,
    ErasedProgram, ErasureReport, SemanticSafety,
};
pub use trace::{
    no_double_delete, replay_trace, resource_safe, validate_trace, LoanId, ResourceId, Trace,
    TraceEvent, TraceValidationError, ValidatedTrace,
};
pub use typecheck::{
    check, check_module, check_resolved, check_resolved_expected, Ownership, RegionId, Type,
    TypeError, TypedExpr, TypedExprKind, TypedModule, TypedModuleDecl,
};

use tipo_syntax::parse_all;

pub fn parse_program(input: &str) -> Result<Expr, String> {
    let datums = parse_all(input).map_err(|error| error.to_string())?;
    if datums.len() != 1 {
        return Err(format!("expected one program, found {}", datums.len()));
    }
    parse_expr(&datums[0]).map_err(|error| error.to_string())
}
