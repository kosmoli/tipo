use tipo_syntax::Span;

use crate::ownership::{
    CleanupAction, CleanupNode, CleanupReason, OwnedDecl, OwnedExpr, OwnedExprKind, OwnedProgram,
    OwnedStmt,
};
use crate::resolve::{BindingId, ResolvedExpr, ResolvedExprKind, ResolvedModule};
use crate::typecheck::{type_from_expr, Ownership, Type, TypedExpr, TypedExprKind, TypedModule};

#[derive(Clone, Copy)]
enum Core<'a> {
    Typed(&'a TypedExpr),
    Resolved(&'a ResolvedExpr),
}

enum CoreKind<'a> {
    Int(i64),
    Bool(bool),
    Unit,
    NewHandle,
    Var(BindingId),
    Lambda {
        param: BindingId,
        body: Core<'a>,
    },
    Apply {
        func: Core<'a>,
        arg: Core<'a>,
    },
    Let {
        binder: BindingId,
        value: Core<'a>,
        body: Core<'a>,
    },
    If {
        cond: Core<'a>,
        then_expr: Core<'a>,
        else_expr: Core<'a>,
    },
    Begin(Vec<Core<'a>>),
    Move(BindingId),
    Delete(BindingId),
    WithBorrow {
        owner: BindingId,
        borrower: BindingId,
        body: Core<'a>,
    },
    Read(BindingId),
}

impl<'a> Core<'a> {
    fn span(self) -> Span {
        match self {
            Core::Typed(expr) => expr.span,
            Core::Resolved(expr) => expr.span,
        }
    }

    fn ty(self) -> Option<&'a Type> {
        match self {
            Core::Typed(expr) => Some(&expr.ty),
            Core::Resolved(_) => None,
        }
    }

    fn owns_result(self) -> bool {
        match self {
            Core::Typed(expr) => expr.ownership == Ownership::Owned,
            Core::Resolved(_) => true,
        }
    }

    fn kind(self) -> CoreKind<'a> {
        match self {
            Core::Typed(expr) => match &expr.kind {
                TypedExprKind::Int(value) => CoreKind::Int(*value),
                TypedExprKind::Bool(value) => CoreKind::Bool(*value),
                TypedExprKind::Unit => CoreKind::Unit,
                TypedExprKind::NewHandle => CoreKind::NewHandle,
                TypedExprKind::Var(id) => CoreKind::Var(*id),
                TypedExprKind::Lambda { param, body } => CoreKind::Lambda {
                    param: *param,
                    body: Core::Typed(body),
                },
                TypedExprKind::Apply { func, arg } => CoreKind::Apply {
                    func: Core::Typed(func),
                    arg: Core::Typed(arg),
                },
                TypedExprKind::Let {
                    binder,
                    value,
                    body,
                } => CoreKind::Let {
                    binder: *binder,
                    value: Core::Typed(value),
                    body: Core::Typed(body),
                },
                TypedExprKind::If {
                    cond,
                    then_expr,
                    else_expr,
                } => CoreKind::If {
                    cond: Core::Typed(cond),
                    then_expr: Core::Typed(then_expr),
                    else_expr: Core::Typed(else_expr),
                },
                TypedExprKind::Begin(exprs) => {
                    CoreKind::Begin(exprs.iter().map(Core::Typed).collect())
                }
                TypedExprKind::Move(id) => CoreKind::Move(*id),
                TypedExprKind::Delete(id) => CoreKind::Delete(*id),
                TypedExprKind::WithBorrow {
                    owner,
                    borrower,
                    body,
                } => CoreKind::WithBorrow {
                    owner: *owner,
                    borrower: *borrower,
                    body: Core::Typed(body),
                },
                TypedExprKind::Read(id) => CoreKind::Read(*id),
            },
            Core::Resolved(expr) => match &expr.kind {
                ResolvedExprKind::Int(value) => CoreKind::Int(*value),
                ResolvedExprKind::Bool(value) => CoreKind::Bool(*value),
                ResolvedExprKind::Unit => CoreKind::Unit,
                ResolvedExprKind::NewHandle => CoreKind::NewHandle,
                ResolvedExprKind::Var(id) => CoreKind::Var(*id),
                ResolvedExprKind::Lambda { param, body } => CoreKind::Lambda {
                    param: *param,
                    body: Core::Resolved(body),
                },
                ResolvedExprKind::Apply { func, arg } => CoreKind::Apply {
                    func: Core::Resolved(func),
                    arg: Core::Resolved(arg),
                },
                ResolvedExprKind::Let {
                    binder,
                    value,
                    body,
                } => CoreKind::Let {
                    binder: *binder,
                    value: Core::Resolved(value),
                    body: Core::Resolved(body),
                },
                ResolvedExprKind::If {
                    cond,
                    then_expr,
                    else_expr,
                } => CoreKind::If {
                    cond: Core::Resolved(cond),
                    then_expr: Core::Resolved(then_expr),
                    else_expr: Core::Resolved(else_expr),
                },
                ResolvedExprKind::Begin(exprs) => {
                    CoreKind::Begin(exprs.iter().map(Core::Resolved).collect())
                }
                ResolvedExprKind::Move(id) => CoreKind::Move(*id),
                ResolvedExprKind::Delete(id) => CoreKind::Delete(*id),
                ResolvedExprKind::WithBorrow {
                    owner,
                    borrower,
                    body,
                } => CoreKind::WithBorrow {
                    owner: *owner,
                    borrower: *borrower,
                    body: Core::Resolved(body),
                },
                ResolvedExprKind::Read(id) => CoreKind::Read(*id),
            },
        }
    }
}

fn drop_binding(span: Span, reason: CleanupReason, binding: BindingId) -> CleanupNode {
    CleanupNode {
        span,
        reason,
        action: CleanupAction::DropBinding {
            binding,
            keep_result: true,
        },
    }
}

fn discard(span: Span, reason: CleanupReason) -> CleanupNode {
    CleanupNode {
        span,
        reason,
        action: CleanupAction::DiscardResult,
    }
}

fn end_borrow(span: Span) -> CleanupNode {
    CleanupNode {
        span,
        reason: CleanupReason::BorrowEnd,
        action: CleanupAction::EndBorrow,
    }
}

fn lower_core(core: Core<'_>) -> OwnedExpr {
    let span = core.span();
    let kind = match core.kind() {
        CoreKind::Int(value) => OwnedExprKind::Int(value),
        CoreKind::Bool(value) => OwnedExprKind::Bool(value),
        CoreKind::Unit => OwnedExprKind::Unit,
        CoreKind::NewHandle => OwnedExprKind::NewHandle,
        CoreKind::Var(id) => OwnedExprKind::Var(id),
        CoreKind::Lambda { param, body } => {
            let body = lower_core(body);
            let return_cleanup = match core.ty() {
                Some(Type::Arrow { params, .. }) if params.first() == Some(&Type::Handle) => {
                    vec![drop_binding(body.span, CleanupReason::Parameter, param)]
                }
                Some(_) => Vec::new(),
                None => vec![drop_binding(body.span, CleanupReason::Parameter, param)],
            };
            OwnedExprKind::Lambda {
                param,
                body: Box::new(body),
                return_cleanup,
            }
        }
        CoreKind::Apply { func, arg } => {
            let arg_owns = arg.owns_result();
            let func = lower_core(func);
            let arg = lower_core(arg);
            let (on_callee_error, on_non_callable) = if arg_owns {
                (
                    vec![discard(arg.span, CleanupReason::ArgumentCalleeError)],
                    vec![discard(arg.span, CleanupReason::ArgumentNonCallable)],
                )
            } else {
                (Vec::new(), Vec::new())
            };
            OwnedExprKind::Apply {
                func: Box::new(func),
                arg: Box::new(arg),
                on_callee_error,
                on_non_callable,
            }
        }
        CoreKind::Let {
            binder,
            value,
            body,
        } => {
            let value_owns = value.owns_result();
            let value = lower_core(value);
            let body = lower_core(body);
            let cleanup = if value_owns {
                vec![drop_binding(value.span, CleanupReason::LetScope, binder)]
            } else {
                Vec::new()
            };
            OwnedExprKind::Let {
                binder,
                value: Box::new(value),
                body: Box::new(body),
                cleanup,
            }
        }
        CoreKind::If {
            cond,
            then_expr,
            else_expr,
        } => {
            let cond_owns = cond.owns_result();
            let cond = lower_core(cond);
            let then_expr = lower_core(then_expr);
            let else_expr = lower_core(else_expr);
            let bad_cond_cleanup = if cond_owns {
                vec![discard(cond.span, CleanupReason::Condition)]
            } else {
                Vec::new()
            };
            OwnedExprKind::If {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
                bad_cond_cleanup,
            }
        }
        CoreKind::Begin(exprs) => {
            let len = exprs.len();
            let mut steps = Vec::new();
            let mut tail = None;
            for (index, core) in exprs.into_iter().enumerate() {
                let owns = core.owns_result();
                let expr = lower_core(core);
                if index + 1 == len {
                    if owns {
                        let cleanup = vec![discard(expr.span, CleanupReason::BeginTail)];
                        tail = Some((expr, cleanup));
                    } else {
                        tail = Some((expr, Vec::new()));
                    }
                } else {
                    let cleanup = if owns {
                        vec![discard(expr.span, CleanupReason::Temporary)]
                    } else {
                        Vec::new()
                    };
                    steps.push(OwnedStmt::Eval(expr));
                    if !cleanup.is_empty() {
                        steps.push(OwnedStmt::Cleanup(cleanup));
                    }
                }
            }
            let (tail, error_tail_cleanup) =
                tail.expect("begin must contain at least one expression");
            OwnedExprKind::Begin {
                steps,
                tail: Box::new(tail),
                error_tail_cleanup,
            }
        }
        CoreKind::Move(id) => OwnedExprKind::Move(id),
        CoreKind::Delete(id) => OwnedExprKind::Delete(id),
        CoreKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            let body = lower_core(body);
            OwnedExprKind::WithBorrow {
                owner,
                borrower,
                body: Box::new(body),
                cleanup: vec![end_borrow(span)],
            }
        }
        CoreKind::Read(id) => OwnedExprKind::Read(id),
    };
    OwnedExpr { span, kind }
}

pub fn lower_typed(expr: &TypedExpr) -> OwnedExpr {
    lower_core(Core::Typed(expr))
}

pub fn lower_resolved(expr: &ResolvedExpr) -> OwnedExpr {
    lower_core(Core::Resolved(expr))
}

pub fn lower_typed_module(module: &TypedModule) -> OwnedProgram {
    let declarations = module
        .declarations
        .iter()
        .map(|decl| OwnedDecl {
            binder: decl.binder,
            ty: Some(decl.ty.clone()),
            value: lower_typed(&decl.value),
        })
        .collect();
    let body = lower_typed(&module.body);
    let exit_cleanup = module
        .declarations
        .iter()
        .filter(|decl| decl.ty == Type::Handle)
        .map(|decl| CleanupNode {
            span: decl.value.span,
            reason: CleanupReason::ModuleGlobal,
            action: CleanupAction::DropGlobal {
                binding: decl.binder,
            },
        })
        .collect();
    OwnedProgram {
        declarations,
        body,
        exit_cleanup,
    }
}

pub fn lower_resolved_module(module: &ResolvedModule) -> OwnedProgram {
    let mut declarations = Vec::with_capacity(module.declarations.len());
    for decl in &module.declarations {
        let ty = type_from_expr(&decl.ty).ok();
        declarations.push(OwnedDecl {
            binder: decl.binder,
            ty,
            value: lower_resolved(&decl.value),
        });
    }
    let body = lower_resolved(&module.body);
    let exit_cleanup = declarations
        .iter()
        .map(|decl| CleanupNode {
            span: decl.value.span,
            reason: CleanupReason::ModuleGlobal,
            action: CleanupAction::DropGlobal {
                binding: decl.binder,
            },
        })
        .collect();
    OwnedProgram {
        declarations,
        body,
        exit_cleanup,
    }
}
