use std::collections::HashMap;
use std::fmt;

use tipo_syntax::Span;

use crate::ownership::{
    CleanupAction, CleanupNode, CleanupReason, OwnedDecl, OwnedExpr, OwnedExprKind, OwnedProgram,
    OwnedStmt,
};
use crate::resolve::BindingId;
use crate::typecheck::{Ownership, Type, TypedExpr, TypedExprKind, TypedModule};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CleanupKey {
    pub start: usize,
    pub end: usize,
    pub reason: CleanupReason,
    pub binding: Option<BindingId>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoverageError {
    StructureMismatch(String),
    Missing(CleanupKey),
    Duplicate(CleanupKey),
    Unexpected(CleanupKey),
}

impl fmt::Display for CoverageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CoverageError::StructureMismatch(message) => write!(f, "structure mismatch: {message}"),
            CoverageError::Missing(key) => write!(f, "missing cleanup obligation: {key:?}"),
            CoverageError::Duplicate(key) => write!(f, "duplicate cleanup obligation: {key:?}"),
            CoverageError::Unexpected(key) => write!(f, "unexpected cleanup node: {key:?}"),
        }
    }
}

impl std::error::Error for CoverageError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoverageReport {
    pub obligations: usize,
    pub cleanups: usize,
}

fn key(span: Span, reason: CleanupReason, binding: Option<BindingId>) -> CleanupKey {
    CleanupKey {
        start: span.start,
        end: span.end,
        reason,
        binding,
    }
}

fn node_key(node: &CleanupNode) -> Result<CleanupKey, CoverageError> {
    let binding = match (&node.reason, &node.action) {
        (
            CleanupReason::LetScope | CleanupReason::Parameter,
            CleanupAction::DropBinding {
                binding,
                keep_result: true,
            },
        ) => Some(*binding),
        (CleanupReason::ModuleGlobal, CleanupAction::DropGlobal { binding }) => Some(*binding),
        (
            CleanupReason::Temporary
            | CleanupReason::BeginTail
            | CleanupReason::Condition
            | CleanupReason::ArgumentCalleeError
            | CleanupReason::ArgumentNonCallable,
            CleanupAction::DiscardResult,
        ) => None,
        (CleanupReason::BorrowEnd, CleanupAction::EndBorrow) => None,
        _ => {
            return Err(CoverageError::StructureMismatch(format!(
                "cleanup action does not match reason at {}..{}",
                node.span.start, node.span.end
            )))
        }
    };
    Ok(key(node.span, node.reason, binding))
}

fn push_obligation(
    out: &mut Vec<CleanupKey>,
    span: Span,
    reason: CleanupReason,
    binding: Option<BindingId>,
) {
    out.push(key(span, reason, binding));
}

fn obligations(expr: &TypedExpr, out: &mut Vec<CleanupKey>) {
    match &expr.kind {
        TypedExprKind::Int(_)
        | TypedExprKind::Bool(_)
        | TypedExprKind::Unit
        | TypedExprKind::NewHandle
        | TypedExprKind::Var(_)
        | TypedExprKind::Move(_)
        | TypedExprKind::Delete(_)
        | TypedExprKind::Read(_) => {}
        TypedExprKind::Lambda { param, body } => {
            if let Type::Arrow { params, .. } = &expr.ty {
                if params.first() == Some(&Type::Handle) {
                    push_obligation(out, body.span, CleanupReason::Parameter, Some(*param));
                }
            }
            obligations(body, out);
        }
        TypedExprKind::Apply { func, arg } => {
            if arg.ownership == Ownership::Owned {
                push_obligation(out, arg.span, CleanupReason::ArgumentCalleeError, None);
                push_obligation(out, arg.span, CleanupReason::ArgumentNonCallable, None);
            }
            obligations(func, out);
            obligations(arg, out);
        }
        TypedExprKind::Let {
            binder,
            value,
            body,
        } => {
            if value.ownership == Ownership::Owned {
                push_obligation(out, value.span, CleanupReason::LetScope, Some(*binder));
            }
            obligations(value, out);
            obligations(body, out);
        }
        TypedExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => {
            if cond.ownership == Ownership::Owned {
                push_obligation(out, cond.span, CleanupReason::Condition, None);
            }
            obligations(cond, out);
            obligations(then_expr, out);
            obligations(else_expr, out);
        }
        TypedExprKind::Begin(exprs) => {
            for (index, expr) in exprs.iter().enumerate() {
                if expr.ownership == Ownership::Owned {
                    let reason = if index + 1 == exprs.len() {
                        CleanupReason::BeginTail
                    } else {
                        CleanupReason::Temporary
                    };
                    push_obligation(out, expr.span, reason, None);
                }
                obligations(expr, out);
            }
        }
        TypedExprKind::WithBorrow { body, .. } => {
            push_obligation(out, expr.span, CleanupReason::BorrowEnd, None);
            obligations(body, out);
        }
    }
}

fn cleanups(expr: &OwnedExpr, out: &mut Vec<CleanupKey>) -> Result<(), CoverageError> {
    match &expr.kind {
        OwnedExprKind::Int(_)
        | OwnedExprKind::Bool(_)
        | OwnedExprKind::Unit
        | OwnedExprKind::NewHandle
        | OwnedExprKind::Var(_)
        | OwnedExprKind::Move(_)
        | OwnedExprKind::Delete(_)
        | OwnedExprKind::Read(_) => {}
        OwnedExprKind::Lambda {
            body,
            return_cleanup,
            ..
        } => {
            collect_plan(return_cleanup, out)?;
            cleanups(body, out)?;
        }
        OwnedExprKind::Apply {
            func,
            arg,
            on_callee_error,
            on_non_callable,
            ..
        } => {
            collect_plan(on_callee_error, out)?;
            collect_plan(on_non_callable, out)?;
            cleanups(func, out)?;
            cleanups(arg, out)?;
        }
        OwnedExprKind::Let {
            value,
            body,
            cleanup,
            ..
        } => {
            collect_plan(cleanup, out)?;
            cleanups(value, out)?;
            cleanups(body, out)?;
        }
        OwnedExprKind::If {
            cond,
            then_expr,
            else_expr,
            bad_cond_cleanup,
            ..
        } => {
            collect_plan(bad_cond_cleanup, out)?;
            cleanups(cond, out)?;
            cleanups(then_expr, out)?;
            cleanups(else_expr, out)?;
        }
        OwnedExprKind::Begin {
            steps,
            tail,
            error_tail_cleanup,
            ..
        } => {
            collect_plan(error_tail_cleanup, out)?;
            for step in steps {
                match step {
                    OwnedStmt::Eval(expr) => cleanups(expr, out)?,
                    OwnedStmt::Cleanup(plan) => collect_plan(plan, out)?,
                }
            }
            cleanups(tail, out)?;
        }
        OwnedExprKind::WithBorrow { body, cleanup, .. } => {
            collect_plan(cleanup, out)?;
            cleanups(body, out)?;
        }
    }
    Ok(())
}

fn collect_plan(plan: &[CleanupNode], out: &mut Vec<CleanupKey>) -> Result<(), CoverageError> {
    for node in plan {
        out.push(node_key(node)?);
    }
    Ok(())
}

fn structure(typed: &TypedExpr, ir: &OwnedExpr) -> Result<(), CoverageError> {
    if typed.span != ir.span {
        return Err(CoverageError::StructureMismatch(format!(
            "span {:?} != {:?}",
            typed.span, ir.span
        )));
    }
    match (&typed.kind, &ir.kind) {
        (TypedExprKind::Int(a), OwnedExprKind::Int(b)) if a == b => Ok(()),
        (TypedExprKind::Bool(a), OwnedExprKind::Bool(b)) if a == b => Ok(()),
        (TypedExprKind::Unit, OwnedExprKind::Unit) => Ok(()),
        (TypedExprKind::NewHandle, OwnedExprKind::NewHandle) => Ok(()),
        (TypedExprKind::Var(a), OwnedExprKind::Var(b)) if a == b => Ok(()),
        (
            TypedExprKind::Lambda { param: a, body: ab },
            OwnedExprKind::Lambda {
                param: b, body: bb, ..
            },
        ) if a == b => structure(ab, bb),
        (
            TypedExprKind::Apply { func: af, arg: aa },
            OwnedExprKind::Apply {
                func: bf, arg: ba, ..
            },
        ) => {
            structure(af, bf)?;
            structure(aa, ba)
        }
        (
            TypedExprKind::Let {
                binder: ab,
                value: av,
                body: aby,
            },
            OwnedExprKind::Let {
                binder: bb,
                value: bv,
                body: bby,
                ..
            },
        ) if ab == bb => {
            structure(av, bv)?;
            structure(aby, bby)
        }
        (
            TypedExprKind::If {
                cond: ac,
                then_expr: at,
                else_expr: ae,
            },
            OwnedExprKind::If {
                cond: bc,
                then_expr: bt,
                else_expr: be,
                ..
            },
        ) => {
            structure(ac, bc)?;
            structure(at, bt)?;
            structure(ae, be)
        }
        (TypedExprKind::Begin(a), OwnedExprKind::Begin { steps, tail, .. }) => {
            let mut step_index = 0;
            for (index, expr) in a.iter().enumerate() {
                if index + 1 == a.len() {
                    structure(expr, tail)?;
                } else {
                    let OwnedStmt::Eval(ir_expr) = steps.get(step_index).ok_or_else(|| {
                        CoverageError::StructureMismatch("missing begin step".into())
                    })?
                    else {
                        return Err(CoverageError::StructureMismatch(
                            "expected begin eval".into(),
                        ));
                    };
                    structure(expr, ir_expr)?;
                    step_index += 1;
                    if expr.ownership == Ownership::Owned {
                        if !matches!(steps.get(step_index), Some(OwnedStmt::Cleanup(_))) {
                            return Err(CoverageError::StructureMismatch(
                                "missing begin cleanup".into(),
                            ));
                        }
                        step_index += 1;
                    }
                }
            }
            if step_index != steps.len() {
                return Err(CoverageError::StructureMismatch(
                    "unexpected begin step".into(),
                ));
            }
            Ok(())
        }
        (TypedExprKind::Move(a), OwnedExprKind::Move(b)) if a == b => Ok(()),
        (TypedExprKind::Delete(a), OwnedExprKind::Delete(b)) if a == b => Ok(()),
        (
            TypedExprKind::WithBorrow {
                owner: ao,
                borrower: ab,
                body: aby,
            },
            OwnedExprKind::WithBorrow {
                owner: bo,
                borrower: bb,
                body: bby,
                ..
            },
        ) if ao == bo && ab == bb => structure(aby, bby),
        (TypedExprKind::Read(a), OwnedExprKind::Read(b)) if a == b => Ok(()),
        _ => Err(CoverageError::StructureMismatch(format!(
            "node shape mismatch at {:?}",
            typed.span
        ))),
    }
}

fn compare(
    expected: Vec<CleanupKey>,
    actual: Vec<CleanupKey>,
) -> Result<CoverageReport, CoverageError> {
    let mut expected_counts: HashMap<CleanupKey, usize> = HashMap::new();
    let mut actual_counts: HashMap<CleanupKey, usize> = HashMap::new();
    for key in expected {
        *expected_counts.entry(key).or_default() += 1;
    }
    for key in actual {
        *actual_counts.entry(key).or_default() += 1;
    }
    for (key, count) in &expected_counts {
        match actual_counts.get(key) {
            None => return Err(CoverageError::Missing(key.clone())),
            Some(actual) if actual < count => return Err(CoverageError::Missing(key.clone())),
            Some(actual) if actual > count => return Err(CoverageError::Duplicate(key.clone())),
            _ => {}
        }
    }
    for key in actual_counts.keys() {
        if !expected_counts.contains_key(key) {
            return Err(CoverageError::Unexpected(key.clone()));
        }
    }
    Ok(CoverageReport {
        obligations: expected_counts.values().sum(),
        cleanups: actual_counts.values().sum(),
    })
}

pub fn check_coverage_expr(
    typed: &TypedExpr,
    ir: &OwnedExpr,
) -> Result<CoverageReport, CoverageError> {
    structure(typed, ir)?;
    let mut expected = Vec::new();
    obligations(typed, &mut expected);
    let mut actual = Vec::new();
    cleanups(ir, &mut actual)?;
    compare(expected, actual)
}

fn structure_decl(
    typed: &crate::typecheck::TypedModuleDecl,
    ir: &OwnedDecl,
) -> Result<(), CoverageError> {
    if typed.binder != ir.binder || ir.ty != Some(typed.ty.clone()) {
        return Err(CoverageError::StructureMismatch(
            "declaration metadata mismatch".into(),
        ));
    }
    structure(&typed.value, &ir.value)
}

pub fn check_coverage_module(
    typed: &TypedModule,
    ir: &OwnedProgram,
) -> Result<CoverageReport, CoverageError> {
    if typed.declarations.len() != ir.declarations.len() {
        return Err(CoverageError::StructureMismatch(
            "declaration count mismatch".into(),
        ));
    }
    let mut expected = Vec::new();
    for (typed, ir) in typed.declarations.iter().zip(&ir.declarations) {
        structure_decl(typed, ir)?;
        if typed.ty == Type::Handle {
            push_obligation(
                &mut expected,
                typed.value.span,
                CleanupReason::ModuleGlobal,
                Some(typed.binder),
            );
        }
        obligations(&typed.value, &mut expected);
    }
    structure(&typed.body, &ir.body)?;
    obligations(&typed.body, &mut expected);
    let mut actual = Vec::new();
    for decl in &ir.declarations {
        cleanups(&decl.value, &mut actual)?;
    }
    cleanups(&ir.body, &mut actual)?;
    collect_plan(&ir.exit_cleanup, &mut actual)?;
    compare(expected, actual)
}
