use std::collections::HashMap;

use tipo_core::{EvalOutcome, State, Value};

fn same_value(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Int(a), Value::Int(b)) => a == b,
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Unit, Value::Unit) => true,
        (Value::Handle(a), Value::Handle(b)) => a == b,
        (
            Value::Borrow {
                resource: left_resource,
                loan: left_loan,
            },
            Value::Borrow {
                resource: right_resource,
                loan: right_loan,
            },
        ) => left_resource == right_resource && left_loan == right_loan,
        (
            Value::Function {
                param: left_param,
                ty: left_ty,
                ..
            },
            Value::Function {
                param: right_param,
                ty: right_ty,
                ..
            },
        ) => left_param == right_param && left_ty == right_ty,
        _ => false,
    }
}

fn same_frame(
    left: &HashMap<tipo_core::BindingId, Value>,
    right: &HashMap<tipo_core::BindingId, Value>,
) -> bool {
    left.len() == right.len()
        && left.iter().all(|(id, value)| {
            right
                .get(id)
                .map(|right_value| same_value(value, right_value))
                .unwrap_or(false)
        })
}

fn same_state(left: &State, right: &State) -> bool {
    left.globals.len() == right.globals.len()
        && left.globals.iter().all(|(id, value)| {
            right
                .globals
                .get(id)
                .map(|v| same_value(value, v))
                .unwrap_or(false)
        })
        && left.frames.len() == right.frames.len()
        && left
            .frames
            .iter()
            .zip(&right.frames)
            .all(|(left, right)| same_frame(&left.values, &right.values))
        && left.ownership == right.ownership
        && left.active_loans == right.active_loans
        && left.active_loan_ids == right.active_loan_ids
        && left.moved_bindings == right.moved_bindings
        && left.next_resource_id == right.next_resource_id
        && left.next_loan_id == right.next_loan_id
}

pub fn assert_same_outcome(left: &EvalOutcome, right: &EvalOutcome, context: &str) {
    assert_eq!(left.trace, right.trace, "trace mismatch: {context}");
    assert!(
        match (&left.result, &right.result) {
            (Ok(left), Ok(right)) => same_value(left, right),
            (Err(_), Err(_)) => true,
            _ => false,
        },
        "result mismatch: {context}\nleft={:#?}\nright={:#?}",
        left.result,
        right.result
    );
    assert!(
        same_state(&left.terminal_state, &right.terminal_state),
        "state mismatch: {context}\nleft={:#?}\nright={:#?}",
        left.terminal_state,
        right.terminal_state
    );
}
