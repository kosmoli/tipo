use std::fmt;

use crate::proof_core::{
    run as run_proof_core, ProofConfig, ProofExpr, ProofState, ProofStepError, ProofType,
};
use crate::proof_core_correspondence::{
    check_proof_core_source, emit_proof_core_proof, encode_proof_core_run, ProofCoreError,
    ProofCoreManifest, PROOF_CORE_THEOREM,
};
use crate::resolve::BindingId;
use crate::typecheck::{Type, TypedExpr, TypedExprKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FullCorrespondenceError {
    UnsupportedExpression(String),
    UnboundGlobal(BindingId),
    UnsupportedType(Type),
    InvalidRun(String),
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
