use std::collections::{HashMap, HashSet};

use tipo_syntax::Span;

use crate::ast::{Expr, TypeExpr};
use crate::resolve::{
    resolve, resolve_module, BindingId, ResolveError, ResolvedExpr, ResolvedExprKind,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct RegionId(pub u64);

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Type {
    Int,
    Bool,
    Unit,
    Handle,
    Ref(RegionId),
    Arrow {
        params: Vec<Type>,
        result: Box<Type>,
    },
}

impl Type {
    fn is_copy(&self) -> bool {
        matches!(
            self,
            Type::Int | Type::Bool | Type::Unit | Type::Ref(_) | Type::Arrow { .. }
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum Ownership {
    Copy,
    Owned,
    Borrowed(RegionId),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TypedExpr {
    pub kind: TypedExprKind,
    pub ty: Type,
    pub ownership: Ownership,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum TypedExprKind {
    Int(i64),
    Bool(bool),
    Unit,
    NewHandle,
    Var(BindingId),
    Lambda {
        param: BindingId,
        body: Box<TypedExpr>,
    },
    Apply {
        func: Box<TypedExpr>,
        arg: Box<TypedExpr>,
    },
    Let {
        binder: BindingId,
        value: Box<TypedExpr>,
        body: Box<TypedExpr>,
    },
    If {
        cond: Box<TypedExpr>,
        then_expr: Box<TypedExpr>,
        else_expr: Box<TypedExpr>,
    },
    Begin(Vec<TypedExpr>),
    Move(BindingId),
    Delete(BindingId),
    WithBorrow {
        owner: BindingId,
        borrower: BindingId,
        body: Box<TypedExpr>,
    },
    Read(BindingId),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TypedModuleDecl {
    pub binder: BindingId,
    pub ty: Type,
    pub value: TypedExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct TypedModule {
    pub declarations: Vec<TypedModuleDecl>,
    pub body: TypedExpr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum BindingState {
    Owned,
    Moved,
    Deleted,
    Plain,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Binding {
    ty: Type,
    state: BindingState,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeError {
    Resolve(ResolveError),
    UnboundVariable(String),
    NotAHandle(BindingId),
    ExpectedBorrow(BindingId),
    HandleRequiresMove(BindingId),
    UseAfterDelete(BindingId),
    UseAfterMove(BindingId),
    DeleteWhileBorrowed(BindingId),
    MoveWhileBorrowed(BindingId),
    BorrowEscape(RegionId),
    IncompatibleBranchStates(String),
    TypeMismatch { expected: Type, found: Type },
    CannotInferLambda,
    ClosureNotSupported(BindingId),
    ArityMismatch { expected: usize, found: usize },
    OwnedArgumentRequired,
    TopLevelAffineResource(BindingId),
    InvalidHandleOwnership(BindingId),
    HandleReturnRequiresOwnership,
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeError::Resolve(error) => write!(f, "{error}"),
            TypeError::UnboundVariable(name) => write!(f, "unbound variable {name}"),
            TypeError::NotAHandle(id) => write!(f, "{id:?} is not a handle"),
            TypeError::ExpectedBorrow(id) => write!(f, "{id:?} is not a borrow"),
            TypeError::HandleRequiresMove(id) => {
                write!(f, "handle {id:?} requires an explicit move")
            }
            TypeError::UseAfterDelete(id) => write!(f, "use after delete: {id:?}"),
            TypeError::UseAfterMove(id) => write!(f, "use after move: {id:?}"),
            TypeError::DeleteWhileBorrowed(id) => write!(f, "delete while borrowed: {id:?}"),
            TypeError::MoveWhileBorrowed(id) => write!(f, "move while borrowed: {id:?}"),
            TypeError::BorrowEscape(region) => write!(f, "borrow escapes region {region:?}"),
            TypeError::IncompatibleBranchStates(name) => {
                write!(f, "incompatible branch resource states for {name}")
            }
            TypeError::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            TypeError::CannotInferLambda => write!(f, "lambda requires a declared function type"),
            TypeError::ClosureNotSupported(id) => {
                write!(f, "closure capture of {id:?} is not supported in M1.1")
            }
            TypeError::ArityMismatch { expected, found } => {
                write!(
                    f,
                    "function arity mismatch: expected {expected}, found {found}"
                )
            }
            TypeError::OwnedArgumentRequired => write!(f, "function requires an owned argument"),
            TypeError::TopLevelAffineResource(id) => {
                write!(
                    f,
                    "top-level affine resource {id:?} is not supported in M1.3"
                )
            }
            TypeError::InvalidHandleOwnership(id) => {
                write!(f, "invalid ownership for handle {id:?}")
            }
            TypeError::HandleReturnRequiresOwnership => {
                write!(f, "function returning Handle must return an owned value")
            }
        }
    }
}

impl std::error::Error for TypeError {}

#[derive(Clone)]
struct Checker {
    bindings: HashMap<BindingId, Binding>,
    loans: HashMap<BindingId, usize>,
    next_region: u64,
    global_bindings: HashSet<BindingId>,
    lambda_scopes: Vec<HashSet<BindingId>>,
}

impl Checker {
    fn new() -> Self {
        Self {
            bindings: HashMap::new(),
            loans: HashMap::new(),
            next_region: 0,
            global_bindings: HashSet::new(),
            lambda_scopes: Vec::new(),
        }
    }

    fn fresh_region(&mut self) -> RegionId {
        let region = RegionId(self.next_region);
        self.next_region += 1;
        region
    }

    fn lookup(&self, id: BindingId) -> Result<&Binding, TypeError> {
        self.bindings
            .get(&id)
            .ok_or_else(|| TypeError::UnboundVariable(format!("{id:?}")))
    }

    fn release_loan(&mut self, id: BindingId) {
        let remove = if let Some(count) = self.loans.get_mut(&id) {
            *count -= 1;
            *count == 0
        } else {
            false
        };
        if remove {
            self.loans.remove(&id);
        }
    }

    fn check_expr(&mut self, expr: &ResolvedExpr) -> Result<TypedExpr, TypeError> {
        let span = expr.span;
        let (kind, ty, ownership) = match &expr.kind {
            ResolvedExprKind::Int(value) => {
                (TypedExprKind::Int(*value), Type::Int, Ownership::Copy)
            }
            ResolvedExprKind::Bool(value) => {
                (TypedExprKind::Bool(*value), Type::Bool, Ownership::Copy)
            }
            ResolvedExprKind::Unit => (TypedExprKind::Unit, Type::Unit, Ownership::Copy),
            ResolvedExprKind::NewHandle => {
                (TypedExprKind::NewHandle, Type::Handle, Ownership::Owned)
            }
            ResolvedExprKind::Var(id) => {
                let binding = self.lookup(*id)?;
                if let Some(scope) = self.lambda_scopes.last() {
                    if !self.global_bindings.contains(id) && !scope.contains(id) {
                        return Err(TypeError::ClosureNotSupported(*id));
                    }
                }
                match binding.state {
                    BindingState::Owned if binding.ty == Type::Handle => {
                        return Err(TypeError::HandleRequiresMove(*id))
                    }
                    BindingState::Plain if binding.ty == Type::Handle => {
                        return Err(TypeError::InvalidHandleOwnership(*id))
                    }
                    BindingState::Moved => return Err(TypeError::UseAfterMove(*id)),
                    BindingState::Deleted => return Err(TypeError::UseAfterDelete(*id)),
                    _ => {}
                }
                let ownership = match binding.ty {
                    Type::Ref(region) => Ownership::Borrowed(region),
                    _ => Ownership::Copy,
                };
                (TypedExprKind::Var(*id), binding.ty.clone(), ownership)
            }
            ResolvedExprKind::Lambda { .. } => return Err(TypeError::CannotInferLambda),
            ResolvedExprKind::Apply { func, arg } => {
                let func = self.check_expr(func)?;
                let Type::Arrow { params, result } = &func.ty else {
                    return Err(TypeError::TypeMismatch {
                        expected: Type::Arrow {
                            params: vec![Type::Int],
                            result: Box::new(Type::Int),
                        },
                        found: func.ty,
                    });
                };
                if params.len() != 1 {
                    return Err(TypeError::ArityMismatch {
                        expected: 1,
                        found: params.len(),
                    });
                }
                let param_ty = params[0].clone();
                let result_ty = result.as_ref().clone();
                let arg = self.check_expr(arg)?;
                if arg.ty != param_ty {
                    return Err(TypeError::TypeMismatch {
                        expected: param_ty,
                        found: arg.ty,
                    });
                }
                if param_ty == Type::Handle && arg.ownership != Ownership::Owned {
                    return Err(TypeError::OwnedArgumentRequired);
                }
                let ownership = ownership_for_type(&result_ty);
                (
                    TypedExprKind::Apply {
                        func: Box::new(func),
                        arg: Box::new(arg),
                    },
                    result_ty,
                    ownership,
                )
            }
            ResolvedExprKind::Let {
                binder,
                value,
                body,
            } => {
                let value = self.check_expr(value)?;
                if !value.ty.is_copy() && value.ownership != Ownership::Owned {
                    return Err(TypeError::HandleRequiresMove(*binder));
                }
                let state = if value.ty == Type::Handle {
                    BindingState::Owned
                } else {
                    BindingState::Plain
                };
                let previous = self.bindings.insert(
                    *binder,
                    Binding {
                        ty: value.ty.clone(),
                        state,
                    },
                );
                if let Some(scope) = self.lambda_scopes.last_mut() {
                    scope.insert(*binder);
                }
                let result = self.check_expr(body);
                if let Some(scope) = self.lambda_scopes.last_mut() {
                    scope.remove(binder);
                }
                match previous {
                    Some(previous) => {
                        self.bindings.insert(*binder, previous);
                    }
                    None => {
                        self.bindings.remove(binder);
                    }
                }
                let body = result?;
                let ty = body.ty.clone();
                let ownership = body.ownership;
                (
                    TypedExprKind::Let {
                        binder: *binder,
                        value: Box::new(value),
                        body: Box::new(body),
                    },
                    ty,
                    ownership,
                )
            }
            ResolvedExprKind::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let cond = self.check_expr(cond)?;
                if cond.ty != Type::Bool {
                    return Err(TypeError::TypeMismatch {
                        expected: Type::Bool,
                        found: cond.ty,
                    });
                }
                let base = self.clone();
                let then_expr = self.check_expr(then_expr)?;
                let then_state = self.clone();
                *self = base.clone();
                let else_expr = self.check_expr(else_expr)?;
                let else_state = self.clone();
                if then_expr.ty != else_expr.ty {
                    return Err(TypeError::TypeMismatch {
                        expected: then_expr.ty,
                        found: else_expr.ty,
                    });
                }
                if then_expr.ownership != else_expr.ownership {
                    return Err(TypeError::IncompatibleBranchStates("ownership".into()));
                }
                if then_state.bindings != else_state.bindings {
                    return Err(TypeError::IncompatibleBranchStates("bindings".into()));
                }
                if base.loans != then_state.loans || base.loans != else_state.loans {
                    return Err(TypeError::IncompatibleBranchStates("loans".into()));
                }
                self.bindings = then_state.bindings;
                self.loans = then_state.loans;
                self.next_region = then_state.next_region.max(else_state.next_region);
                let ty = then_expr.ty.clone();
                let ownership = then_expr.ownership;
                (
                    TypedExprKind::If {
                        cond: Box::new(cond),
                        then_expr: Box::new(then_expr),
                        else_expr: Box::new(else_expr),
                    },
                    ty,
                    ownership,
                )
            }
            ResolvedExprKind::Begin(exprs) => {
                let mut typed = Vec::with_capacity(exprs.len());
                let mut last = TypedExpr {
                    kind: TypedExprKind::Unit,
                    ty: Type::Unit,
                    ownership: Ownership::Copy,
                    span,
                };
                for expr in exprs {
                    last = self.check_expr(expr)?;
                    typed.push(last.clone());
                }
                let ty = last.ty.clone();
                let ownership = last.ownership;
                (TypedExprKind::Begin(typed), ty, ownership)
            }
            ResolvedExprKind::Move(id) => {
                let loan_count = self.loans.get(id).copied().unwrap_or(0);
                let binding = self
                    .bindings
                    .get_mut(id)
                    .ok_or_else(|| TypeError::UnboundVariable(format!("{id:?}")))?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(*id));
                }
                match binding.state {
                    BindingState::Owned => {
                        if loan_count > 0 {
                            return Err(TypeError::MoveWhileBorrowed(*id));
                        }
                        binding.state = BindingState::Moved;
                    }
                    BindingState::Moved => return Err(TypeError::UseAfterMove(*id)),
                    BindingState::Deleted => return Err(TypeError::UseAfterDelete(*id)),
                    BindingState::Plain => return Err(TypeError::NotAHandle(*id)),
                }
                (TypedExprKind::Move(*id), Type::Handle, Ownership::Owned)
            }
            ResolvedExprKind::Delete(id) => {
                let loan_count = self.loans.get(id).copied().unwrap_or(0);
                let binding = self
                    .bindings
                    .get_mut(id)
                    .ok_or_else(|| TypeError::UnboundVariable(format!("{id:?}")))?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(*id));
                }
                match binding.state {
                    BindingState::Owned => {
                        if loan_count > 0 {
                            return Err(TypeError::DeleteWhileBorrowed(*id));
                        }
                        binding.state = BindingState::Deleted;
                    }
                    BindingState::Moved => return Err(TypeError::UseAfterMove(*id)),
                    BindingState::Deleted => return Err(TypeError::UseAfterDelete(*id)),
                    BindingState::Plain => return Err(TypeError::NotAHandle(*id)),
                }
                (TypedExprKind::Delete(*id), Type::Unit, Ownership::Copy)
            }
            ResolvedExprKind::WithBorrow {
                owner,
                borrower,
                body,
            } => {
                let binding = self.lookup(*owner)?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(*owner));
                }
                match binding.state {
                    BindingState::Owned => {}
                    BindingState::Moved => return Err(TypeError::UseAfterMove(*owner)),
                    BindingState::Deleted => return Err(TypeError::UseAfterDelete(*owner)),
                    BindingState::Plain => return Err(TypeError::InvalidHandleOwnership(*owner)),
                }
                let region = self.fresh_region();
                let previous = self.bindings.insert(
                    *borrower,
                    Binding {
                        ty: Type::Ref(region),
                        state: BindingState::Plain,
                    },
                );
                if let Some(scope) = self.lambda_scopes.last_mut() {
                    scope.insert(*borrower);
                }
                *self.loans.entry(*owner).or_default() += 1;
                let result = self.check_expr(body);
                let escaped = matches!(
                    &result,
                    Ok(typed)
                        if type_contains_region(&typed.ty, region)
                            || typed.ownership == Ownership::Borrowed(region)
                );
                self.release_loan(*owner);
                if let Some(scope) = self.lambda_scopes.last_mut() {
                    scope.remove(borrower);
                }
                match previous {
                    Some(previous) => {
                        self.bindings.insert(*borrower, previous);
                    }
                    None => {
                        self.bindings.remove(borrower);
                    }
                }
                if escaped {
                    return Err(TypeError::BorrowEscape(region));
                }
                let body = result?;
                let ty = body.ty.clone();
                let ownership = body.ownership;
                (
                    TypedExprKind::WithBorrow {
                        owner: *owner,
                        borrower: *borrower,
                        body: Box::new(body),
                    },
                    ty,
                    ownership,
                )
            }
            ResolvedExprKind::Read(id) => {
                let binding = self.lookup(*id)?;
                match binding.ty {
                    Type::Ref(_) => (TypedExprKind::Read(*id), Type::Unit, Ownership::Copy),
                    _ => return Err(TypeError::ExpectedBorrow(*id)),
                }
            }
        };
        Ok(TypedExpr {
            kind,
            ty,
            ownership,
            span,
        })
    }

    fn check_expr_expected(
        &mut self,
        expr: &ResolvedExpr,
        expected: &Type,
    ) -> Result<TypedExpr, TypeError> {
        if let ResolvedExprKind::Lambda { param, body } = &expr.kind {
            let Type::Arrow { params, result } = expected else {
                return Err(TypeError::TypeMismatch {
                    expected: expected.clone(),
                    found: Type::Arrow {
                        params: vec![Type::Int],
                        result: Box::new(Type::Int),
                    },
                });
            };
            if params.len() != 1 {
                return Err(TypeError::ArityMismatch {
                    expected: 1,
                    found: params.len(),
                });
            }
            let param_ty = params[0].clone();
            let state = if param_ty == Type::Handle {
                BindingState::Owned
            } else {
                BindingState::Plain
            };
            let previous = self.bindings.insert(
                *param,
                Binding {
                    ty: param_ty,
                    state,
                },
            );
            self.lambda_scopes.push(HashSet::from([*param]));
            let body_result = self.check_expr(body);
            self.lambda_scopes.pop();
            match previous {
                Some(previous) => {
                    self.bindings.insert(*param, previous);
                }
                None => {
                    self.bindings.remove(param);
                }
            }
            let body = body_result?;
            if body.ty != **result {
                return Err(TypeError::TypeMismatch {
                    expected: result.as_ref().clone(),
                    found: body.ty,
                });
            }
            if **result == Type::Handle && body.ownership != Ownership::Owned {
                return Err(TypeError::HandleReturnRequiresOwnership);
            }
            return Ok(TypedExpr {
                kind: TypedExprKind::Lambda {
                    param: *param,
                    body: Box::new(body),
                },
                ty: expected.clone(),
                ownership: Ownership::Copy,
                span: expr.span,
            });
        }

        let typed = self.check_expr(expr)?;
        if typed.ty != *expected {
            return Err(TypeError::TypeMismatch {
                expected: expected.clone(),
                found: typed.ty,
            });
        }
        Ok(typed)
    }
}

fn ownership_for_type(ty: &Type) -> Ownership {
    if *ty == Type::Handle {
        Ownership::Owned
    } else {
        Ownership::Copy
    }
}

fn type_contains_region(ty: &Type, region: RegionId) -> bool {
    matches!(ty, Type::Ref(found) if *found == region)
}

pub(crate) fn type_from_expr(expr: &TypeExpr) -> Result<Type, TypeError> {
    match expr {
        TypeExpr::Int => Ok(Type::Int),
        TypeExpr::Bool => Ok(Type::Bool),
        TypeExpr::Unit => Ok(Type::Unit),
        TypeExpr::Handle => Ok(Type::Handle),
        TypeExpr::Arrow { params, result } => Ok(Type::Arrow {
            params: params
                .iter()
                .map(type_from_expr)
                .collect::<Result<Vec<_>, _>>()?,
            result: Box::new(type_from_expr(result)?),
        }),
    }
}

pub fn check_resolved(expr: &ResolvedExpr) -> Result<TypedExpr, TypeError> {
    Checker::new().check_expr(expr)
}

pub fn check_resolved_expected(
    expr: &ResolvedExpr,
    expected: &Type,
) -> Result<TypedExpr, TypeError> {
    Checker::new().check_expr_expected(expr, expected)
}

pub fn check(expr: &Expr) -> Result<(), TypeError> {
    let resolved = resolve(expr).map_err(TypeError::Resolve)?;
    check_resolved(&resolved).map(|_| ())
}

pub fn check_module(module: &crate::ast::Module) -> Result<TypedModule, TypeError> {
    let resolved = resolve_module(module).map_err(TypeError::Resolve)?;
    let mut checker = Checker::new();
    let mut declarations = Vec::with_capacity(resolved.declarations.len());
    for decl in resolved.declarations {
        let ty = type_from_expr(&decl.ty)?;
        if ty == Type::Handle {
            return Err(TypeError::TopLevelAffineResource(decl.binder));
        }
        let value = checker.check_expr_expected(&decl.value, &ty)?;
        checker.global_bindings.insert(decl.binder);
        checker.bindings.insert(
            decl.binder,
            Binding {
                ty: ty.clone(),
                state: BindingState::Plain,
            },
        );
        declarations.push(TypedModuleDecl {
            binder: decl.binder,
            ty,
            value,
        });
    }
    let body = checker.check_expr(&resolved.body)?;
    Ok(TypedModule { declarations, body })
}
