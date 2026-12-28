use std::collections::{HashMap, HashSet};

use tipo_syntax::Span;

use crate::ast::{Expr, Module};
use crate::lower::{lower_resolved, lower_resolved_module, lower_typed, lower_typed_module};
use crate::ownership::{CleanupPlan, OwnedExpr, OwnedExprKind, OwnedProgram};
use crate::resolve::{resolve, resolve_module, BindingId};
use crate::trace::{replay_trace, LoanId, ResourceId, Trace, TraceEvent, ValidatedTrace};
use crate::typecheck::{Type, TypedExpr, TypedModule};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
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
        body: Box<OwnedExpr>,
        ty: Option<Type>,
        return_cleanup: CleanupPlan,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
pub enum ResourceState {
    Owned,
    Deleted,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Frame {
    pub values: HashMap<BindingId, Value>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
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

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct EvalError {
    pub message: String,
}

impl std::fmt::Display for EvalError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for EvalError {}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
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
            RuntimeTypeError::TypeMismatch { expected, found } => write!(
                f,
                "runtime type mismatch: expected {expected:?}, found {found}"
            ),
            RuntimeTypeError::DeadResource(id) => {
                write!(f, "runtime value uses dead resource {id:?}")
            }
            RuntimeTypeError::ExpiredLoan { resource, loan } => write!(
                f,
                "runtime value uses expired loan {loan:?} on {resource:?}"
            ),
            RuntimeTypeError::UnannotatedFunction => {
                write!(f, "runtime function has no type annotation")
            }
            RuntimeTypeError::FunctionTypeMismatch { expected, found } => write!(
                f,
                "runtime function type mismatch: expected {expected:?}, found {found:?}"
            ),
        }
    }
}

impl std::error::Error for RuntimeTypeError {}

pub(crate) fn eval_error(message: impl Into<String>) -> EvalError {
    EvalError {
        message: message.into(),
    }
}

pub(crate) fn current_frame(state: &mut State) -> &mut Frame {
    state.frames.last_mut().expect("runtime frame")
}

pub(crate) fn lookup(state: &State, trace: &mut Trace, id: BindingId) -> Result<Value, EvalError> {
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

pub(crate) fn take_binding(state: &mut State, id: BindingId) -> Option<Value> {
    for frame in state.frames.iter_mut().rev() {
        if let Some(value) = frame.values.remove(&id) {
            return Some(value);
        }
    }
    state.globals.remove(&id)
}

pub(crate) fn check_live(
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

pub(crate) fn result_resource(result: &Result<Value, EvalError>) -> Option<ResourceId> {
    match result {
        Ok(Value::Handle(resource)) => Some(*resource),
        _ => None,
    }
}

pub(crate) fn drop_value_if_owned(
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

pub fn eval_typed(expr: &TypedExpr) -> EvalOutcome {
    crate::eval_ownership::run_owned_expr(&lower_typed(expr))
}

pub fn apply_value(function: &Value, argument: Value) -> EvalOutcome {
    apply_value_with_globals(function, argument, &HashMap::new())
}

pub fn apply_value_with_globals(
    function: &Value,
    argument: Value,
    globals: &HashMap<BindingId, Value>,
) -> EvalOutcome {
    let Value::Function {
        param,
        body,
        return_cleanup,
        ..
    } = function
    else {
        return EvalOutcome {
            result: Err(eval_error("attempted to apply a non-function value")),
            trace: Trace::default(),
            terminal_state: State::default(),
        };
    };
    let span = Span { start: 0, end: 0 };
    let argument_kind = match argument {
        Value::Int(value) => OwnedExprKind::Int(value),
        Value::Bool(value) => OwnedExprKind::Bool(value),
        Value::Unit => OwnedExprKind::Unit,
        other => {
            return EvalOutcome {
                result: Err(eval_error(format!(
                    "cannot synthesize literal argument {other:?}"
                ))),
                trace: Trace::default(),
                terminal_state: State::default(),
            }
        }
    };
    let function_expr = OwnedExpr {
        span,
        kind: OwnedExprKind::Lambda {
            param: *param,
            body: body.clone(),
            return_cleanup: return_cleanup.clone(),
        },
    };
    let argument_expr = OwnedExpr {
        span,
        kind: argument_kind,
    };
    let application = OwnedExpr {
        span,
        kind: OwnedExprKind::Apply {
            func: Box::new(function_expr),
            arg: Box::new(argument_expr),
            on_callee_error: Vec::new(),
            on_non_callable: Vec::new(),
        },
    };
    crate::eval_ownership::run_owned_expr_with_globals(&application, globals.clone())
}

pub fn eval_typed_module(module: &TypedModule) -> EvalOutcome {
    crate::eval_ownership::run_owned_program(&lower_typed_module(module))
}

pub fn eval_owned(expr: &OwnedExpr) -> EvalOutcome {
    crate::eval_ownership::run_owned_expr(expr)
}

pub fn eval_owned_program(program: &OwnedProgram) -> EvalOutcome {
    crate::eval_ownership::run_owned_program(program)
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
    eval_owned(&lower_resolved(&resolved))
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
    eval_owned_program(&lower_resolved_module(&resolved))
}
