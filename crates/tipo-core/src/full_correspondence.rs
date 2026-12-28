use std::fmt;

use serde::Serialize;
use sha2::{Digest as Sha2Digest, Sha256};

use crate::contract::{Contract, ContractExpr, ModuleContract};
use crate::module_certificate::{
    check_module_certificate, ModuleCertificate, ModuleCertificateError,
};
use crate::proof_core::{
    run as run_proof_core, ProofBinding, ProofConfig, ProofExpr, ProofSlot, ProofState,
    ProofStepError, ProofType, ProofValue,
};
use crate::proof_core_correspondence::{
    check_proof_core_source, config_typing_proof, emit_proof_core_proof, encode_proof_core_run,
    let_binding_proof, render_events, render_expr, render_state, render_top_expr, render_type,
    render_value, steps_proof, value_slot_proof, ProofCoreError, ProofCoreManifest,
    PROOF_CORE_THEOREM,
};
use crate::resolve::BindingId;
use crate::typecheck::{Type, TypedExpr, TypedExprKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FullCorrespondenceError {
    UnsupportedExpression(String),
    UnboundGlobal(BindingId),
    UnsupportedType(Type),
    InvalidRun(String),
    Module(String),
    TheoremMismatch,
    ProofSourceMismatch,
}

impl fmt::Display for FullCorrespondenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedExpression(message) => {
                write!(f, "unsupported canonical expression: {message}")
            }
            Self::UnboundGlobal(binding) => {
                write!(f, "canonical closed expression contains global {binding:?}")
            }
            Self::UnsupportedType(ty) => write!(f, "unsupported canonical type {ty:?}"),
            Self::InvalidRun(message) => write!(f, "invalid canonical run: {message}"),
            Self::Module(message) => write!(f, "module correspondence failed: {message}"),
            Self::TheoremMismatch => write!(f, "canonical theorem mismatch"),
            Self::ProofSourceMismatch => write!(f, "canonical proof source mismatch"),
        }
    }
}

impl std::error::Error for FullCorrespondenceError {}

impl From<ProofStepError> for FullCorrespondenceError {
    fn from(error: ProofStepError) -> Self {
        Self::InvalidRun(error.to_string())
    }
}

impl From<ModuleCertificateError> for FullCorrespondenceError {
    fn from(error: ModuleCertificateError) -> Self {
        Self::Module(error.to_string())
    }
}

impl From<ProofCoreError> for FullCorrespondenceError {
    fn from(error: ProofCoreError) -> Self {
        match error {
            ProofCoreError::TheoremMismatch => Self::TheoremMismatch,
            ProofCoreError::ProofSourceMismatch => Self::ProofSourceMismatch,
            ProofCoreError::InvalidRun(message) => Self::InvalidRun(message),
            other => Self::UnsupportedExpression(other.to_string()),
        }
    }
}

fn proof_type(ty: &Type) -> Result<ProofType, FullCorrespondenceError> {
    match ty {
        Type::Unit => Ok(ProofType::Unit),
        Type::Bool => Ok(ProofType::Bool),
        Type::Int => Ok(ProofType::Int),
        Type::Handle => Ok(ProofType::Handle),
        Type::Ref(_) => Err(FullCorrespondenceError::UnsupportedType(ty.clone())),
        Type::Arrow { .. } => Err(FullCorrespondenceError::UnsupportedType(ty.clone())),
    }
}

fn binding_index(
    binding: BindingId,
    locals: &[BindingId],
) -> Result<usize, FullCorrespondenceError> {
    locals
        .iter()
        .position(|candidate| *candidate == binding)
        .ok_or(FullCorrespondenceError::UnboundGlobal(binding))
}

fn typed_to_proof_expr(
    typed: &TypedExpr,
    locals: &[BindingId],
) -> Result<ProofExpr, FullCorrespondenceError> {
    match &typed.kind {
        TypedExprKind::Int(value) if *value >= 0 => Ok(ProofExpr::Int(*value as u64)),
        TypedExprKind::Int(value) => Err(FullCorrespondenceError::UnsupportedExpression(format!(
            "negative integer {value} is outside the Nat proof fragment"
        ))),
        TypedExprKind::Bool(value) => Ok(ProofExpr::Bool(*value)),
        TypedExprKind::Unit => Ok(ProofExpr::Unit),
        TypedExprKind::NewHandle => Ok(ProofExpr::NewHandle),
        TypedExprKind::Var(binding) => Ok(ProofExpr::Var(binding_index(*binding, locals)?)),
        TypedExprKind::Lambda { .. } | TypedExprKind::Apply { .. } => {
            Err(FullCorrespondenceError::UnsupportedExpression(format!(
                "{:?} is outside the closed proof-core fragment",
                typed.kind
            )))
        }
        TypedExprKind::Let {
            binder,
            value,
            body,
        } => {
            let value_type = proof_type(&value.ty)?;
            let value = typed_to_proof_expr(value, locals)?;
            let mut body_locals = Vec::with_capacity(locals.len() + 1);
            body_locals.push(*binder);
            body_locals.extend_from_slice(locals);
            let body = typed_to_proof_expr(body, &body_locals)?;
            Ok(ProofExpr::Let {
                ty: value_type,
                value: Box::new(value),
                body: Box::new(body),
            })
        }
        TypedExprKind::Begin(expressions) => {
            let mut translated = Vec::with_capacity(expressions.len());
            for expression in expressions {
                translated.push(typed_to_proof_expr(expression, locals)?);
            }
            Ok(fold_begin(translated))
        }
        TypedExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => Ok(ProofExpr::If(
            Box::new(typed_to_proof_expr(cond, locals)?),
            Box::new(typed_to_proof_expr(then_expr, locals)?),
            Box::new(typed_to_proof_expr(else_expr, locals)?),
        )),
        TypedExprKind::Move(binding) => Ok(ProofExpr::Move(binding_index(*binding, locals)?)),
        TypedExprKind::Delete(binding) => Ok(ProofExpr::Delete(binding_index(*binding, locals)?)),
        TypedExprKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            let owner = binding_index(*owner, locals)?;
            let mut body_locals = Vec::with_capacity(locals.len() + 1);
            body_locals.push(*borrower);
            body_locals.extend_from_slice(locals);
            Ok(ProofExpr::WithBorrow {
                owner,
                body: Box::new(typed_to_proof_expr(body, &body_locals)?),
            })
        }
        TypedExprKind::Read(binding) => Ok(ProofExpr::Read(binding_index(*binding, locals)?)),
    }
}

fn fold_begin(mut expressions: Vec<ProofExpr>) -> ProofExpr {
    match expressions.pop() {
        None => ProofExpr::Unit,
        Some(last) => {
            let mut folded = last;
            while let Some(previous) = expressions.pop() {
                folded = ProofExpr::Begin(Box::new(previous), Box::new(folded));
            }
            folded
        }
    }
}

pub fn encode_typed_proof_core_run(
    typed: &TypedExpr,
) -> Result<ProofCoreManifest, FullCorrespondenceError> {
    let expression = typed_to_proof_expr(typed, &[])?;
    let result = proof_type(&typed.ty)?;
    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: expression,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    let run = run_proof_core(initial.clone())?;
    Ok(encode_proof_core_run(&initial, result, &run)?)
}

pub fn emit_typed_proof_core_source(
    base: &str,
    typed: &TypedExpr,
) -> Result<String, FullCorrespondenceError> {
    let manifest = encode_typed_proof_core_run(typed)?;
    Ok(emit_proof_core_proof(base, &manifest))
}

pub fn check_typed_proof_core_source(
    base: &str,
    typed: &TypedExpr,
    theorem: &str,
    proof: &str,
) -> Result<ProofCoreManifest, FullCorrespondenceError> {
    if theorem != PROOF_CORE_THEOREM {
        return Err(FullCorrespondenceError::TheoremMismatch);
    }
    let expression = typed_to_proof_expr(typed, &[])?;
    let result = proof_type(&typed.ty)?;
    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: expression,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    let run = run_proof_core(initial.clone())?;
    Ok(check_proof_core_source(
        &initial, result, &run, base, theorem, proof,
    )?)
}

pub const MODULE_CORRESPONDENCE_THEOREM: &str = "tipoModuleRunCorrespondenceSafety";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ModuleCorrespondenceManifest {
    pub module_certificate_digest: [u8; 32],
    pub source_digest: [u8; 32],
    pub theorem_name: String,
    pub evidence_count: usize,
    pub body_evidence: bool,
}

fn nat(value: u64) -> String {
    if value == 0 {
        "zero".into()
    } else {
        format!("(suc {})", nat(value - 1))
    }
}

fn render_list(items: &[String]) -> String {
    match items.split_first() {
        None => "nil".into(),
        Some((head, [])) => format!("(cons {head} nil)"),
        Some((head, tail)) => format!("(cons {head} {})", render_list(tail)),
    }
}

fn render_nat_list(items: &[u8]) -> String {
    render_list(
        &items
            .iter()
            .map(|item| nat(*item as u64))
            .collect::<Vec<_>>(),
    )
}

fn render_slot(slot: &ProofSlot) -> String {
    match slot {
        ProofSlot::Unit => "ts-unit".into(),
        ProofSlot::Bool(value) => {
            format!("(ts-bool {})", if *value { "b-true" } else { "b-false" })
        }
        ProofSlot::Int(value) => format!("(ts-int {})", nat(*value)),
        ProofSlot::Owned(resource) => format!("(ts-owned {})", nat(resource.0)),
        ProofSlot::BorrowedOwner(resource) => {
            format!("(ts-borrowed-owner {})", nat(resource.0))
        }
        ProofSlot::Moved(resource) => format!("(ts-moved {})", nat(resource.0)),
        ProofSlot::Deleted(resource) => format!("(ts-deleted {})", nat(resource.0)),
        ProofSlot::Borrowed { resource, loan } => {
            format!("(ts-borrowed {} {})", nat(resource.0), nat(loan.0))
        }
    }
}

fn render_ctx(ctx: &[ProofSlot]) -> String {
    render_list(&ctx.iter().map(render_slot).collect::<Vec<_>>())
}

fn value_to_proof(value: &crate::eval::Value) -> Result<ProofValue, FullCorrespondenceError> {
    match value {
        crate::eval::Value::Unit => Ok(ProofValue::Unit),
        crate::eval::Value::Bool(value) => Ok(ProofValue::Bool(*value)),
        crate::eval::Value::Int(value) if *value >= 0 => Ok(ProofValue::Int(*value as u64)),
        crate::eval::Value::Int(value) => Err(FullCorrespondenceError::UnsupportedExpression(
            format!("negative integer {value} is outside the Nat proof fragment"),
        )),
        crate::eval::Value::Handle(resource) => Ok(ProofValue::Handle(*resource)),
        crate::eval::Value::Borrow { .. } | crate::eval::Value::Function { .. } => {
            Err(FullCorrespondenceError::UnsupportedExpression(
                "borrow and function values are outside proof-core".into(),
            ))
        }
    }
}

fn literal_anlt(literal: &ContractExpr) -> Result<String, FullCorrespondenceError> {
    match literal {
        ContractExpr::Unit => Ok("tv-unit".into()),
        ContractExpr::Bool(value) => Ok(format!(
            "(tv-bool {})",
            if *value { "b-true" } else { "b-false" }
        )),
        ContractExpr::Int(value) if *value >= 0 => Ok(format!("(tv-int {})", nat(*value as u64))),
        ContractExpr::Int(value) => Err(FullCorrespondenceError::UnsupportedExpression(format!(
            "negative contract integer {value} is outside the Nat proof fragment"
        ))),
        other => Err(FullCorrespondenceError::UnsupportedExpression(format!(
            "contract literal {other:?} is unsupported"
        ))),
    }
}

fn value_matches_literal(value: &crate::eval::Value, literal: &ContractExpr) -> bool {
    match (value, literal) {
        (crate::eval::Value::Unit, ContractExpr::Unit) => true,
        (crate::eval::Value::Bool(left), ContractExpr::Bool(right)) => left == right,
        (crate::eval::Value::Int(left), ContractExpr::Int(right)) => left == right,
        _ => false,
    }
}

fn render_contract(contract: &Contract) -> Result<String, FullCorrespondenceError> {
    let pre = match &contract.require {
        ContractExpr::Bool(true) => "(λ argument. NatEq zero zero)".to_string(),
        ContractExpr::Eq(left, right) => {
            let literal = match (left.as_ref(), right.as_ref()) {
                (ContractExpr::Var(_), literal) | (literal, ContractExpr::Var(_)) => literal,
                _ => {
                    return Err(FullCorrespondenceError::UnsupportedExpression(
                        "require equality must compare the parameter with a literal".into(),
                    ))
                }
            };
            format!(
                "(λ argument. Id TValue argument {})",
                literal_anlt(literal)?
            )
        }
        other => {
            return Err(FullCorrespondenceError::UnsupportedExpression(format!(
                "contract require {other:?} is unsupported"
            )))
        }
    };
    let post = match &contract.ensure {
        ContractExpr::Bool(true) => "(λ argument result. NatEq zero zero)".to_string(),
        ContractExpr::Eq(left, right) => match (left.as_ref(), right.as_ref()) {
            (ContractExpr::Result, ContractExpr::Var(_)) => {
                "(λ argument result. Id TValue result argument)".to_string()
            }
            (ContractExpr::Result, literal) => format!(
                "(λ argument result. Id TValue result {})",
                literal_anlt(literal)?
            ),
            _ => {
                return Err(FullCorrespondenceError::UnsupportedExpression(
                    "ensure equality must compare result with the parameter or a literal".into(),
                ))
            }
        },
        other => {
            return Err(FullCorrespondenceError::UnsupportedExpression(format!(
                "contract ensure {other:?} is unsupported"
            )))
        }
    };
    Ok(format!("(mk-function-contract {pre} {post})"))
}

fn pre_proof(
    contract: &Contract,
    witness: &crate::eval::Value,
) -> Result<String, FullCorrespondenceError> {
    match &contract.require {
        ContractExpr::Bool(true) => Ok("eq-refl".into()),
        ContractExpr::Eq(left, right) => {
            let literal = match (left.as_ref(), right.as_ref()) {
                (ContractExpr::Var(_), literal) | (literal, ContractExpr::Var(_)) => literal,
                _ => {
                    return Err(FullCorrespondenceError::UnsupportedExpression(
                        "require equality must compare the parameter with a literal".into(),
                    ))
                }
            };
            if value_matches_literal(witness, literal) {
                Ok("Prim.refl".into())
            } else {
                Err(FullCorrespondenceError::InvalidRun(
                    "require proof does not match the witness".into(),
                ))
            }
        }
        other => Err(FullCorrespondenceError::UnsupportedExpression(format!(
            "contract require {other:?} is unsupported"
        ))),
    }
}

fn post_proof(
    contract: &Contract,
    witness: &crate::eval::Value,
    result: &crate::eval::Value,
) -> Result<String, FullCorrespondenceError> {
    match &contract.ensure {
        ContractExpr::Bool(true) => Ok("eq-refl".into()),
        ContractExpr::Eq(left, right) => match (left.as_ref(), right.as_ref()) {
            (ContractExpr::Result, ContractExpr::Var(_)) if result == witness => {
                Ok("Prim.refl".into())
            }
            (ContractExpr::Result, literal) if value_matches_literal(result, literal) => {
                Ok("Prim.refl".into())
            }
            _ => Err(FullCorrespondenceError::InvalidRun(
                "ensure proof does not match the call result".into(),
            )),
        },
        other => Err(FullCorrespondenceError::UnsupportedExpression(format!(
            "contract ensure {other:?} is unsupported"
        ))),
    }
}

fn module_certificate_digest(certificate: &ModuleCertificate) -> [u8; 32] {
    let bytes = serde_json::to_vec(certificate).expect("module certificate must serialize");
    let mut hasher = Sha256::new();
    hasher.update(b"tipo-module-certificate-v1\0");
    hasher.update(bytes);
    hasher.finalize().into()
}

fn emit_closed_evidence(prefix: &str, manifest: &ProofCoreManifest) -> (String, String, String) {
    let definitions = format!(
        r#"abbrev {prefix}Expr : TExpr
{prefix}Expr = {expression}

abbrev {prefix}Result : TType
{prefix}Result = {result}

abbrev {prefix}Events : List BEvent
{prefix}Events = {events}

abbrev {prefix}Value : TValue
{prefix}Value = {value}

abbrev {prefix}FinalState : BState
{prefix}FinalState = {final_state}

abbrev {prefix}Initial : TConfig
{prefix}Initial = tc-eval nil {prefix}Expr bInitial nil

abbrev {prefix}Final : TConfig
{prefix}Final = tc-done nil {prefix}Value {prefix}FinalState nil

{prefix}Typing :
  TConfigHasType {prefix}Initial {prefix}Result
unfolding tSetAt tBindings
{prefix}Typing = {typing}

{prefix}Steps :
  TSteps {prefix}Initial {prefix}Events {prefix}Final
unfolding append tSetAt removeLoanId removeLoanIdCons eqDec eqDecSuc
{prefix}Steps = {steps}

{prefix}ClosedSafe :
  BorrowTraceSafeFrom bInitial {prefix}Events {prefix}FinalState ×
    NoActiveLoans {prefix}FinalState.active
{prefix}ClosedSafe =
  tClosedRunSafe {prefix}Typing {prefix}Steps

{prefix}Commitment : ProofCoreCommitment
{prefix}Commitment =
  mk-proof-core-commitment {prefix}Expr {prefix}Result {prefix}Events
    {prefix}Value {prefix}FinalState

{prefix}Safety :
  CommittedProofCoreSafety {prefix}Commitment {prefix}Expr {prefix}Result
    {prefix}Events {prefix}Value {prefix}FinalState
unfolding {prefix}Commitment
{prefix}Safety =
  committed-proof-core-safe Prim.refl {prefix}Typing {prefix}Steps {prefix}ClosedSafe
"#,
        prefix = prefix,
        expression = manifest.expression,
        result = manifest.result,
        events = manifest.events,
        value = manifest.value,
        final_state = manifest.final_state,
        typing = manifest.typing,
        steps = manifest.steps,
    );
    let evidence_type = format!(
        "CommittedProofCoreSafety {prefix}Commitment {prefix}Expr {prefix}Result {prefix}Events {prefix}Value {prefix}FinalState"
    );
    (definitions, evidence_type, format!("{prefix}Safety"))
}

struct FunctionWitnessInput<'a> {
    prefix: &'a str,
    body: &'a ProofExpr,
    argument_type: ProofType,
    result_type: ProofType,
    argument: &'a ProofValue,
    run: &'a crate::proof_core::ProofRun,
    contract: &'a Contract,
    contract_name: &'a str,
    witness: &'a crate::eval::Value,
    result: &'a crate::eval::Value,
}

fn emit_function_witness(
    input: FunctionWitnessInput<'_>,
) -> Result<(String, String, String), FullCorrespondenceError> {
    let FunctionWitnessInput {
        prefix,
        body,
        argument_type,
        result_type,
        argument,
        run,
        contract,
        contract_name,
        witness,
        result,
    } = input;
    let ProofConfig::Done {
        ctx, value, state, ..
    } = &run.config
    else {
        return Err(FullCorrespondenceError::InvalidRun(
            "function witness run did not terminate".into(),
        ));
    };
    let (binding, slot, ctx_consistent) = match argument {
        ProofValue::Unit => (ProofBinding::Unit, ProofSlot::Unit, "tctx-unit tctx-nil"),
        ProofValue::Bool(value) => (
            ProofBinding::Bool,
            ProofSlot::Bool(*value),
            "tctx-bool tctx-nil",
        ),
        _ => {
            return Err(FullCorrespondenceError::UnsupportedExpression(
                "only Bool/Unit witnesses are supported".into(),
            ))
        }
    };
    let typing = config_typing_proof(
        &ProofConfig::Eval {
            ctx: vec![slot.clone()],
            expr: body.clone(),
            state: ProofState::initial(),
            kont: Vec::new(),
        },
        result_type,
    )?;
    let steps = steps_proof(run, 0)?;
    let let_binding = let_binding_proof(argument_type)?;
    let value_slot = value_slot_proof(argument, binding, &slot)?;
    let events = render_events(&run.events)?;
    let value_rendered = render_value(value);
    let final_state = render_state(state);
    let ctx_rendered = render_ctx(ctx);
    let argument_rendered = render_value(argument);
    let body_rendered = render_expr(body);
    let argument_type_rendered = render_type(argument_type);
    let result_type_rendered = render_type(result_type);
    let binding_rendered = match binding {
        ProofBinding::Bool => "tb-bool",
        ProofBinding::Unit => "tb-unit",
        _ => unreachable!(),
    };
    let run_type = format!(
        "FunctionRun {body_rendered} {argument_type_rendered} {result_type_rendered} {binding_rendered} {argument_rendered} bInitial {events} {value_rendered} {final_state} {ctx_rendered}"
    );
    let definitions = format!(
        r#"{prefix}Run : {run_type}
unfolding append tSetAt removeLoanId removeLoanIdCons eqDec eqDecSuc tBindings tsBinding tbType
{prefix}Run =
  function-run ({typing}) {let_binding} {value_slot} ({ctx_consistent}) ({steps})

{prefix}Safe :
  FunctionRunSafe {body_rendered} {argument_type_rendered} {result_type_rendered}
    {binding_rendered} {argument_rendered} bInitial {events} {value_rendered} {final_state}
{prefix}Safe =
  functionRunSafety {prefix}Run tInitialWellFormed no-active-loans-nil

{prefix}ContractSafe :
  ContractSemanticSafety {body_rendered} {argument_type_rendered} {result_type_rendered}
    {binding_rendered} {contract_name} {argument_rendered} bInitial {events}
    {value_rendered} {final_state}
unfolding contractPre contractPost
{prefix}ContractSafe =
  contract-semantic-safe {prefix}Safe ({pre}) ({post})
"#,
        prefix = prefix,
        run_type = run_type,
        typing = typing,
        let_binding = let_binding,
        value_slot = value_slot,
        ctx_consistent = ctx_consistent,
        steps = steps,
        body_rendered = body_rendered,
        argument_type_rendered = argument_type_rendered,
        result_type_rendered = result_type_rendered,
        binding_rendered = binding_rendered,
        argument_rendered = argument_rendered,
        events = events,
        value_rendered = value_rendered,
        final_state = final_state,
        contract_name = contract_name,
        pre = pre_proof(contract, witness)?,
        post = post_proof(contract, witness, result)?,
    );
    let evidence_type = format!(
        "ContractSemanticSafety {body_rendered} {argument_type_rendered} {result_type_rendered} {binding_rendered} {contract_name} {argument_rendered} bInitial {events} {value_rendered} {final_state}"
    );
    Ok((definitions, evidence_type, format!("{prefix}ContractSafe")))
}

fn build_module_correspondence(
    base: &str,
    module: &crate::ast::Module,
    env: &crate::Env,
    contract: &ModuleContract,
    certificate: &ModuleCertificate,
) -> Result<(String, ModuleCorrespondenceManifest), FullCorrespondenceError> {
    let correct = check_module_certificate(module, env, contract, certificate)?;
    let certificate_digest = module_certificate_digest(certificate);
    let mut definitions = String::new();
    let mut evidence_types = vec!["List Nat".to_string()];
    let mut evidence_proofs = vec![render_nat_list(&certificate_digest)];

    for (index, declaration) in correct.typed.declarations.iter().enumerate() {
        let attached = &contract.declarations[index].contract;
        match &declaration.ty {
            Type::Arrow { params, result } => {
                if params.len() != 1 {
                    return Err(FullCorrespondenceError::UnsupportedType(
                        declaration.ty.clone(),
                    ));
                }
                let TypedExprKind::Lambda { param, body } = &declaration.value.kind else {
                    return Err(FullCorrespondenceError::UnsupportedExpression(
                        "arrow declaration is not a lambda".into(),
                    ));
                };
                let body = typed_to_proof_expr(body, &[*param])?;
                let argument_type = proof_type(&params[0])?;
                let result_type = proof_type(result)?;
                let contract_term = render_contract(attached)?;
                let declaration_name = format!("tipoFullModuleDecl{index}");
                let contract_name = format!("tipoFullModuleContract{index}");
                definitions.push_str(&format!(
                    "abbrev {declaration_name} : ModuleDeclaration\n{declaration_name} = record {{ declarationId = {}; argumentType = {}; resultType = {}; body = {}; parameterBinding = {} }}\n\nabbrev {contract_name} : FunctionContract TValue TValue\n{contract_name} = {contract_term}\n\n",
                    nat(index as u64),
                    render_type(argument_type),
                    render_type(result_type),
                    render_top_expr(&body),
                    match argument_type {
                        ProofType::Bool => "tb-bool",
                        ProofType::Unit => "tb-unit",
                        _ => return Err(FullCorrespondenceError::UnsupportedExpression(
                            "only Bool/Unit parameters are supported".into(),
                        )),
                    }
                ));
                let calls = &correct.contract_report.declarations[index].calls;
                if calls.is_empty() {
                    return Err(FullCorrespondenceError::InvalidRun(
                        "quantified declaration has no witness evidence".into(),
                    ));
                }
                for (witness_index, evidence) in calls.iter().enumerate() {
                    let argument = value_to_proof(&evidence.witness)?;
                    let slot = match &argument {
                        ProofValue::Bool(value) => ProofSlot::Bool(*value),
                        ProofValue::Unit => ProofSlot::Unit,
                        _ => {
                            return Err(FullCorrespondenceError::UnsupportedExpression(
                                "only Bool/Unit witnesses are supported".into(),
                            ))
                        }
                    };
                    let initial = ProofConfig::Eval {
                        ctx: vec![slot],
                        expr: body.clone(),
                        state: ProofState::initial(),
                        kont: Vec::new(),
                    };
                    let run = run_proof_core(initial)?;
                    let result_value =
                        evidence.call.result.as_ref().map_err(|error| {
                            FullCorrespondenceError::InvalidRun(error.to_string())
                        })?;
                    let (block, evidence_type, proof_name) =
                        emit_function_witness(FunctionWitnessInput {
                            prefix: &format!("tipoFullModuleDecl{index}Witness{witness_index}"),
                            body: &body,
                            argument_type,
                            result_type,
                            argument: &argument,
                            run: &run,
                            contract: attached,
                            contract_name: &contract_name,
                            witness: &evidence.witness,
                            result: result_value,
                        })?;
                    definitions.push_str(&block);
                    definitions.push('\n');
                    evidence_types.push(evidence_type);
                    evidence_proofs.push(proof_name);
                }
            }
            _ => {
                let expression = typed_to_proof_expr(&declaration.value, &[])?;
                let result_type = proof_type(&declaration.ty)?;
                let initial = ProofConfig::Eval {
                    ctx: Vec::new(),
                    expr: expression,
                    state: ProofState::initial(),
                    kont: Vec::new(),
                };
                let run = run_proof_core(initial.clone())?;
                let manifest = encode_proof_core_run(&initial, result_type, &run)?;
                let (block, evidence_type, proof_name) =
                    emit_closed_evidence(&format!("tipoFullModuleDecl{index}"), &manifest);
                definitions.push_str(&block);
                definitions.push('\n');
                evidence_types.push(evidence_type);
                evidence_proofs.push(proof_name);
            }
        }
    }

    let mut body_evidence = false;
    if let (Ok(expression), Ok(result_type)) = (
        typed_to_proof_expr(&correct.typed.body, &[]),
        proof_type(&correct.typed.body.ty),
    ) {
        let initial = ProofConfig::Eval {
            ctx: Vec::new(),
            expr: expression,
            state: ProofState::initial(),
            kont: Vec::new(),
        };
        let run = run_proof_core(initial.clone())?;
        let manifest = encode_proof_core_run(&initial, result_type, &run)?;
        let (block, evidence_type, proof_name) =
            emit_closed_evidence("tipoFullModuleBody", &manifest);
        definitions.push_str(&block);
        definitions.push('\n');
        evidence_types.push(evidence_type);
        evidence_proofs.push(proof_name);
        body_evidence = true;
    }

    let theorem_type = evidence_types.join(" × ");
    let theorem_proof = format!("({})", evidence_proofs.join(", "));
    let source = format!(
        "{base}\n-- M2.18 canonical module artifact correspondence.\n{definitions}\n{theorem} :\n  {theorem_type}\n{theorem} =\n  {theorem_proof}\n",
        base = base,
        definitions = definitions,
        theorem = MODULE_CORRESPONDENCE_THEOREM,
        theorem_type = theorem_type,
        theorem_proof = theorem_proof,
    );
    let manifest = ModuleCorrespondenceManifest {
        module_certificate_digest: certificate_digest,
        source_digest: crate::correspondence::correspondence_source_digest(&source),
        theorem_name: MODULE_CORRESPONDENCE_THEOREM.into(),
        evidence_count: evidence_types.len() - 1,
        body_evidence,
    };
    Ok((source, manifest))
}

pub fn emit_module_correspondence_source(
    base: &str,
    module: &crate::ast::Module,
    env: &crate::Env,
    contract: &ModuleContract,
    certificate: &ModuleCertificate,
) -> Result<String, FullCorrespondenceError> {
    build_module_correspondence(base, module, env, contract, certificate).map(|(source, _)| source)
}

pub fn check_module_correspondence_source(
    base: &str,
    module: &crate::ast::Module,
    env: &crate::Env,
    contract: &ModuleContract,
    certificate: &ModuleCertificate,
    theorem: &str,
    proof: &str,
) -> Result<ModuleCorrespondenceManifest, FullCorrespondenceError> {
    if theorem != MODULE_CORRESPONDENCE_THEOREM {
        return Err(FullCorrespondenceError::TheoremMismatch);
    }
    let (expected, manifest) =
        build_module_correspondence(base, module, env, contract, certificate)?;
    if proof != expected {
        return Err(FullCorrespondenceError::ProofSourceMismatch);
    }
    Ok(manifest)
}
