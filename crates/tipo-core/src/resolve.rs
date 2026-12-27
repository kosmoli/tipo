use std::collections::HashMap;

use tipo_syntax::Span;

use crate::ast::{Expr, ExprKind, Module, TypeExpr};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub struct BindingId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedExpr {
    pub kind: ResolvedExprKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedModuleDecl {
    pub binder: BindingId,
    pub ty: TypeExpr,
    pub value: ResolvedExpr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedModule {
    pub declarations: Vec<ResolvedModuleDecl>,
    pub body: ResolvedExpr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResolvedExprKind {
    Int(i64),
    Bool(bool),
    Unit,
    NewHandle,
    Var(BindingId),
    Lambda {
        param: BindingId,
        body: Box<ResolvedExpr>,
    },
    Apply {
        func: Box<ResolvedExpr>,
        arg: Box<ResolvedExpr>,
    },
    Let {
        binder: BindingId,
        value: Box<ResolvedExpr>,
        body: Box<ResolvedExpr>,
    },
    If {
        cond: Box<ResolvedExpr>,
        then_expr: Box<ResolvedExpr>,
        else_expr: Box<ResolvedExpr>,
    },
    Begin(Vec<ResolvedExpr>),
    Move(BindingId),
    Delete(BindingId),
    WithBorrow {
        owner: BindingId,
        borrower: BindingId,
        body: Box<ResolvedExpr>,
    },
    Read(BindingId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolveError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at bytes {}..{}",
            self.message, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for ResolveError {}

struct Resolver {
    scopes: Vec<HashMap<String, BindingId>>,
    next_binding_id: u64,
}

impl Resolver {
    fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            next_binding_id: 0,
        }
    }

    fn fresh_binding(&mut self) -> BindingId {
        let id = BindingId(self.next_binding_id);
        self.next_binding_id += 1;
        id
    }

    fn lookup(&self, name: &str, span: &Span) -> Result<BindingId, ResolveError> {
        for scope in self.scopes.iter().rev() {
            if let Some(id) = scope.get(name) {
                return Ok(*id);
            }
        }
        Err(ResolveError {
            message: format!("unbound variable {name}"),
            span: *span,
        })
    }

    fn resolve_expr(&mut self, expr: &Expr) -> Result<ResolvedExpr, ResolveError> {
        let span = expr.span;
        let kind = match &expr.kind {
            ExprKind::Int(value) => ResolvedExprKind::Int(*value),
            ExprKind::Bool(value) => ResolvedExprKind::Bool(*value),
            ExprKind::Unit => ResolvedExprKind::Unit,
            ExprKind::NewHandle => ResolvedExprKind::NewHandle,
            ExprKind::Var(name) => ResolvedExprKind::Var(self.lookup(name, &span)?),
            ExprKind::Lambda { param, body } => {
                let param_id = self.fresh_binding();
                let previous = self
                    .scopes
                    .last_mut()
                    .expect("top-level scope")
                    .insert(param.clone(), param_id);
                let result = self.resolve_expr(body);
                match previous {
                    Some(previous) => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .insert(param.clone(), previous);
                    }
                    None => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .remove(param);
                    }
                }
                ResolvedExprKind::Lambda {
                    param: param_id,
                    body: Box::new(result?),
                }
            }
            ExprKind::Apply { func, arg } => ResolvedExprKind::Apply {
                func: Box::new(self.resolve_expr(func)?),
                arg: Box::new(self.resolve_expr(arg)?),
            },
            ExprKind::Let { name, value, body } => {
                let value = self.resolve_expr(value)?;
                let binder = self.fresh_binding();
                let previous = self
                    .scopes
                    .last_mut()
                    .expect("top-level scope")
                    .insert(name.clone(), binder);
                let result = self.resolve_expr(body);
                match previous {
                    Some(previous) => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .insert(name.clone(), previous);
                    }
                    None => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .remove(name);
                    }
                }
                ResolvedExprKind::Let {
                    binder,
                    value: Box::new(value),
                    body: Box::new(result?),
                }
            }
            ExprKind::If {
                cond,
                then_expr,
                else_expr,
            } => ResolvedExprKind::If {
                cond: Box::new(self.resolve_expr(cond)?),
                then_expr: Box::new(self.resolve_expr(then_expr)?),
                else_expr: Box::new(self.resolve_expr(else_expr)?),
            },
            ExprKind::Begin(exprs) => ResolvedExprKind::Begin(
                exprs
                    .iter()
                    .map(|expr| self.resolve_expr(expr))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
            ExprKind::Move(name) => ResolvedExprKind::Move(self.lookup(name, &span)?),
            ExprKind::Delete(name) => ResolvedExprKind::Delete(self.lookup(name, &span)?),
            ExprKind::WithBorrow {
                owner,
                borrower,
                body,
            } => {
                let owner = self.lookup(owner, &span)?;
                let borrower_id = self.fresh_binding();
                let previous = self
                    .scopes
                    .last_mut()
                    .expect("top-level scope")
                    .insert(borrower.clone(), borrower_id);
                let result = self.resolve_expr(body);
                match previous {
                    Some(previous) => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .insert(borrower.clone(), previous);
                    }
                    None => {
                        self.scopes
                            .last_mut()
                            .expect("top-level scope")
                            .remove(borrower);
                    }
                }
                ResolvedExprKind::WithBorrow {
                    owner,
                    borrower: borrower_id,
                    body: Box::new(result?),
                }
            }
            ExprKind::Read(name) => ResolvedExprKind::Read(self.lookup(name, &span)?),
        };
        Ok(ResolvedExpr { kind, span })
    }
}

pub fn resolve(expr: &Expr) -> Result<ResolvedExpr, ResolveError> {
    Resolver::new().resolve_expr(expr)
}

pub fn resolve_module(module: &Module) -> Result<ResolvedModule, ResolveError> {
    let mut resolver = Resolver::new();
    let mut declarations = Vec::with_capacity(module.declarations.len());
    for decl in &module.declarations {
        let binder = resolver.fresh_binding();
        let value = resolver.resolve_expr(&decl.value)?;
        resolver
            .scopes
            .first_mut()
            .expect("top-level scope")
            .insert(decl.name.clone(), binder);
        declarations.push(ResolvedModuleDecl {
            binder,
            ty: decl.ty.clone(),
            value,
        });
    }
    let body = resolver.resolve_expr(&module.body)?;
    Ok(ResolvedModule { declarations, body })
}
