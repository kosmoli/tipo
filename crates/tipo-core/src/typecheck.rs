use std::collections::HashMap;

use crate::ast::{Expr, ExprKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RegionId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct BindingId(u64);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Type {
    Int,
    Bool,
    Unit,
    Handle,
    Ref(RegionId),
}

impl Type {
    fn is_copy(&self) -> bool {
        matches!(self, Type::Int | Type::Bool | Type::Unit | Type::Ref(_))
    }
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
    UnboundVariable(String),
    NotAHandle(String),
    ExpectedBorrow(String),
    HandleRequiresMove(String),
    UseAfterDelete(String),
    UseAfterMove(String),
    DeleteWhileBorrowed(String),
    MoveWhileBorrowed(String),
    BorrowEscape(RegionId),
    IncompatibleBranchStates(String),
    TypeMismatch { expected: Type, found: Type },
}

impl std::fmt::Display for TypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TypeError::UnboundVariable(name) => write!(f, "unbound variable {name}"),
            TypeError::NotAHandle(name) => write!(f, "{name} is not a handle"),
            TypeError::ExpectedBorrow(name) => write!(f, "{name} is not a borrow"),
            TypeError::HandleRequiresMove(name) => {
                write!(f, "handle {name} requires an explicit move")
            }
            TypeError::UseAfterDelete(name) => write!(f, "use after delete: {name}"),
            TypeError::UseAfterMove(name) => write!(f, "use after move: {name}"),
            TypeError::DeleteWhileBorrowed(name) => write!(f, "delete while borrowed: {name}"),
            TypeError::MoveWhileBorrowed(name) => write!(f, "move while borrowed: {name}"),
            TypeError::BorrowEscape(region) => write!(f, "borrow escapes region {region:?}"),
            TypeError::IncompatibleBranchStates(name) => {
                write!(f, "incompatible branch resource states for {name}")
            }
            TypeError::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
        }
    }
}

impl std::error::Error for TypeError {}

#[derive(Clone)]
struct Checker {
    names: HashMap<String, BindingId>,
    bindings: HashMap<BindingId, Binding>,
    loans: HashMap<BindingId, usize>,
    next_binding_id: u64,
    next_region: u64,
}

impl Checker {
    fn new() -> Self {
        Self {
            names: HashMap::new(),
            bindings: HashMap::new(),
            loans: HashMap::new(),
            next_binding_id: 0,
            next_region: 0,
        }
    }

    fn fresh_binding(&mut self, binding: Binding) -> BindingId {
        let id = BindingId(self.next_binding_id);
        self.next_binding_id += 1;
        self.bindings.insert(id, binding);
        id
    }

    fn fresh_region(&mut self) -> RegionId {
        let region = RegionId(self.next_region);
        self.next_region += 1;
        region
    }

    fn lookup_id(&self, name: &str) -> Result<BindingId, TypeError> {
        self.names
            .get(name)
            .copied()
            .ok_or_else(|| TypeError::UnboundVariable(name.to_string()))
    }

    fn lookup(&self, name: &str) -> Result<&Binding, TypeError> {
        let id = self.lookup_id(name)?;
        self.bindings
            .get(&id)
            .ok_or_else(|| TypeError::UnboundVariable(name.to_string()))
    }

    fn restore_name(&mut self, name: &str, bound: BindingId, previous: Option<BindingId>) {
        self.bindings.remove(&bound);
        match previous {
            Some(previous) => {
                self.names.insert(name.to_string(), previous);
            }
            None => {
                self.names.remove(name);
            }
        }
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

    fn check_expr(&mut self, expr: &Expr) -> Result<Type, TypeError> {
        match &expr.kind {
            ExprKind::Int(_) => Ok(Type::Int),
            ExprKind::Bool(_) => Ok(Type::Bool),
            ExprKind::Unit => Ok(Type::Unit),
            ExprKind::NewHandle => Ok(Type::Handle),
            ExprKind::Var(name) => {
                let binding = self.lookup(name)?;
                match binding.state {
                    BindingState::Owned if binding.ty == Type::Handle => {
                        Err(TypeError::HandleRequiresMove(name.clone()))
                    }
                    BindingState::Moved => Err(TypeError::UseAfterMove(name.clone())),
                    BindingState::Deleted => Err(TypeError::UseAfterDelete(name.clone())),
                    _ => Ok(binding.ty.clone()),
                }
            }
            ExprKind::Let { name, value, body } => {
                let ty = self.check_expr(value)?;
                if ty == Type::Handle
                    && !matches!(value.kind, ExprKind::NewHandle | ExprKind::Move(_))
                {
                    return Err(TypeError::HandleRequiresMove(name.clone()));
                }
                if !ty.is_copy() && !matches!(value.kind, ExprKind::NewHandle | ExprKind::Move(_)) {
                    return Err(TypeError::HandleRequiresMove(name.clone()));
                }
                let previous = self.names.get(name).copied();
                let state = if ty == Type::Handle {
                    BindingState::Owned
                } else {
                    BindingState::Plain
                };
                let bound = self.fresh_binding(Binding { ty, state });
                self.names.insert(name.clone(), bound);
                let result = self.check_expr(body);
                self.restore_name(name, bound, previous);
                result
            }
            ExprKind::If {
                cond,
                then_expr,
                else_expr,
            } => {
                let cond_ty = self.check_expr(cond)?;
                if cond_ty != Type::Bool {
                    return Err(TypeError::TypeMismatch {
                        expected: Type::Bool,
                        found: cond_ty,
                    });
                }
                let base = self.clone();
                let then_ty = self.check_expr(then_expr)?;
                let then_state = self.clone();
                *self = base.clone();
                let else_ty = self.check_expr(else_expr)?;
                let else_state = self.clone();
                if then_ty != else_ty {
                    return Err(TypeError::TypeMismatch {
                        expected: then_ty,
                        found: else_ty,
                    });
                }
                if then_state.names != base.names || else_state.names != base.names {
                    return Err(TypeError::IncompatibleBranchStates("names".into()));
                }
                if then_state.bindings != else_state.bindings {
                    return Err(TypeError::IncompatibleBranchStates("bindings".into()));
                }
                if base.loans != then_state.loans || base.loans != else_state.loans {
                    return Err(TypeError::IncompatibleBranchStates("loans".into()));
                }
                self.names = then_state.names;
                self.bindings = then_state.bindings;
                self.loans = then_state.loans;
                self.next_binding_id = base
                    .next_binding_id
                    .max(then_state.next_binding_id)
                    .max(else_state.next_binding_id);
                self.next_region = then_state.next_region.max(else_state.next_region);
                Ok(then_ty)
            }
            ExprKind::Begin(exprs) => {
                let mut last = Type::Unit;
                for expr in exprs {
                    last = self.check_expr(expr)?;
                }
                Ok(last)
            }
            ExprKind::Move(name) => {
                let id = self.lookup_id(name)?;
                let loan_count = self.loans.get(&id).copied().unwrap_or(0);
                let binding = self
                    .bindings
                    .get_mut(&id)
                    .ok_or_else(|| TypeError::UnboundVariable(name.clone()))?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(name.clone()));
                }
                match binding.state {
                    BindingState::Owned => {
                        if loan_count > 0 {
                            return Err(TypeError::MoveWhileBorrowed(name.clone()));
                        }
                        binding.state = BindingState::Moved;
                        Ok(Type::Handle)
                    }
                    BindingState::Moved => Err(TypeError::UseAfterMove(name.clone())),
                    BindingState::Deleted => Err(TypeError::UseAfterDelete(name.clone())),
                    BindingState::Plain => Err(TypeError::NotAHandle(name.clone())),
                }
            }
            ExprKind::Delete(name) => {
                let id = self.lookup_id(name)?;
                let loan_count = self.loans.get(&id).copied().unwrap_or(0);
                let binding = self
                    .bindings
                    .get_mut(&id)
                    .ok_or_else(|| TypeError::UnboundVariable(name.clone()))?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(name.clone()));
                }
                match binding.state {
                    BindingState::Owned => {
                        if loan_count > 0 {
                            return Err(TypeError::DeleteWhileBorrowed(name.clone()));
                        }
                        binding.state = BindingState::Deleted;
                        Ok(Type::Unit)
                    }
                    BindingState::Moved => Err(TypeError::UseAfterMove(name.clone())),
                    BindingState::Deleted => Err(TypeError::UseAfterDelete(name.clone())),
                    BindingState::Plain => Err(TypeError::NotAHandle(name.clone())),
                }
            }
            ExprKind::WithBorrow {
                owner,
                borrower,
                body,
            } => {
                let owner_id = self.lookup_id(owner)?;
                let binding = self
                    .bindings
                    .get(&owner_id)
                    .ok_or_else(|| TypeError::UnboundVariable(owner.clone()))?;
                if binding.ty != Type::Handle {
                    return Err(TypeError::NotAHandle(owner.clone()));
                }
                if binding.state != BindingState::Owned {
                    return Err(TypeError::UseAfterMove(owner.clone()));
                }
                let region = self.fresh_region();
                let previous = self.names.get(borrower).copied();
                let bound = self.fresh_binding(Binding {
                    ty: Type::Ref(region),
                    state: BindingState::Plain,
                });
                self.names.insert(borrower.clone(), bound);
                *self.loans.entry(owner_id).or_default() += 1;
                let result = self.check_expr(body);
                let escaped = matches!(&result, Ok(ty) if type_contains_region(ty, region));
                self.release_loan(owner_id);
                self.restore_name(borrower, bound, previous);
                if escaped {
                    Err(TypeError::BorrowEscape(region))
                } else {
                    result
                }
            }
            ExprKind::Read(name) => {
                let binding = self.lookup(name)?;
                match binding.ty {
                    Type::Ref(_) => Ok(Type::Unit),
                    _ => Err(TypeError::ExpectedBorrow(name.clone())),
                }
            }
        }
    }
}

fn type_contains_region(ty: &Type, region: RegionId) -> bool {
    matches!(ty, Type::Ref(found) if *found == region)
}

pub fn check(expr: &Expr) -> Result<(), TypeError> {
    let mut checker = Checker::new();
    checker.check_expr(expr).map(|_| ())
}
