use std::collections::HashMap;

use crate::eval::{
    check_live, current_frame, drop_value_if_owned, eval_error, lookup, result_resource,
    take_binding, EvalError, EvalOutcome, Frame, ResourceState, State, Value,
};
use crate::ownership::{
    CleanupAction, CleanupPlan, OwnedExpr, OwnedExprKind, OwnedProgram, OwnedStmt,
};
use crate::resolve::BindingId;
use crate::trace::{LoanId, ResourceId, Trace, TraceEvent};

fn peek_binding(state: &State, binding: BindingId) -> Option<Value> {
    for frame in state.frames.iter().rev() {
        if let Some(value) = frame.values.get(&binding) {
            return Some(value.clone());
        }
    }
    state.globals.get(&binding).cloned()
}

fn finish(
    primary: Result<Value, EvalError>,
    cleanup: Result<(), EvalError>,
) -> Result<Value, EvalError> {
    match (primary, cleanup) {
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error),
        (Ok(value), Ok(())) => Ok(value),
    }
}

fn run_cleanup(
    plan: &CleanupPlan,
    value: Option<&Value>,
    keep: Option<ResourceId>,
    state: &mut State,
    trace: &mut Trace,
    borrow_scopes: &mut Vec<(ResourceId, LoanId)>,
) -> Result<(), EvalError> {
    let mut first_error = None;
    for node in plan {
        let result = match &node.action {
            CleanupAction::DropBinding {
                binding,
                keep_result,
            } => match peek_binding(state, *binding) {
                Some(value) => drop_value_if_owned(
                    &value,
                    if *keep_result { keep } else { None },
                    state,
                    trace,
                ),
                None => Ok(()),
            },
            CleanupAction::DiscardResult => match value {
                Some(value) => drop_value_if_owned(value, None, state, trace),
                None => Ok(()),
            },
            CleanupAction::EndBorrow => {
                let Some((resource, loan)) = borrow_scopes.pop() else {
                    return Err(eval_error("borrow cleanup without an active borrow scope"));
                };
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
                Ok(())
            }
            CleanupAction::DropGlobal { binding } => match state.globals.get(binding).cloned() {
                Some(value) => drop_value_if_owned(&value, keep, state, trace),
                None => Ok(()),
            },
        };
        if let Err(error) = result {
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

fn eval_owned(
    expr: &OwnedExpr,
    state: &mut State,
    trace: &mut Trace,
    borrow_scopes: &mut Vec<(ResourceId, LoanId)>,
) -> Result<Value, EvalError> {
    match &expr.kind {
        OwnedExprKind::Int(value) => Ok(Value::Int(*value)),
        OwnedExprKind::Bool(value) => Ok(Value::Bool(*value)),
        OwnedExprKind::Unit => Ok(Value::Unit),
        OwnedExprKind::NewHandle => {
            let id = ResourceId(state.next_resource_id);
            state.next_resource_id += 1;
            state.ownership.insert(id, ResourceState::Owned);
            trace.push(TraceEvent::Allocate(id));
            Ok(Value::Handle(id))
        }
        OwnedExprKind::Var(id) => {
            let value = lookup(state, trace, *id)?;
            check_live(state, trace, &value, *id)?;
            Ok(value)
        }
        OwnedExprKind::Lambda {
            param,
            body,
            return_cleanup,
        } => Ok(Value::Function {
            param: *param,
            body: body.clone(),
            ty: None,
            return_cleanup: return_cleanup.clone(),
        }),
        OwnedExprKind::Apply {
            func,
            arg,
            on_callee_error,
            on_non_callable,
        } => {
            let func_result = eval_owned(func, state, trace, borrow_scopes);
            let arg_result = eval_owned(arg, state, trace, borrow_scopes);
            let func = match func_result {
                Ok(func) => func,
                Err(error) => {
                    let _ = run_cleanup(
                        on_callee_error,
                        arg_result.as_ref().ok(),
                        None,
                        state,
                        trace,
                        borrow_scopes,
                    );
                    return Err(error);
                }
            };
            let arg = arg_result?;
            let Value::Function {
                param,
                body,
                return_cleanup,
                ..
            } = func
            else {
                let _ = run_cleanup(
                    on_non_callable,
                    Some(&arg),
                    None,
                    state,
                    trace,
                    borrow_scopes,
                );
                return Err(eval_error("attempted to call a non-function"));
            };
            let caller_frames = std::mem::replace(&mut state.frames, vec![Frame::default()]);
            let previous_moved = state.moved_bindings.get(&param).copied();
            state.moved_bindings.remove(&param);
            current_frame(state).values.insert(param, arg);
            let result = eval_owned(&body, state, trace, borrow_scopes);
            let keep = result_resource(&result);
            let cleanup = run_cleanup(&return_cleanup, None, keep, state, trace, borrow_scopes);
            state.frames = caller_frames;
            match previous_moved {
                Some(previous) => {
                    state.moved_bindings.insert(param, previous);
                }
                None => {
                    state.moved_bindings.remove(&param);
                }
            }
            finish(result, cleanup)
        }
        OwnedExprKind::Let {
            binder,
            value,
            body,
            cleanup,
        } => {
            let value = eval_owned(value, state, trace, borrow_scopes)?;
            let previous = current_frame(state).values.insert(*binder, value);
            let previous_moved = state.moved_bindings.get(binder).copied();
            state.moved_bindings.remove(binder);
            let result = eval_owned(body, state, trace, borrow_scopes);
            let keep = result_resource(&result);
            let cleanup = run_cleanup(cleanup, None, keep, state, trace, borrow_scopes);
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
            finish(result, cleanup)
        }
        OwnedExprKind::If {
            cond,
            then_expr,
            else_expr,
            bad_cond_cleanup,
        } => match eval_owned(cond, state, trace, borrow_scopes)? {
            Value::Bool(true) => eval_owned(then_expr, state, trace, borrow_scopes),
            Value::Bool(false) => eval_owned(else_expr, state, trace, borrow_scopes),
            other => {
                let _ = run_cleanup(
                    bad_cond_cleanup,
                    Some(&other),
                    None,
                    state,
                    trace,
                    borrow_scopes,
                );
                Err(eval_error(format!(
                    "if condition is not boolean: {other:?}"
                )))
            }
        },
        OwnedExprKind::Begin {
            steps,
            tail,
            error_tail_cleanup,
        } => {
            let mut first_error = None;
            let mut last_value = None;
            for step in steps {
                match step {
                    OwnedStmt::Eval(expr) => {
                        last_value = None;
                        match eval_owned(expr, state, trace, borrow_scopes) {
                            Ok(value) => last_value = Some(value),
                            Err(error) => {
                                if first_error.is_none() {
                                    first_error = Some(error);
                                }
                            }
                        }
                    }
                    OwnedStmt::Cleanup(plan) => {
                        if let Err(error) = run_cleanup(
                            plan,
                            last_value.as_ref(),
                            None,
                            state,
                            trace,
                            borrow_scopes,
                        ) {
                            if first_error.is_none() {
                                first_error = Some(error);
                            }
                        }
                    }
                }
            }
            let tail_result = eval_owned(tail, state, trace, borrow_scopes);
            if let Some(error) = first_error {
                let _ = run_cleanup(
                    error_tail_cleanup,
                    tail_result.as_ref().ok(),
                    None,
                    state,
                    trace,
                    borrow_scopes,
                );
                return Err(error);
            }
            tail_result
        }
        OwnedExprKind::Move(id) => {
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
        OwnedExprKind::Delete(id) => {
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
        OwnedExprKind::WithBorrow {
            owner,
            borrower,
            body,
            cleanup,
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
            borrow_scopes.push((resource, loan));
            let result = eval_owned(body, state, trace, borrow_scopes);
            let keep = result_resource(&result);
            let cleanup = run_cleanup(cleanup, None, keep, state, trace, borrow_scopes);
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
            finish(result, cleanup)
        }
        OwnedExprKind::Read(id) => {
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

pub(crate) fn run_owned_expr(expr: &OwnedExpr) -> EvalOutcome {
    run_owned_expr_with_globals(expr, HashMap::new())
}

pub(crate) fn run_owned_expr_with_globals(
    expr: &OwnedExpr,
    globals: HashMap<BindingId, Value>,
) -> EvalOutcome {
    let mut state = State {
        globals,
        ..State::default()
    };
    state.frames.push(Frame::default());
    let mut trace = Trace::default();
    let mut borrow_scopes = Vec::new();
    let result = eval_owned(expr, &mut state, &mut trace, &mut borrow_scopes);
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}

pub(crate) fn run_owned_program(program: &OwnedProgram) -> EvalOutcome {
    let mut state = State::default();
    state.frames.push(Frame::default());
    let mut trace = Trace::default();
    let mut borrow_scopes = Vec::new();
    let mut declaration_error = None;
    for decl in &program.declarations {
        let Some(ty) = &decl.ty else {
            declaration_error = Some(Err(eval_error("invalid declaration type")));
            break;
        };
        match eval_owned(&decl.value, &mut state, &mut trace, &mut borrow_scopes) {
            Ok(mut value) => {
                if let Value::Function { ty: slot, .. } = &mut value {
                    *slot = Some(ty.clone());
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
        None => eval_owned(&program.body, &mut state, &mut trace, &mut borrow_scopes),
    };
    let keep = result_resource(&result);
    let cleanup = run_cleanup(
        &program.exit_cleanup,
        None,
        keep,
        &mut state,
        &mut trace,
        &mut borrow_scopes,
    );
    let result = finish(result, cleanup);
    EvalOutcome {
        result,
        trace,
        terminal_state: state,
    }
}
