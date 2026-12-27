use std::collections::{HashMap, HashSet};

use crate::ast::{Expr, Module};
use crate::resolve::{resolve, resolve_module, BindingId, ResolvedExpr, ResolvedExprKind};
use crate::trace::{replay_trace, LoanId, ResourceId, Trace, TraceEvent, ValidatedTrace};
use crate::typecheck::{type_from_expr, Type};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bool(bool),
    Unit,
    Handle(ResourceId),
    Borrow {
        resource: ResourceId,
        loan: LoanId,
    },
    Function {
        param: BindingId,
        body: Box<ResolvedExpr>,
        ty: Option<Type>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResourceState {
    Owned,
    Deleted,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub values: HashMap<BindingId, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub globals: HashMap<BindingId, Value>,
    pub frames: Vec<Frame>,
    pub ownership: HashMap<ResourceId, ResourceState>,
    pub active_loans: HashMap<ResourceId, usize>,
    pub active_loan_ids: HashSet<LoanId>,
    pub moved_bindings: HashMap<BindingId, ResourceId>,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuntimeTypeError {
    TypeMismatch { expected: Type, found: &'static str },
    DeadResource(ResourceId),
    ExpiredLoan { resource: ResourceId, loan: LoanId },
    UnannotatedFunction,
    FunctionTypeMismatch { expected: Type, found: Type },
}

impl std::fmt::Display for RuntimeTypeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RuntimeTypeError::TypeMismatch { expected, found } => {
                write!(
                    f,
                    "runtime type mismatch: expected {expected:?}, found {found}"
                )
            }
            RuntimeTypeError::DeadResource(id) => {
                write!(f, "runtime value uses dead resource {id:?}")
            }
            RuntimeTypeError::ExpiredLoan { resource, loan } => {
                write!(
                    f,
                    "runtime value uses expired loan {loan:?} on {resource:?}"
                )
            }
            RuntimeTypeError::UnannotatedFunction => {
                write!(f, "runtime function has no type annotation")
            }
            RuntimeTypeError::FunctionTypeMismatch { expected, found } => {
                write!(
                    f,
                    "runtime function type mismatch: expected {expected:?}, found {found:?}"
                )
            }
        }
    }
}

impl std::error::Error for RuntimeTypeError {}

fn eval_error(message: impl Into<String>) -> EvalError {
    EvalError {
        message: message.into(),
    }
}

fn current_frame(state: &mut State) -> &mut Frame {
    state.frames.last_mut().expect("runtime frame")
}

fn lookup(state: &State, trace: &mut Trace, id: BindingId) -> Result<Value, EvalError> {
    for frame in state.frames.iter().rev() {
        if let Some(value) = frame.values.get(&id) {
            return Ok(value.clone());
        }
    }
    if let Some(value) = state.globals.get(&id) {
        return Ok(value.clone());
    }
    if let Some(resource) = state.moved_bindings.get(&id) {
        trace.push(TraceEvent::UseAfterMove(*resource));
        return Err(eval_error(format!("use after move: {id:?}")));
    }
    Err(eval_error(format!("unbound binding {id:?}")))
}

fn take_binding(state: &mut State, id: BindingId) -> Option<Value> {
    for frame in state.frames.iter_mut().rev() {
        if let Some(value) = frame.values.remove(&id) {
            return Some(value);
        }
    }
    state.globals.remove(&id)
}

fn check_live(
    state: &State,
    trace: &mut Trace,
    value: &Value,
    id: BindingId,
) -> Result<(), EvalError> {
    match value {
        Value::Handle(resource) => {
            if state.ownership.get(resource) == Some(&ResourceState::Deleted) {
                trace.push(TraceEvent::UseAfterFree(*resource));
                return Err(eval_error(format!("use after free: {id:?}")));
            }
        }
        Value::Borrow { resource, loan } => {
            if !state.active_loan_ids.contains(loan) {
                trace.push(TraceEvent::UseAfterBorrowEnd {
                    resource: *resource,
                    loan: *loan,
                });
                return Err(eval_error(format!("use after borrow end: {id:?}")));
            }
            if state.ownership.get(resource) == Some(&ResourceState::Deleted) {
                trace.push(TraceEvent::UseAfterFree(*resource));
                return Err(eval_error(format!("use after free: {id:?}")));
            }
        }
        _ => {}
    }
    Ok(())
}

fn result_resource(result: &Result<Value, EvalError>) -> Option<ResourceId> {
    match result {
        Ok(Value::Handle(resource)) => Some(*resource),
        _ => None,
    }
}

fn drop_value_if_owned(
    value: &Value,
    keep: Option<ResourceId>,
    state: &mut State,
    trace: &mut Trace,
) -> Result<(), EvalError> {
    let Value::Handle(resource) = value else {
        return Ok(());
    };
    if keep == Some(*resource) {
        return Ok(());
    }
    match state.ownership.get(resource) {
        Some(ResourceState::Owned) => {
            if state.active_loans.get(resource).copied().unwrap_or(0) > 0 {
                trace.push(TraceEvent::DropWhileBorrowed(*resource));
                state.ownership.insert(*resource, ResourceState::Deleted);
                return Err(eval_error(format!("drop while borrowed: {resource:?}")));
            }
            state.ownership.insert(*resource, ResourceState::Deleted);
            trace.push(TraceEvent::Drop(*resource));
            Ok(())
        }
        _ => Ok(()),
    }
}

fn cleanup_frame(
    keep: Option<ResourceId>,
    state: &mut State,
    trace: &mut Trace,
) -> Result<(), EvalError> {
    let values = current_frame(state)
        .values
        .values()
        .cloned()
        .collect::<Vec<_>>();
    let mut first_error = None;
    for value in values {
        if let Err(error) = drop_value_if_owned(&value, keep, state, trace) {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn cleanup_globals(
    keep: Option<ResourceId>,
    state: &mut State,
    trace: &mut Trace,
) -> Result<(), EvalError> {
    let values = state.globals.values().cloned().collect::<Vec<_>>();
    let mut first_error = None;
    for value in values {
        if let Err(error) = drop_value_if_owned(&value, keep, state, trace) {
            if first_error.is_none() {
                first_error = Some(error);
            }
        }
    }
    match first_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

fn eval_expr(
    expr: &ResolvedExpr,
    state: &mut State,
    trace: &mut Trace,
) -> Result<Value, EvalError> {
    match &expr.kind {
        ResolvedExprKind::Int(value) => Ok(Value::Int(*value)),
        ResolvedExprKind::Bool(value) => Ok(Value::Bool(*value)),
        ResolvedExprKind::Unit => Ok(Value::Unit),
        ResolvedExprKind::NewHandle => {
            let id = ResourceId(state.next_resource_id);
            state.next_resource_id += 1;
            state.ownership.insert(id, ResourceState::Owned);
            trace.push(TraceEvent::Allocate(id));
            Ok(Value::Handle(id))
        }
        ResolvedExprKind::Var(id) => {
            let value = lookup(state, trace, *id)?;
            check_live(state, trace, &value, *id)?;
            Ok(value)
        }
        ResolvedExprKind::Lambda { param, body } => Ok(Value::Function {
            param: *param,
            body: body.clone(),
            ty: None,
        }),
        ResolvedExprKind::Apply { func, arg } => {
            let func_result = eval_expr(func, state, trace);
            let arg_result = eval_expr(arg, state, trace);
            let func = match func_result {
                Ok(func) => func,
                Err(error) => {
                    if let Ok(arg) = arg_result {
                        let _ = drop_value_if_owned(&arg, None, state, trace);
                    }
                    return Err(error);
                }
            };
            let arg = arg_result?;
            let Value::Function { param, body, .. } = func else {
                let _ = drop_value_if_owned(&arg, None, state, trace);
                return Err(eval_error("attempted to call a non-function"));
            };
            let caller_frames = std::mem::replace(&mut state.frames, vec![Frame::default()]);
            let previous_moved = state.moved_bindings.get(&param).copied();
            state.moved_bindings.remove(&param);
            current_frame(state).values.insert(param, arg);
            let result = eval_expr(&body, state, trace);
            let keep = result_resource(&result);
            let cleanup = cleanup_frame(keep, state, trace);
            state.frames = caller_frames;
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(param, previous);
                }
                None => {
                    state.moved_bindings.remove(&param);
                }
            }
            match (result, cleanup) {
                (Err(error), _) => Err(error),
                (Ok(_), Err(error)) => Err(error),
                (Ok(value), Ok(())) => Ok(value),
            }
        }
        ResolvedExprKind::Let {
            binder,
            value,
            body,
        } => {
            let value = eval_expr(value, state, trace)?;
            let previous = current_frame(state).values.insert(*binder, value);
            let previous_moved = state.moved_bindings.get(binder).copied();
            state.moved_bindings.remove(binder);
            let result = eval_expr(body, state, trace);
            let keep = result_resource(&result);
            let bound = current_frame(state).values.get(binder).cloned();
            let cleanup = bound
                .as_ref()
                .map(|value| drop_value_if_owned(value, keep, state, trace))
                .unwrap_or(Ok(()));
            match previous {
                Some(previous) => {
                    current_frame(state).values.insert(*binder, previous);
                }
                None => {
                    current_frame(state).values.remove(binder);
                }
            }
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(*binder, previous);
                }
                None => {
                    state.moved_bindings.remove(binder);
                }
            }
            match (result, cleanup) {
                (Err(error), _) => Err(error),
                (Ok(_), Err(error)) => Err(error),
                (Ok(value), Ok(())) => Ok(value),
            }
        }
        ResolvedExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => match eval_expr(cond, state, trace) {
            Ok(Value::Bool(true)) => eval_expr(then_expr, state, trace),
            Ok(Value::Bool(false)) => eval_expr(else_expr, state, trace),
            Ok(other) => {
                let _ = drop_value_if_owned(&other, None, state, trace);
                Err(eval_error(format!(
                    "if condition is not boolean: {other:?}"
                )))
            }
            Err(error) => Err(error),
        },
        ResolvedExprKind::Begin(exprs) => {
            let mut first_error = None;
            let mut last = Value::Unit;
            for (index, expr) in exprs.iter().enumerate() {
                match eval_expr(expr, state, trace) {
                    Ok(value) => {
                        let is_last = index + 1 == exprs.len();
                        if is_last {
                            last = value;
                        } else if let Err(error) = drop_value_if_owned(&value, None, state, trace) {
                            if first_error.is_none() {
                                first_error = Some(error);
                            }
                        }
                    }
                    Err(error) => {
                        if first_error.is_none() {
                            first_error = Some(error);
                        }
                    }
                }
            }
            match first_error {
                Some(error) => {
                    let _ = drop_value_if_owned(&last, None, state, trace);
                    Err(error)
                }
                None => Ok(last),
            }
        }
        ResolvedExprKind::Move(id) => {
            let value = lookup(state, trace, *id)?;
            let Value::Handle(resource) = value else {
                return Err(eval_error(format!("{id:?} is not a handle")));
            };
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(resource));
                    return Err(eval_error(format!("move after free: {id:?}")));
                }
                Some(ResourceState::Owned) => {}
                None => {
                    trace.push(TraceEvent::InvalidDelete(resource));
                    return Err(eval_error(format!("unknown resource for {id:?}")));
                }
            }
            if state.active_loans.get(&resource).copied().unwrap_or(0) > 0 {
                trace.push(TraceEvent::MoveWhileBorrowed(resource));
                return Err(eval_error(format!("move while borrowed: {id:?}")));
            }
            take_binding(state, *id);
            state.moved_bindings.insert(*id, resource);
            trace.push(TraceEvent::Move(resource));
            Ok(Value::Handle(resource))
        }
        ResolvedExprKind::Delete(id) => {
            let value = lookup(state, trace, *id)?;
            let Value::Handle(resource) = value else {
                return Err(eval_error(format!("{id:?} is not a handle")));
            };
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::DoubleDelete(resource));
                    return Err(eval_error(format!("double delete: {id:?}")));
                }
                Some(ResourceState::Owned) => {}
                None => {
                    trace.push(TraceEvent::InvalidDelete(resource));
                    return Err(eval_error(format!("unknown resource for {id:?}")));
                }
            }
            if state.active_loans.get(&resource).copied().unwrap_or(0) > 0 {
                trace.push(TraceEvent::DeleteWhileBorrowed(resource));
                state.ownership.insert(resource, ResourceState::Deleted);
                return Err(eval_error(format!("delete while borrowed: {id:?}")));
            }
            state.ownership.insert(resource, ResourceState::Deleted);
            trace.push(TraceEvent::Delete(resource));
            Ok(Value::Unit)
        }
        ResolvedExprKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            let value = lookup(state, trace, *owner)?;
            let Value::Handle(resource) = value else {
                return Err(eval_error(format!("{owner:?} is not a handle")));
            };
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(resource));
                    return Err(eval_error(format!("borrow after free: {owner:?}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {owner:?}"))),
            }
            let loan = LoanId(state.next_loan_id);
            state.next_loan_id += 1;
            *state.active_loans.entry(resource).or_default() += 1;
            state.active_loan_ids.insert(loan);
            trace.push(TraceEvent::BorrowStart { resource, loan });
            let previous = current_frame(state)
                .values
                .insert(*borrower, Value::Borrow { resource, loan });
            let previous_moved = state.moved_bindings.get(borrower).copied();
            state.moved_bindings.remove(borrower);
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
                    current_frame(state).values.insert(*borrower, previous);
                }
                None => {
                    current_frame(state).values.remove(borrower);
                }
            }
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(*borrower, previous);
                }
                None => {
                    state.moved_bindings.remove(borrower);
                }
            }
            result
        }
        ResolvedExprKind::Read(id) => {
            let value = lookup(state, trace, *id)?;
            let (resource, loan) = match value {
                Value::Borrow { resource, loan } => (resource, loan),
                Value::Handle(resource) => {
                    trace.push(TraceEvent::InvalidRead(resource));
                    return Err(eval_error(format!("{id:?} is not a borrow")));
                }
                _ => return Err(eval_error(format!("{id:?} is not a borrow"))),
            };
            if !state.active_loan_ids.contains(&loan) {
                trace.push(TraceEvent::UseAfterBorrowEnd { resource, loan });
                return Err(eval_error(format!("read after borrow end: {id:?}")));
            }
            match state.ownership.get(&resource) {
                Some(ResourceState::Deleted) => {
                    trace.push(TraceEvent::UseAfterFree(resource));
                    return Err(eval_error(format!("read after free: {id:?}")));
                }
                Some(ResourceState::Owned) => {}
                None => return Err(eval_error(format!("unknown resource for {id:?}"))),
            }
            trace.push(TraceEvent::ReadBorrow { resource, loan });
            Ok(Value::Unit)
        }
    }
}

pub fn validate_runtime_value(
    value: &Value,
    ty: &Type,
    state: &State,
) -> Result<(), RuntimeTypeError> {
    match (value, ty) {
        (Value::Int(_), Type::Int) | (Value::Bool(_), Type::Bool) | (Value::Unit, Type::Unit) => {
            Ok(())
        }
        (Value::Handle(resource), Type::Handle) => match state.ownership.get(resource) {
            Some(ResourceState::Owned) => Ok(()),
            _ => Err(RuntimeTypeError::DeadResource(*resource)),
        },
        (Value::Borrow { resource, loan }, Type::Ref(_)) => {
            if !state.active_loan_ids.contains(loan) {
                return Err(RuntimeTypeError::ExpiredLoan {
                    resource: *resource,
                    loan: *loan,
                });
            }
            match state.ownership.get(resource) {
                Some(ResourceState::Owned) => Ok(()),
                _ => Err(RuntimeTypeError::DeadResource(*resource)),
            }
        }
        (
            Value::Function {
                ty: Some(actual), ..
            },
            Type::Arrow { .. },
        ) => {
            if actual == ty {
                Ok(())
            } else {
                Err(RuntimeTypeError::FunctionTypeMismatch {
                    expected: ty.clone(),
                    found: actual.clone(),
                })
            }
        }
        (Value::Function { .. }, Type::Arrow { .. }) => Err(RuntimeTypeError::UnannotatedFunction),
        _ => Err(RuntimeTypeError::TypeMismatch {
            expected: ty.clone(),
            found: match value {
                Value::Int(_) => "Int",
                Value::Bool(_) => "Bool",
                Value::Unit => "Unit",
                Value::Handle(_) => "Handle",
                Value::Borrow { .. } => "Borrow",
                Value::Function { .. } => "Function",
            },
        }),
    }
}

pub fn runtime_value_matches_type(value: &Value, ty: &Type, state: &State) -> bool {
    validate_runtime_value(value, ty, state).is_ok()
}

pub fn live_resources(state: &State) -> HashSet<ResourceId> {
    state
        .ownership
        .iter()
        .filter_map(|(id, state)| match state {
            ResourceState::Owned => Some(*id),
            ResourceState::Deleted => None,
        })
        .collect()
}

pub fn reachable_resources(value: &Value) -> HashSet<ResourceId> {
    match value {
        Value::Handle(resource) | Value::Borrow { resource, .. } => HashSet::from([*resource]),
        _ => HashSet::new(),
    }
}

pub fn terminal_resources_match(state: &State, value: &Value) -> bool {
    live_resources(state) == reachable_resources(value)
}

pub fn validate_execution(outcome: &EvalOutcome, ty: &Type) -> Result<ValidatedTrace, String> {
    let value = outcome.result.as_ref().map_err(|error| error.to_string())?;
    let replayed = replay_trace(&outcome.trace).map_err(|error| error.to_string())?;
    validate_runtime_value(value, ty, &outcome.terminal_state)
        .map_err(|error| error.to_string())?;
    let replayed_live = replayed.live_resources();
    let runtime_live = live_resources(&outcome.terminal_state);
    if replayed_live != runtime_live {
        return Err(format!(
            "trace replay live resources {replayed_live:?} do not match runtime live resources {runtime_live:?}"
        ));
    }
    if !terminal_resources_match(&outcome.terminal_state, value) {
        return Err("terminal resources do not match the returned value".into());
    }
    Ok(replayed)
}

pub fn eval(expr: &Expr) -> EvalOutcome {
    let resolved = match resolve(expr) {
        Ok(resolved) => resolved,
        Err(error) => {
            return EvalOutcome {
                result: Err(eval_error(error.to_string())),
                trace: Trace::default(),
                terminal_state: State::default(),
            }
        }
    };
    let mut state = State::default();
    state.frames.push(Frame::default());
    let mut trace = Trace::default();
    let result = eval_expr(&resolved, &mut state, &mut trace);
    let keep = result_resource(&result);
    let cleanup = cleanup_frame(keep, &mut state, &mut trace);
    let result = match (result, cleanup) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(())) => Ok(value),
    };
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}

pub fn eval_module(module: &Module) -> EvalOutcome {
    let resolved = match resolve_module(module) {
        Ok(resolved) => resolved,
        Err(error) => {
            return EvalOutcome {
                result: Err(eval_error(error.to_string())),
                trace: Trace::default(),
                terminal_state: State::default(),
            }
        }
    };
    let mut state = State::default();
    state.frames.push(Frame::default());
    let mut trace = Trace::default();
    let mut declaration_error = None;
    for decl in resolved.declarations {
        let ty = match type_from_expr(&decl.ty) {
            Ok(ty) => ty,
            Err(error) => {
                declaration_error = Some(Err(eval_error(error.to_string())));
                break;
            }
        };
        match eval_expr(&decl.value, &mut state, &mut trace) {
            Ok(mut value) => {
                if let Value::Function { ty: slot, .. } = &mut value {
                    *slot = Some(ty);
                }
                state.globals.insert(decl.binder, value);
            }
            Err(error) => {
                declaration_error = Some(Err(error));
                break;
            }
        }
    }
    let result = match declaration_error {
        Some(result) => result,
        None => eval_expr(&resolved.body, &mut state, &mut trace),
    };
    let keep = result_resource(&result);
    let cleanup = cleanup_globals(keep, &mut state, &mut trace);
    let result = match (result, cleanup) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(())) => Ok(value),
    };
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}
