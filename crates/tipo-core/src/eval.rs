use std::collections::{HashMap, HashSet};

use crate::ast::{Expr, ExprKind, Module};
use crate::trace::{LoanId, ResourceId, Trace, TraceEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Unit,
    Handle(ResourceId),
    Borrow { resource: ResourceId, loan: LoanId },
    Function { param: String, body: Box<Expr> },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceState {
    Owned,
    Deleted,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub env: HashMap<String, Value>,
    pub ownership: HashMap<ResourceId, ResourceState>,
    pub active_loans: HashMap<ResourceId, usize>,
    pub active_loan_ids: HashSet<LoanId>,
    pub moved_bindings: HashMap<String, ResourceId>,
    pub next_resource_id: u64,
    pub next_loan_id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalError {
    pub message: String,
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for EvalError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EvalOutcome {
    pub result: Result<Value, EvalError>,
    pub trace: Trace,
    pub terminal_state: State,
}

fn eval_error(message: impl Into<String>) -> EvalError {
    EvalError {
        message: message.into(),
    }
}

fn lookup(state: &State, trace: &mut Trace, name: &str) -> Result<Value, EvalError> {
    if let Some(value) = state.env.get(name) {
        return Ok(value.clone());
    }
    if let Some(id) = state.moved_bindings.get(name) {
        trace.push(TraceEvent::UseAfterMove(*id));
        return Err(eval_error(format!("use after move: {name}")));
    }
    Err(eval_error(format!("unbound variable {name}")))
}

fn check_live(
    state: &State,
    trace: &mut Trace,
    value: &Value,
    name: &str,
) -> Result<(), EvalError> {
    match value {
        Value::Handle(id) => {
            if state.ownership.get(id) == Some(&ResourceState::Deleted) {
                trace.push(TraceEvent::UseAfterFree(*id));
                return Err(eval_error(format!("use after free: {name}")));
            }
        }
        Value::Borrow { resource, loan } => {
            if !state.active_loan_ids.contains(loan) {
                trace.push(TraceEvent::UseAfterBorrowEnd {
                    resource: *resource,
                    loan: *loan,
                });
                return Err(eval_error(format!("use after borrow end: {name}")));
            }
            if state.ownership.get(resource) == Some(&ResourceState::Deleted) {
                trace.push(TraceEvent::UseAfterFree(*resource));
                return Err(eval_error(format!("use after free: {name}")));
            }
        }
        _ => {}
    }
    Ok(())
}

fn eval_expr(expr: &Expr, state: &mut State, trace: &mut Trace) -> Result<Value, EvalError> {
    match &expr.kind {
        ExprKind::Int(value) => Ok(Value::Int(*value)),
        ExprKind::Bool(value) => Ok(Value::Bool(*value)),
        ExprKind::Unit => Ok(Value::Unit),
        ExprKind::NewHandle => {
            let id = ResourceId(state.next_resource_id);
            state.next_resource_id += 1;
            state.ownership.insert(id, ResourceState::Owned);
            trace.push(TraceEvent::Allocate(id));
            Ok(Value::Handle(id))
        }
        ExprKind::Var(name) => {
            let value = lookup(state, trace, name)?;
            check_live(state, trace, &value, name)?;
            Ok(value)
        }
        ExprKind::Lambda { param, body } => Ok(Value::Function {
            param: param.clone(),
            body: body.clone(),
        }),
        ExprKind::Apply { func, arg } => {
            let func = eval_expr(func, state, trace)?;
            let arg = eval_expr(arg, state, trace)?;
            let Value::Function { param, body } = func else {
                return Err(eval_error("attempted to call a non-function"));
            };
            let previous = state.env.get(&param).cloned();
            let previous_moved = state.moved_bindings.get(&param).cloned();
            state.env.insert(param.clone(), arg);
            let result = eval_expr(&body, state, trace);
            match previous {
                Some(previous) => {
                    state.env.insert(param.clone(), previous);
                }
                None => {
                    state.env.remove(&param);
                }
            }
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(param.clone(), previous);
                }
                None => {
                    state.moved_bindings.remove(&param);
                }
            }
            result
        }
        ExprKind::Let { name, value, body } => {
            let value = eval_expr(value, state, trace)?;
            let previous = state.env.get(name).cloned();
            let previous_moved = state.moved_bindings.get(name).cloned();
            state.env.insert(name.clone(), value);
            let result = eval_expr(body, state, trace);
            match previous {
                Some(previous) => {
                    state.env.insert(name.clone(), previous);
                }
                None => {
                    state.env.remove(name);
                }
            }
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(name.clone(), previous);
                }
                None => {
                    state.moved_bindings.remove(name);
                }
            }
            result
        }
        ExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => match eval_expr(cond, state, trace)? {
            Value::Bool(true) => eval_expr(then_expr, state, trace),
            Value::Bool(false) => eval_expr(else_expr, state, trace),
            other => Err(eval_error(format!(
                "if condition is not boolean: {other:?}"
            ))),
        },
        ExprKind::Begin(exprs) => {
            let mut first_error = None;
            let mut last = Value::Unit;
            for expr in exprs {
                match eval_expr(expr, state, trace) {
                    Ok(value) => last = value,
                    Err(error) => {
                        if first_error.is_none() {
                            first_error = Some(error);
                        }
                    }
                }
            }
            match first_error {
                Some(error) => Err(error),
                None => Ok(last),
            }
        }
        ExprKind::Move(name) => {
            let value = lookup(state, trace, name)?;
            let Value::Handle(id) = value else {
                return Err(eval_error(format!("{name} is not a handle")));
            };
            match state.ownership.get(&id) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(id));
                    return Err(eval_error(format!("move after free: {name}")));
                }
                Some(ResourceState::Owned) => {}
                None => {
                    trace.push(TraceEvent::InvalidDelete(id));
                    return Err(eval_error(format!("unknown resource for {name}")));
                }
            }
            if state.active_loans.get(&id).copied().unwrap_or(0) > 0 {
                trace.push(TraceEvent::MoveWhileBorrowed(id));
                return Err(eval_error(format!("move while borrowed: {name}")));
            }
            state.env.remove(name);
            state.moved_bindings.insert(name.clone(), id);
            trace.push(TraceEvent::Move(id));
            Ok(Value::Handle(id))
        }
        ExprKind::Delete(name) => {
            let value = lookup(state, trace, name)?;
            let Value::Handle(id) = value else {
                return Err(eval_error(format!("{name} is not a handle")));
            };
            match state.ownership.get(&id) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::DoubleDelete(id));
                    return Err(eval_error(format!("double delete: {name}")));
                }
                Some(ResourceState::Owned) => {}
                None => {
                    trace.push(TraceEvent::InvalidDelete(id));
                    return Err(eval_error(format!("unknown resource for {name}")));
                }
            }
            if state.active_loans.get(&id).copied().unwrap_or(0) > 0 {
                trace.push(TraceEvent::DeleteWhileBorrowed(id));
                state.ownership.insert(id, ResourceState::Deleted);
                return Err(eval_error(format!("delete while borrowed: {name}")));
            }
            state.ownership.insert(id, ResourceState::Deleted);
            trace.push(TraceEvent::Delete(id));
            Ok(Value::Unit)
        }
        ExprKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            let value = lookup(state, trace, owner)?;
            let Value::Handle(resource) = value else {
                return Err(eval_error(format!("{owner} is not a handle")));
            };
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(resource));
                    return Err(eval_error(format!("borrow after free: {owner}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {owner}"))),
            }
            let loan = LoanId(state.next_loan_id);
            state.next_loan_id += 1;
            *state.active_loans.entry(resource).or_default() += 1;
            state.active_loan_ids.insert(loan);
            trace.push(TraceEvent::BorrowStart { resource, loan });
            let previous = state.env.get(borrower).cloned();
            state
                .env
                .insert(borrower.clone(), Value::Borrow { resource, loan });
            let result = eval_expr(body, state, trace);
            state.active_loan_ids.remove(&loan);
            let remove = if let Some(count) = state.active_loans.get_mut(&resource) {
                *count -= 1;
                *count == 0
            } else {
                false
            };
            if remove {
                state.active_loans.remove(&resource);
            }
            trace.push(TraceEvent::BorrowEnd { resource, loan });
            match previous {
                Some(previous) => {
                    state.env.insert(borrower.clone(), previous);
                }
                None => {
                    state.env.remove(borrower);
                }
            }
            result
        }
        ExprKind::Read(name) => {
            let value = lookup(state, trace, name)?;
            let (resource, loan) = match value {
                Value::Borrow { resource, loan } => (resource, loan),
                Value::Handle(resource) => {
                    trace.push(TraceEvent::InvalidRead(resource));
                    return Err(eval_error(format!("{name} is not a borrow")));
                }
                _ => return Err(eval_error(format!("{name} is not a borrow"))),
            };
            if !state.active_loan_ids.contains(&loan) {
                trace.push(TraceEvent::UseAfterBorrowEnd { resource, loan });
                return Err(eval_error(format!("read after borrow end: {name}")));
            }
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(resource));
                    return Err(eval_error(format!("read after free: {name}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {name}"))),
            }
            trace.push(TraceEvent::ReadBorrow { resource, loan });
            Ok(Value::Unit)
        }
    }
}

pub fn eval(expr: &Expr) -> EvalOutcome {
    let mut state = State::default();
    let mut trace = Trace::default();
    let result = eval_expr(expr, &mut state, &mut trace);
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}

pub fn eval_module(module: &Module) -> EvalOutcome {
    let mut state = State::default();
    let mut trace = Trace::default();
    let mut declaration_error = None;
    for decl in &module.declarations {
        match eval_expr(&decl.value, &mut state, &mut trace) {
            Ok(value) => {
                state.env.insert(decl.name.clone(), value);
            }
            Err(error) => {
                declaration_error = Some(Err(error));
                break;
            }
        }
    }
    let result = match declaration_error {
        Some(result) => result,
        None => eval_expr(&module.body, &mut state, &mut trace),
    };
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}
