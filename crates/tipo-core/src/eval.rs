use std::collections::HashMap;

use crate::ast::{Expr, ExprKind};
use crate::trace::{ResourceId, Trace, TraceEvent};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Unit,
    Handle(ResourceId),
    Borrow(ResourceId),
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
    pub moved_bindings: HashMap<String, ResourceId>,
    pub next_resource_id: u64,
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
    let id = match value {
        Value::Handle(id) | Value::Borrow(id) => *id,
        _ => return Ok(()),
    };
    if state.ownership.get(&id) == Some(&ResourceState::Deleted) {
        trace.push(TraceEvent::UseAfterFree(id));
        return Err(eval_error(format!("use after free: {name}")));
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
            let Value::Handle(id) = value else {
                return Err(eval_error(format!("{owner} is not a handle")));
            };
            match state.ownership.get(&id) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(id));
                    return Err(eval_error(format!("borrow after free: {owner}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {owner}"))),
            }
            *state.active_loans.entry(id).or_default() += 1;
            trace.push(TraceEvent::BorrowStart(id));
            let previous = state.env.get(borrower).cloned();
            state.env.insert(borrower.clone(), Value::Borrow(id));
            let result = eval_expr(body, state, trace);
            if let Some(count) = state.active_loans.get_mut(&id) {
                *count -= 1;
            }
            trace.push(TraceEvent::BorrowEnd(id));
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
            let id = match value {
                Value::Handle(id) | Value::Borrow(id) => id,
                _ => return Err(eval_error(format!("{name} is not a borrow"))),
            };
            let Value::Borrow(id) = value else {
                trace.push(TraceEvent::InvalidRead(id));
                return Err(eval_error(format!("{name} is not a borrow")));
            };
            match state.ownership.get(&id) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(id));
                    return Err(eval_error(format!("read after free: {name}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {name}"))),
            }
            trace.push(TraceEvent::ReadBorrow(id));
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
