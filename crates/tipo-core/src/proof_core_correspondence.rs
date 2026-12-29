use std::fmt;

use serde::{Deserialize, Serialize};

use crate::proof_core::{
    cont_result_type, infer, let_binding, runtime_bindings, value_type, ProofBinding, ProofConfig,
    ProofCont, ProofExpr, ProofLoan, ProofRun, ProofSlot, ProofState, ProofStepError, ProofType,
    ProofTypeError, ProofValue,
};
use crate::trace::{ResourceId, TraceEvent};

pub const PROOF_CORE_THEOREM: &str = "tipoProofRunCorrect";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProofCoreRequest {
    pub expr: ProofExpr,
    pub result_type: ProofType,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProofCoreManifest {
    pub expression: String,
    pub result: String,
    pub events: String,
    pub value: String,
    pub final_state: String,
    pub typing: String,
    pub steps: String,
    pub theorem_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProofCoreError {
    NotClosed,
    BadInitialState,
    Typing(ProofTypeError),
    Step(ProofStepError),
    InvalidRun(String),
    UnsupportedEvent(TraceEvent),
    ProofSourceMismatch,
    TheoremMismatch,
}

impl fmt::Display for ProofCoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotClosed => write!(f, "proof-core run must start from a closed evaluation"),
            Self::BadInitialState => write!(f, "proof-core run must start from the initial state"),
            Self::Typing(error) => write!(f, "proof-core typing error: {error}"),
            Self::Step(error) => write!(f, "proof-core step error: {error}"),
            Self::InvalidRun(message) => write!(f, "invalid proof-core run: {message}"),
            Self::UnsupportedEvent(event) => write!(f, "unsupported proof-core event: {event:?}"),
            Self::ProofSourceMismatch => {
                write!(f, "proof source does not match canonical regeneration")
            }
            Self::TheoremMismatch => write!(f, "unexpected proof-core theorem"),
        }
    }
}

impl std::error::Error for ProofCoreError {}

fn nat(value: u64) -> String {
    if value == 0 {
        "zero".into()
    } else {
        format!("(suc {})", nat(value - 1))
    }
}

fn render_list(items: &[String]) -> String {
    match items.split_first() {
        None => "nil".into(),
        Some((head, [])) => format!("(cons {head} nil)"),
        Some((head, tail)) => format!("(cons {head} {})", render_list(tail)),
    }
}

fn render_nat_list(items: &[u64]) -> String {
    render_list(&items.iter().map(|item| nat(*item)).collect::<Vec<_>>())
}

pub(crate) fn render_type(ty: ProofType) -> String {
    match ty {
        ProofType::Unit => "tt-unit".into(),
        ProofType::Bool => "tt-bool".into(),
        ProofType::Int => "tt-int".into(),
        ProofType::Handle => "tt-handle".into(),
        ProofType::Ref => "tt-ref".into(),
    }
}

fn render_bool(value: bool) -> &'static str {
    if value {
        "b-true"
    } else {
        "b-false"
    }
}

pub(crate) fn render_value(value: &ProofValue) -> String {
    match value {
        ProofValue::Unit => "tv-unit".into(),
        ProofValue::Bool(value) => format!("(tv-bool {})", render_bool(*value)),
        ProofValue::Int(value) => format!("(tv-int {})", nat(*value)),
        ProofValue::Handle(resource) => format!("(tv-handle {})", nat(resource.0)),
    }
}

pub(crate) fn render_expr(expr: &ProofExpr) -> String {
    match expr {
        ProofExpr::Unit => "t-unit".into(),
        ProofExpr::Bool(value) => format!("(t-bool {})", render_bool(*value)),
        ProofExpr::Int(value) => format!("(t-int {})", nat(*value)),
        ProofExpr::NewHandle => "t-new".into(),
        ProofExpr::Var(index) => format!("(t-var {})", nat(*index as u64)),
        ProofExpr::Let { ty, value, body } => format!(
            "(t-let {} {} {})",
            render_type(*ty),
            render_expr(value),
            render_expr(body)
        ),
        ProofExpr::Begin(first, second) => {
            format!("(t-begin {} {})", render_expr(first), render_expr(second))
        }
        ProofExpr::If(cond, then_expr, else_expr) => format!(
            "(t-if {} {} {})",
            render_expr(cond),
            render_expr(then_expr),
            render_expr(else_expr)
        ),
        ProofExpr::Move(index) => format!("(t-move {})", nat(*index as u64)),
        ProofExpr::Delete(index) => format!("(t-delete {})", nat(*index as u64)),
        ProofExpr::WithBorrow { owner, body } => {
            format!(
                "(t-with-borrow {} {})",
                nat(*owner as u64),
                render_expr(body)
            )
        }
        ProofExpr::Read(index) => format!("(t-read {})", nat(*index as u64)),
    }
}

pub(crate) fn render_top_expr(expr: &ProofExpr) -> String {
    let rendered = render_expr(expr);
    if rendered.starts_with('(') && rendered.ends_with(')') {
        rendered[1..rendered.len() - 1].to_string()
    } else {
        rendered
    }
}

fn render_loans(loans: &[ProofLoan]) -> String {
    render_list(
        &loans
            .iter()
            .map(|loan| format!("(mk-loan {} {})", nat(loan.resource.0), nat(loan.loan.0)))
            .collect::<Vec<_>>(),
    )
}

pub(crate) fn render_state(state: &ProofState) -> String {
    format!(
        "record bInitial {{ nextId = {}; nextLoan = {}; allocated = {}; deleted = {}; active = {}; seen = {} }}",
        nat(state.next_id),
        nat(state.next_loan),
        render_nat_list(&state.allocated.iter().map(|id| id.0).collect::<Vec<_>>()),
        render_nat_list(&state.deleted.iter().map(|id| id.0).collect::<Vec<_>>()),
        render_loans(&state.active),
        render_loans(&state.seen)
    )
}

pub(crate) fn render_event(event: &TraceEvent) -> Result<String, ProofCoreError> {
    match event {
        TraceEvent::Allocate(resource) => Ok(format!(
            "(resource-event (ev-allocate {}))",
            nat(resource.0)
        )),
        TraceEvent::Delete(resource) => {
            Ok(format!("(resource-event (ev-delete {}))", nat(resource.0)))
        }
        TraceEvent::Drop(resource) => Ok(format!("(resource-event (ev-drop {}))", nat(resource.0))),
        TraceEvent::BorrowStart { resource, loan } => Ok(format!(
            "(borrow-start {} {})",
            nat(resource.0),
            nat(loan.0)
        )),
        TraceEvent::BorrowEnd { resource, loan } => {
            Ok(format!("(borrow-end {} {})", nat(resource.0), nat(loan.0)))
        }
        TraceEvent::ReadBorrow { resource, loan } => {
            Ok(format!("(borrow-read {} {})", nat(resource.0), nat(loan.0)))
        }
        other => Err(ProofCoreError::UnsupportedEvent(other.clone())),
    }
}

pub(crate) fn render_events(events: &[TraceEvent]) -> Result<String, ProofCoreError> {
    Ok(render_list(
        &events
            .iter()
            .map(render_event)
            .collect::<Result<Vec<_>, _>>()?,
    ))
}

fn neq_proof(left: u64, right: u64) -> Result<String, ProofCoreError> {
    if left == right {
        return Err(ProofCoreError::InvalidRun(format!(
            "cannot prove inequality of identical IDs {left} and {right}"
        )));
    }
    if left == 0 || right == 0 {
        return Ok("λ h. elim h [ ]".into());
    }
    Ok(format!(
        "λ h. {} (eqSucInj h)",
        neq_proof(left - 1, right - 1)?
    ))
}

fn not_mem_proof(id: u64, values: &[u64]) -> Result<String, ProofCoreError> {
    match values.split_first() {
        None => Ok("λ mem. elim mem [ ]".into()),
        Some((head, tail)) => {
            if *head == id {
                return Err(ProofCoreError::InvalidRun(format!(
                    "resource {id} is unexpectedly present"
                )));
            }
            Ok(format!(
                "notMemConsNe ({}) ({})",
                neq_proof(id, *head)?,
                not_mem_proof(id, tail)?
            ))
        }
    }
}

fn mem_proof(id: u64, values: &[u64]) -> Result<String, ProofCoreError> {
    for (index, value) in values.iter().enumerate() {
        if *value == id {
            let mut proof = "mem-head".to_string();
            for _ in 0..index {
                proof = format!("mem-tail ({proof})");
            }
            return Ok(proof);
        }
    }
    Err(ProofCoreError::InvalidRun(format!(
        "resource {id} is not allocated"
    )))
}

fn mem_loan_proof(loan: u64, loans: &[ProofLoan]) -> Result<String, ProofCoreError> {
    for (index, candidate) in loans.iter().enumerate() {
        if candidate.loan.0 == loan {
            let mut proof = "mem-loan-id-head".to_string();
            for _ in 0..index {
                proof = format!("mem-loan-id-tail ({proof})");
            }
            return Ok(proof);
        }
    }
    Err(ProofCoreError::InvalidRun(format!(
        "loan {loan} is not active"
    )))
}

fn no_active_loan_proof(id: u64, loans: &[ProofLoan]) -> Result<String, ProofCoreError> {
    match loans.split_first() {
        None => Ok("no-active-loan-nil".into()),
        Some((head, tail)) => {
            if head.resource.0 == id {
                return Err(ProofCoreError::InvalidRun(format!(
                    "resource {id} is actively borrowed"
                )));
            }
            Ok(format!(
                "no-active-loan-cons ({}) ({})",
                neq_proof(id, head.resource.0)?,
                no_active_loan_proof(id, tail)?
            ))
        }
    }
}

fn live_proof(id: u64, state: &ProofState) -> Result<String, ProofCoreError> {
    Ok(format!(
        "({}, {})",
        mem_proof(
            id,
            &state.allocated.iter().map(|id| id.0).collect::<Vec<_>>()
        )?,
        not_mem_proof(id, &state.deleted.iter().map(|id| id.0).collect::<Vec<_>>())?
    ))
}

fn at_proof(index: usize, ctx_len: usize) -> Result<String, ProofCoreError> {
    if index >= ctx_len {
        return Err(ProofCoreError::InvalidRun(format!(
            "context index {index} out of range {ctx_len}"
        )));
    }
    if index == 0 {
        Ok("t-at-zero".into())
    } else {
        Ok(format!("(t-at-suc {})", at_proof(index - 1, ctx_len - 1)?))
    }
}

fn readable_binding_proof(binding: ProofBinding) -> Result<String, ProofCoreError> {
    match binding {
        ProofBinding::Unit => Ok("t-readable-unit".into()),
        ProofBinding::Bool => Ok("t-readable-bool".into()),
        ProofBinding::Int => Ok("t-readable-int".into()),
        _ => Err(ProofCoreError::InvalidRun(format!(
            "binding {binding:?} is not readable"
        ))),
    }
}

fn ownable_binding_proof(binding: ProofBinding) -> Result<String, ProofCoreError> {
    match binding {
        ProofBinding::Owned => Ok("t-ownable-owned".into()),
        ProofBinding::BorrowedOwner => Ok("t-ownable-borrowed-owner".into()),
        _ => Err(ProofCoreError::InvalidRun(format!(
            "binding {binding:?} is not ownable"
        ))),
    }
}

pub(crate) fn let_binding_proof(ty: ProofType) -> Result<String, ProofCoreError> {
    match ty {
        ProofType::Unit => Ok("t-let-binding-unit".into()),
        ProofType::Bool => Ok("t-let-binding-bool".into()),
        ProofType::Int => Ok("t-let-binding-int".into()),
        ProofType::Handle => Ok("t-let-binding-handle".into()),
        ProofType::Ref => Err(ProofCoreError::Typing(ProofTypeError::BorrowEscape)),
    }
}

fn no_escape_proof(ty: ProofType) -> Result<String, ProofCoreError> {
    match ty {
        ProofType::Unit => Ok("t-no-escape-unit".into()),
        ProofType::Bool => Ok("t-no-escape-bool".into()),
        ProofType::Int => Ok("t-no-escape-int".into()),
        ProofType::Handle => Ok("t-no-escape-handle".into()),
        ProofType::Ref => Err(ProofCoreError::Typing(ProofTypeError::BorrowEscape)),
    }
}

fn value_has_type_proof(value: &ProofValue, ty: ProofType) -> Result<String, ProofCoreError> {
    match (value, ty) {
        (ProofValue::Unit, ProofType::Unit) => Ok("t-value-unit".into()),
        (ProofValue::Bool(_), ProofType::Bool) => Ok("t-value-bool".into()),
        (ProofValue::Int(_), ProofType::Int) => Ok("t-value-int".into()),
        (ProofValue::Handle(_), ProofType::Handle) => Ok("t-value-handle".into()),
        _ => Err(ProofCoreError::InvalidRun(format!(
            "value {value:?} does not have type {ty:?}"
        ))),
    }
}

pub(crate) fn value_slot_proof(
    value: &ProofValue,
    binding: ProofBinding,
    slot: &ProofSlot,
) -> Result<String, ProofCoreError> {
    match (value, binding, slot) {
        (ProofValue::Unit, ProofBinding::Unit, ProofSlot::Unit) => Ok("t-value-slot-unit".into()),
        (ProofValue::Bool(value), ProofBinding::Bool, ProofSlot::Bool(slot)) if value == slot => {
            Ok("t-value-slot-bool".into())
        }
        (ProofValue::Int(value), ProofBinding::Int, ProofSlot::Int(slot)) if value == slot => {
            Ok("t-value-slot-int".into())
        }
        (ProofValue::Handle(value), ProofBinding::Owned, ProofSlot::Owned(slot))
            if value == slot =>
        {
            Ok("t-value-slot-handle".into())
        }
        _ => Err(ProofCoreError::InvalidRun(
            "value/binding/slot combination does not hold".into(),
        )),
    }
}

fn slot_value_proof(slot: &ProofSlot, value: &ProofValue) -> Result<String, ProofCoreError> {
    match (slot, value) {
        (ProofSlot::Unit, ProofValue::Unit) => Ok("t-slot-value-unit".into()),
        (ProofSlot::Bool(slot), ProofValue::Bool(value)) if slot == value => {
            Ok("t-slot-value-bool".into())
        }
        (ProofSlot::Int(slot), ProofValue::Int(value)) if slot == value => {
            Ok("t-slot-value-int".into())
        }
        _ => Err(ProofCoreError::InvalidRun(
            "slot does not contain the expected copy value".into(),
        )),
    }
}

fn ownable_slot_resource_proof(
    slot: &ProofSlot,
    resource: ResourceId,
) -> Result<String, ProofCoreError> {
    match slot {
        ProofSlot::Owned(found) | ProofSlot::BorrowedOwner(found) if *found == resource => {
            Ok(match slot {
                ProofSlot::Owned(_) => "t-ownable-slot-owned".into(),
                ProofSlot::BorrowedOwner(_) => "t-ownable-slot-borrowed-owner".into(),
                _ => unreachable!(),
            })
        }
        _ => Err(ProofCoreError::InvalidRun(
            "slot is not ownable for the expected resource".into(),
        )),
    }
}

fn different_proof(id: u64, value: &ProofValue) -> Result<String, ProofCoreError> {
    match value {
        ProofValue::Unit => Ok("t-different-unit".into()),
        ProofValue::Bool(_) => Ok("t-different-bool".into()),
        ProofValue::Int(_) => Ok("t-different-int".into()),
        ProofValue::Handle(other) => {
            Ok(format!("t-different-handle ({})", neq_proof(other.0, id)?))
        }
    }
}

fn state_with_deleted(state: &ProofState, resource: ResourceId) -> ProofState {
    let mut next = state.clone();
    next.deleted.insert(0, resource);
    next
}

fn discard_value_proof(
    value: &ProofValue,
    state: &ProofState,
    events: &[TraceEvent],
    next: &ProofState,
) -> Result<String, ProofCoreError> {
    match value {
        ProofValue::Unit => {
            if events.is_empty() && next == state {
                Ok("t-discard-unit".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "unit discard changed state".into(),
                ))
            }
        }
        ProofValue::Bool(_) => {
            if events.is_empty() && next == state {
                Ok("t-discard-bool".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "bool discard changed state".into(),
                ))
            }
        }
        ProofValue::Int(_) => {
            if events.is_empty() && next == state {
                Ok("t-discard-int".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "int discard changed state".into(),
                ))
            }
        }
        ProofValue::Handle(resource) => {
            let expected = state_with_deleted(state, *resource);
            if next != &expected || events != [TraceEvent::Drop(*resource)] {
                return Err(ProofCoreError::InvalidRun(
                    "handle discard does not match drop transition".into(),
                ));
            }
            Ok(format!(
                "(t-discard-handle ({}) ({}))",
                live_proof(resource.0, state)?,
                no_active_loan_proof(
                    resource.0,
                    &state
                        .active
                        .iter()
                        .map(|loan| ProofLoan {
                            resource: loan.resource,
                            loan: loan.loan,
                        })
                        .collect::<Vec<_>>()
                )?
            ))
        }
    }
}

fn let_clean_proof(
    slot: &ProofSlot,
    value: &ProofValue,
    state: &ProofState,
    events: &[TraceEvent],
    next: &ProofState,
) -> Result<String, ProofCoreError> {
    match (slot, value) {
        (ProofSlot::Unit, _) => {
            if events.is_empty() && next == state {
                Ok("t-let-clean-unit".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "unit let cleanup changed state".into(),
                ))
            }
        }
        (ProofSlot::Bool(_), _) => {
            if events.is_empty() && next == state {
                Ok("t-let-clean-bool".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "bool let cleanup changed state".into(),
                ))
            }
        }
        (ProofSlot::Int(_), _) => {
            if events.is_empty() && next == state {
                Ok("t-let-clean-int".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "int let cleanup changed state".into(),
                ))
            }
        }
        (ProofSlot::Moved(_), _) | (ProofSlot::Deleted(_), _) => {
            if events.is_empty() && next == state {
                Ok(match slot {
                    ProofSlot::Moved(_) => "t-let-clean-moved".into(),
                    ProofSlot::Deleted(_) => "t-let-clean-deleted".into(),
                    _ => unreachable!(),
                })
            } else {
                Err(ProofCoreError::InvalidRun(
                    "non-owned let cleanup changed state".into(),
                ))
            }
        }
        (ProofSlot::BorrowedOwner(_), _) => Err(ProofCoreError::InvalidRun(
            "borrowed-owner slot cannot appear at let cleanup".into(),
        )),
        (ProofSlot::Owned(resource), ProofValue::Handle(result)) if resource == result => {
            if events.is_empty() && next == state {
                Ok("t-let-clean-keep".into())
            } else {
                Err(ProofCoreError::InvalidRun(
                    "kept let cleanup changed state".into(),
                ))
            }
        }
        (ProofSlot::Owned(resource), _) => {
            let expected = state_with_deleted(state, *resource);
            if next != &expected || events != [TraceEvent::Drop(*resource)] {
                return Err(ProofCoreError::InvalidRun(
                    "owned let cleanup does not match drop transition".into(),
                ));
            }
            Ok(format!(
                "(t-let-clean-drop ({}) ({}) ({}))",
                different_proof(resource.0, value)?,
                live_proof(resource.0, state)?,
                no_active_loan_proof(resource.0, &state.active)?
            ))
        }
        _ => Err(ProofCoreError::InvalidRun(
            "unsupported let cleanup combination".into(),
        )),
    }
}

fn typing_proof(
    bindings: &[ProofBinding],
    expr: &ProofExpr,
    expected: ProofType,
) -> Result<String, ProofCoreError> {
    crate::proof_core::has_type(bindings, expr, expected).map_err(ProofCoreError::Typing)?;
    match expr {
        ProofExpr::Unit => Ok("th-unit".into()),
        ProofExpr::Bool(_) => Ok("th-bool".into()),
        ProofExpr::Int(_) => Ok("th-int".into()),
        ProofExpr::NewHandle => Ok("th-new".into()),
        ProofExpr::Var(index) => {
            let binding = bindings.get(*index).copied().ok_or(ProofCoreError::Typing(
                ProofTypeError::UnboundVariable(*index),
            ))?;
            Ok(format!(
                "(th-var ({}) ({}))",
                at_proof(*index, bindings.len())?,
                readable_binding_proof(binding)?
            ))
        }
        ProofExpr::Let { ty, value, body } => {
            let value_proof = typing_proof(bindings, value, *ty)?;
            let binding = let_binding(*ty).map_err(ProofCoreError::Typing)?;
            let mut body_bindings = bindings.to_vec();
            body_bindings.insert(0, binding);
            let body_proof = typing_proof(&body_bindings, body, expected)?;
            Ok(format!(
                "(th-let ({}) ({}) ({}))",
                value_proof,
                let_binding_proof(*ty)?,
                body_proof
            ))
        }
        ProofExpr::Begin(first, second) => {
            let first_ty = infer(bindings, first).map_err(ProofCoreError::Typing)?;
            Ok(format!(
                "(th-begin ({}) ({}))",
                typing_proof(bindings, first, first_ty)?,
                typing_proof(bindings, second, expected)?
            ))
        }
        ProofExpr::If(cond, then_expr, else_expr) => Ok(format!(
            "(th-if ({}) ({}) ({}))",
            typing_proof(bindings, cond, ProofType::Bool)?,
            typing_proof(bindings, then_expr, expected)?,
            typing_proof(bindings, else_expr, expected)?
        )),
        ProofExpr::Move(index) | ProofExpr::Delete(index) => {
            let constructor = if matches!(expr, ProofExpr::Move(_)) {
                "th-move"
            } else {
                "th-delete"
            };
            Ok(format!(
                "({constructor} ({}))",
                at_proof(*index, bindings.len())?
            ))
        }
        ProofExpr::WithBorrow { owner, body } => {
            let binding = bindings.get(*owner).copied().ok_or(ProofCoreError::Typing(
                ProofTypeError::UnboundVariable(*owner),
            ))?;
            let mut body_bindings = bindings.to_vec();
            body_bindings[*owner] = ProofBinding::BorrowedOwner;
            body_bindings.insert(0, ProofBinding::Borrowed);
            let body_ty = infer(&body_bindings, body).map_err(ProofCoreError::Typing)?;
            if body_ty != expected {
                return Err(ProofCoreError::Typing(ProofTypeError::TypeMismatch {
                    expected,
                    found: body_ty,
                }));
            }
            Ok(format!(
                "(th-with-borrow ({}) ({}) ({}) ({}))",
                at_proof(*owner, bindings.len())?,
                ownable_binding_proof(binding)?,
                typing_proof(&body_bindings, body, expected)?,
                no_escape_proof(expected)?
            ))
        }
        ProofExpr::Read(index) => Ok(format!("(th-read ({}))", at_proof(*index, bindings.len())?)),
    }
}

fn cont_typing_proof(
    cont: &ProofCont,
    input: ProofType,
    output: ProofType,
) -> Result<String, ProofCoreError> {
    match cont {
        ProofCont::Let { ctx, ty, body } => {
            let binding = let_binding(*ty).map_err(ProofCoreError::Typing)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            Ok(format!(
                "(kt-let ({}) ({}))",
                let_binding_proof(*ty)?,
                typing_proof(&body_bindings, body, output)?
            ))
        }
        ProofCont::LetBody { ctx, ty, body } => {
            let binding = let_binding(*ty).map_err(ProofCoreError::Typing)?;
            let mut body_bindings = runtime_bindings(ctx);
            body_bindings.insert(0, binding);
            Ok(format!(
                "(kt-let-body ({}) ({}))",
                let_binding_proof(*ty)?,
                typing_proof(&body_bindings, body, input)?
            ))
        }
        ProofCont::Begin { ctx, body } => Ok(format!(
            "(kt-begin ({}))",
            typing_proof(&runtime_bindings(ctx), body, output)?
        )),
        ProofCont::If {
            ctx,
            then_expr,
            else_expr,
        } => Ok(format!(
            "(kt-if ({}) ({}))",
            typing_proof(&runtime_bindings(ctx), then_expr, output)?,
            typing_proof(&runtime_bindings(ctx), else_expr, output)?
        )),
        ProofCont::Borrow { .. } => Ok(format!("(kt-borrow ({}))", no_escape_proof(input)?)),
    }
}

fn cont_stack_typing_proof(
    kont: &[ProofCont],
    input: ProofType,
    output: ProofType,
) -> Result<String, ProofCoreError> {
    let Some((cont, rest)) = kont.split_first() else {
        return if input == output {
            Ok("kst-nil".into())
        } else {
            Err(ProofCoreError::Typing(ProofTypeError::TypeMismatch {
                expected: output,
                found: input,
            }))
        };
    };
    let next = cont_result_type(cont, input).map_err(ProofCoreError::Typing)?;
    Ok(format!(
        "(kst-cons ({}) ({}))",
        cont_typing_proof(cont, input, next)?,
        cont_stack_typing_proof(rest, next, output)?
    ))
}

pub(crate) fn config_typing_proof(
    config: &ProofConfig,
    result: ProofType,
) -> Result<String, ProofCoreError> {
    match config {
        ProofConfig::Eval {
            ctx, expr, kont, ..
        } => {
            let bindings = runtime_bindings(ctx);
            let input = infer(&bindings, expr).map_err(ProofCoreError::Typing)?;
            Ok(format!(
                "(tc-has-eval ({}) ({}))",
                typing_proof(&bindings, expr, input)?,
                cont_stack_typing_proof(kont, input, result)?
            ))
        }
        ProofConfig::Done { value, kont, .. } => Ok(format!(
            "(tc-has-done ({}) ({}))",
            value_has_type_proof(value, value_type(value))?,
            cont_stack_typing_proof(kont, value_type(value), result)?
        )),
    }
}

fn step_proof(
    before: &ProofConfig,
    events: &[TraceEvent],
    after: &ProofConfig,
) -> Result<String, ProofCoreError> {
    let (expected_events, expected_after) =
        crate::proof_core::step(before).map_err(ProofCoreError::Step)?;
    if expected_events != events || &expected_after != after {
        return Err(ProofCoreError::InvalidRun(
            "recorded transition does not match proof_core::step".into(),
        ));
    }

    match (before, after) {
        (
            ProofConfig::Eval {
                expr: ProofExpr::Unit,
                ..
            },
            ProofConfig::Done { .. },
        ) => Ok("t-step-unit".into()),
        (
            ProofConfig::Eval {
                expr: ProofExpr::Bool(_),
                ..
            },
            ProofConfig::Done { .. },
        ) => Ok("t-step-bool".into()),
        (
            ProofConfig::Eval {
                expr: ProofExpr::Int(_),
                ..
            },
            ProofConfig::Done { .. },
        ) => Ok("t-step-int".into()),
        (
            ProofConfig::Eval {
                expr: ProofExpr::NewHandle,
                state,
                ..
            },
            ProofConfig::Done { .. },
        ) => Ok(format!(
            "(t-step-new ({}) ({}))",
            not_mem_proof(
                state.next_id,
                &state.allocated.iter().map(|id| id.0).collect::<Vec<_>>()
            )?,
            not_mem_proof(
                state.next_id,
                &state.deleted.iter().map(|id| id.0).collect::<Vec<_>>()
            )?
        )),
        (
            ProofConfig::Eval {
                ctx,
                expr: ProofExpr::Var(index),
                ..
            },
            ProofConfig::Done { value, .. },
        ) => {
            let slot =
                ctx.get(*index)
                    .ok_or(ProofCoreError::Step(ProofStepError::UnboundVariable(
                        *index,
                    )))?;
            Ok(format!(
                "(t-step-var ({}) ({}))",
                at_proof(*index, ctx.len())?,
                slot_value_proof(slot, value)?
            ))
        }
        (
            ProofConfig::Eval {
                expr: ProofExpr::Let { .. },
                ..
            },
            ProofConfig::Eval { .. },
        ) => Ok("t-step-let".into()),
        (
            ProofConfig::Eval {
                expr: ProofExpr::Begin(..),
                ..
            },
            ProofConfig::Eval { .. },
        ) => Ok("t-step-begin".into()),
        (
            ProofConfig::Eval {
                expr: ProofExpr::If(..),
                ..
            },
            ProofConfig::Eval { .. },
        ) => Ok("t-step-if".into()),
        (
            ProofConfig::Eval {
                ctx,
                expr: ProofExpr::Move(index),
                state,
                ..
            },
            ProofConfig::Done { .. },
        ) => {
            let ProofSlot::Owned(resource) =
                ctx.get(*index)
                    .ok_or(ProofCoreError::Step(ProofStepError::UnboundVariable(
                        *index,
                    )))?
            else {
                return Err(ProofCoreError::InvalidRun("move slot is not owned".into()));
            };
            Ok(format!(
                "(t-step-move ({}) ({}))",
                at_proof(*index, ctx.len())?,
                live_proof(resource.0, state)?
            ))
        }
        (
            ProofConfig::Eval {
                ctx,
                expr: ProofExpr::Delete(index),
                state,
                ..
            },
            ProofConfig::Done { .. },
        ) => {
            let ProofSlot::Owned(resource) =
                ctx.get(*index)
                    .ok_or(ProofCoreError::Step(ProofStepError::UnboundVariable(
                        *index,
                    )))?
            else {
                return Err(ProofCoreError::InvalidRun(
                    "delete slot is not owned".into(),
                ));
            };
            Ok(format!(
                "(t-step-delete ({}) ({}) ({}))",
                at_proof(*index, ctx.len())?,
                live_proof(resource.0, state)?,
                no_active_loan_proof(resource.0, &state.active)?
            ))
        }
        (
            ProofConfig::Eval {
                ctx,
                expr: ProofExpr::WithBorrow { owner, .. },
                state,
                ..
            },
            ProofConfig::Eval { .. },
        ) => {
            let slot =
                ctx.get(*owner)
                    .ok_or(ProofCoreError::Step(ProofStepError::UnboundVariable(
                        *owner,
                    )))?;
            let resource = match slot {
                ProofSlot::Owned(resource) | ProofSlot::BorrowedOwner(resource) => *resource,
                _ => {
                    return Err(ProofCoreError::InvalidRun(
                        "borrow owner is not ownable".into(),
                    ))
                }
            };
            Ok(format!(
                "(t-step-with-borrow ({}) ({}) ({}))",
                at_proof(*owner, ctx.len())?,
                ownable_slot_resource_proof(slot, resource)?,
                live_proof(resource.0, state)?
            ))
        }
        (
            ProofConfig::Eval {
                ctx,
                expr: ProofExpr::Read(index),
                state,
                ..
            },
            ProofConfig::Done { .. },
        ) => {
            let ProofSlot::Borrowed { resource, loan } =
                ctx.get(*index)
                    .ok_or(ProofCoreError::Step(ProofStepError::UnboundVariable(
                        *index,
                    )))?
            else {
                return Err(ProofCoreError::InvalidRun(
                    "read slot is not borrowed".into(),
                ));
            };
            Ok(format!(
                "(t-step-read ({}) ({}) ({}))",
                at_proof(*index, ctx.len())?,
                live_proof(resource.0, state)?,
                mem_loan_proof(loan.0, &state.active)?
            ))
        }
        (ProofConfig::Done { value, state, .. }, ProofConfig::Eval { .. }) => {
            match before_kont(before)?.first() {
                Some(ProofCont::Let { ty, .. }) => {
                    let binding = let_binding(*ty).map_err(ProofCoreError::Typing)?;
                    let slot = match after {
                        ProofConfig::Eval { ctx, .. } => ctx.first().cloned().ok_or_else(|| {
                            ProofCoreError::InvalidRun("let-value step has empty context".into())
                        })?,
                        _ => unreachable!(),
                    };
                    Ok(format!(
                        "(t-step-let-value ({}) ({}) ({}))",
                        value_has_type_proof(value, *ty)?,
                        let_binding_proof(*ty)?,
                        value_slot_proof(value, binding, &slot)?
                    ))
                }
                Some(ProofCont::Begin { .. }) => {
                    let next_state = match after {
                        ProofConfig::Eval { state, .. } => state,
                        _ => unreachable!(),
                    };
                    Ok(format!(
                        "(t-step-return-begin ({}))",
                        discard_value_proof(value, state, events, next_state)?
                    ))
                }
                Some(ProofCont::If { .. }) => {
                    let ProofValue::Bool(condition) = value else {
                        return Err(ProofCoreError::InvalidRun(
                            "if continuation did not receive a bool".into(),
                        ));
                    };
                    Ok(if *condition {
                        "t-step-return-if-true".into()
                    } else {
                        "t-step-return-if-false".into()
                    })
                }
                _ => Err(ProofCoreError::InvalidRun(
                    "done-to-eval step has unsupported continuation".into(),
                )),
            }
        }
        (
            ProofConfig::Done {
                ctx, value, state, ..
            },
            ProofConfig::Done {
                state: next_state, ..
            },
        ) => match before_kont(before)?.first() {
            Some(ProofCont::LetBody { .. }) => {
                let (slot, _) = ctx.split_first().ok_or_else(|| {
                    ProofCoreError::InvalidRun("let-body step has empty context".into())
                })?;
                Ok(format!(
                    "(t-step-let-body ({}))",
                    let_clean_proof(slot, value, state, events, next_state)?
                ))
            }
            Some(ProofCont::Borrow { loan, .. }) => Ok(format!(
                "(t-step-return-borrow ({}))",
                mem_loan_proof(loan.0, &state.active)?
            )),
            _ => Err(ProofCoreError::InvalidRun(
                "done-to-done step has unsupported continuation".into(),
            )),
        },
        _ => Err(ProofCoreError::InvalidRun(
            "unsupported proof-core transition shape".into(),
        )),
    }
}

fn before_kont(config: &ProofConfig) -> Result<&Vec<ProofCont>, ProofCoreError> {
    match config {
        ProofConfig::Eval { kont, .. } | ProofConfig::Done { kont, .. } => Ok(kont),
    }
}

pub(crate) fn steps_proof(run: &ProofRun, index: usize) -> Result<String, ProofCoreError> {
    if index == run.step_events.len() {
        return Ok("t-steps-nil".into());
    }
    let step = step_proof(
        &run.steps[index],
        &run.step_events[index],
        &run.steps[index + 1],
    )?;
    let rest = steps_proof(run, index + 1)?;
    Ok(format!("(t-steps-cons ({step}) ({rest}))"))
}

fn validate_closed_run(
    initial: &ProofConfig,
    result: ProofType,
    run: &ProofRun,
) -> Result<(), ProofCoreError> {
    let ProofConfig::Eval {
        ctx, state, kont, ..
    } = initial
    else {
        return Err(ProofCoreError::NotClosed);
    };
    if !ctx.is_empty() || !kont.is_empty() {
        return Err(ProofCoreError::NotClosed);
    }
    if *state != ProofState::initial() {
        return Err(ProofCoreError::BadInitialState);
    }
    if run.steps.len() != run.step_events.len() + 1 {
        return Err(ProofCoreError::InvalidRun(
            "step and configuration counts do not match".into(),
        ));
    }
    if run.steps.first() != Some(initial) || run.steps.last() != Some(&run.config) {
        return Err(ProofCoreError::InvalidRun(
            "recorded endpoints do not match the run".into(),
        ));
    }
    let ProofConfig::Done {
        ctx, kont, value, ..
    } = &run.config
    else {
        return Err(ProofCoreError::InvalidRun(
            "run did not terminate in a done configuration".into(),
        ));
    };
    if !ctx.is_empty() || !kont.is_empty() {
        return Err(ProofCoreError::InvalidRun(
            "run terminated with an open context or continuation".into(),
        ));
    }
    if value_type(value) != result {
        return Err(ProofCoreError::Typing(ProofTypeError::TypeMismatch {
            expected: result,
            found: value_type(value),
        }));
    }
    let flattened: Vec<_> = run.step_events.iter().flatten().cloned().collect();
    if flattened != run.events {
        return Err(ProofCoreError::InvalidRun(
            "flattened events do not match step events".into(),
        ));
    }
    if !crate::proof_core::config_has_type(initial, result) {
        return Err(ProofCoreError::Typing(ProofTypeError::TypeMismatch {
            expected: result,
            found: infer(&runtime_bindings(ctx), &ProofExpr::Unit).unwrap_or(result),
        }));
    }
    for index in 0..run.step_events.len() {
        step_proof(
            &run.steps[index],
            &run.step_events[index],
            &run.steps[index + 1],
        )?;
    }
    Ok(())
}

pub fn encode_proof_core_run(
    initial: &ProofConfig,
    result: ProofType,
    run: &ProofRun,
) -> Result<ProofCoreManifest, ProofCoreError> {
    validate_closed_run(initial, result, run)?;
    let ProofConfig::Eval { expr, .. } = initial else {
        return Err(ProofCoreError::NotClosed);
    };
    let ProofConfig::Done { value, state, .. } = &run.config else {
        return Err(ProofCoreError::InvalidRun(
            "run did not terminate in a done configuration".into(),
        ));
    };
    Ok(ProofCoreManifest {
        expression: render_top_expr(expr),
        result: render_type(result),
        events: render_events(&run.events)?,
        value: render_value(value),
        final_state: render_state(state),
        typing: config_typing_proof(initial, result)?,
        steps: steps_proof(run, 0)?,
        theorem_name: PROOF_CORE_THEOREM.into(),
    })
}

pub fn emit_proof_core_proof(base: &str, manifest: &ProofCoreManifest) -> String {
    format!(
        r#"{base}
-- M2.15 canonical proof-core run.
abbrev tipoProofCoreExpr : TExpr
tipoProofCoreExpr = {expression}

abbrev tipoProofCoreResult : TType
tipoProofCoreResult = {result}

abbrev tipoProofCoreEvents : List BEvent
tipoProofCoreEvents = {events}

abbrev tipoProofCoreValue : TValue
tipoProofCoreValue = {value}

abbrev tipoProofCoreFinalState : BState
tipoProofCoreFinalState = {final_state}

abbrev tipoProofCoreInitial : TConfig
tipoProofCoreInitial = tc-eval nil tipoProofCoreExpr bInitial nil

abbrev tipoProofCoreFinal : TConfig
tipoProofCoreFinal = tc-done nil tipoProofCoreValue tipoProofCoreFinalState nil

tipoProofCoreTyping :
  TConfigHasType tipoProofCoreInitial tipoProofCoreResult
unfolding tSetAt tBindings
tipoProofCoreTyping = {typing}

tipoProofCoreSteps :
  TSteps tipoProofCoreInitial tipoProofCoreEvents tipoProofCoreFinal
unfolding append tSetAt removeLoanId removeLoanIdCons eqDec eqDecSuc
tipoProofCoreSteps = {steps}

tipoProofCoreClosedSafe :
  BorrowTraceSafeFrom bInitial tipoProofCoreEvents tipoProofCoreFinalState ×
    NoActiveLoans tipoProofCoreFinalState.active
tipoProofCoreClosedSafe =
  tClosedRunSafe tipoProofCoreTyping tipoProofCoreSteps

tipoProofCoreFinalTyping :
  TConfigHasType tipoProofCoreFinal tipoProofCoreResult
tipoProofCoreFinalTyping =
  tStepsPreserveType tipoProofCoreTyping tipoProofCoreSteps

tipoProofCoreValueTyped : TValueHasType tipoProofCoreValue tipoProofCoreResult
tipoProofCoreValueTyped =
  tClosedRunValueHasType tipoProofCoreTyping tipoProofCoreSteps

tipoProofCoreCommitment : ProofCoreCommitment
tipoProofCoreCommitment =
  mk-proof-core-commitment tipoProofCoreExpr tipoProofCoreResult tipoProofCoreEvents
    tipoProofCoreValue tipoProofCoreFinalState

tipoProofCoreSafety :
  CommittedProofCoreSafety tipoProofCoreCommitment tipoProofCoreExpr tipoProofCoreResult
    tipoProofCoreEvents tipoProofCoreValue tipoProofCoreFinalState
unfolding tipoProofCoreCommitment
tipoProofCoreSafety =
  committed-proof-core-safe Prim.refl tipoProofCoreTyping tipoProofCoreSteps
    tipoProofCoreClosedSafe

tipoProofRunCorrect :
  TConfigHasType tipoProofCoreInitial tipoProofCoreResult ×
  TConfigHasType tipoProofCoreFinal tipoProofCoreResult ×
  TSteps tipoProofCoreInitial tipoProofCoreEvents tipoProofCoreFinal ×
  BorrowTraceSafeFrom bInitial tipoProofCoreEvents tipoProofCoreFinalState ×
  NoActiveLoans tipoProofCoreFinalState.active
tipoProofRunCorrect =
  (tipoProofCoreTyping, tipoProofCoreFinalTyping, tipoProofCoreSteps,
    tipoProofCoreClosedSafe.0, tipoProofCoreClosedSafe.1)
"#,
        expression = manifest.expression,
        result = manifest.result,
        events = manifest.events,
        value = manifest.value,
        final_state = manifest.final_state,
        typing = manifest.typing,
        steps = manifest.steps,
    )
}

pub fn check_proof_core_source(
    initial: &ProofConfig,
    result: ProofType,
    run: &ProofRun,
    base: &str,
    theorem: &str,
    proof: &str,
) -> Result<ProofCoreManifest, ProofCoreError> {
    if theorem != PROOF_CORE_THEOREM {
        return Err(ProofCoreError::TheoremMismatch);
    }
    let manifest = encode_proof_core_run(initial, result, run)?;
    let expected = emit_proof_core_proof(base, &manifest);
    if proof != expected {
        return Err(ProofCoreError::ProofSourceMismatch);
    }
    Ok(manifest)
}
