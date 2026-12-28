use std::fmt;

use serde::Serialize;
use sha2::{Digest as Sha2Digest, Sha256};

use crate::certificate::{digest_coverage, digest_ownership, digest_typed, Digest};
use crate::contract::{specification_digest, Contract};
use crate::coverage::check_coverage_expr;
use crate::lower::lower_typed;
use crate::resolve::BindingId;
use crate::typecheck::{TypedExpr, TypedExprKind};

pub const BORROW_CORRESPONDENCE_THEOREM: &str = "tipoBorrowSemanticSafety";
pub const BORROW_LOWERING_THEOREM: &str = "tipoBorrowLowerSemanticSafety";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BorrowLowerManifest {
    pub typed_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub coverage_digest: Digest,
    pub expression: String,
    pub trace: String,
    pub result: String,
    pub final_state: String,
    pub lowering: String,
    pub accounting: String,
    pub theorem_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct BorrowCorrespondenceManifest {
    pub typed_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub coverage_digest: Digest,
    pub trace: String,
    pub final_state: String,
    pub proof: String,
    pub theorem_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BorrowCorrespondenceError {
    UnsupportedExpression(String),
    InvalidTrace(String),
    TheoremMismatch,
    ProofSourceMismatch,
    Coverage(String),
}

impl fmt::Display for BorrowCorrespondenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BorrowCorrespondenceError::UnsupportedExpression(message) => {
                write!(f, "unsupported borrow correspondence expression: {message}")
            }
            BorrowCorrespondenceError::InvalidTrace(message) => {
                write!(f, "invalid borrow trace: {message}")
            }
            BorrowCorrespondenceError::TheoremMismatch => {
                write!(f, "borrow correspondence theorem mismatch")
            }
            BorrowCorrespondenceError::ProofSourceMismatch => {
                write!(f, "borrow proof source mismatch")
            }
            BorrowCorrespondenceError::Coverage(message) => {
                write!(f, "coverage failure: {message}")
            }
        }
    }
}

impl std::error::Error for BorrowCorrespondenceError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BSlot {
    Owned(u64),
    Moved(u64),
    Deleted(u64),
    Borrowed { resource: u64, loan: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ContextEntry {
    binding: Option<BindingId>,
    slot: BSlot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BState {
    next_id: u64,
    next_loan: u64,
    allocated: Vec<u64>,
    deleted: Vec<u64>,
    active: Vec<(u64, u64)>,
    seen: Vec<(u64, u64)>,
}

impl BState {
    fn initial() -> Self {
        Self {
            next_id: 0,
            next_loan: 0,
            allocated: Vec::new(),
            deleted: Vec::new(),
            active: Vec::new(),
            seen: Vec::new(),
        }
    }

    fn with_deleted(&self, id: u64) -> Self {
        let mut state = self.clone();
        state.deleted.insert(0, id);
        state
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BResult {
    Unit,
    Handle(u64),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BEvent {
    Allocate(u64),
    Delete(u64),
    Drop(u64),
    BorrowStart(u64, u64),
    BorrowEnd(u64, u64),
    BorrowRead(u64, u64),
}

impl BEvent {
    fn render(self) -> String {
        match self {
            BEvent::Allocate(id) => format!("resource-event (ev-allocate {})", nat(id)),
            BEvent::Delete(id) => format!("resource-event (ev-delete {})", nat(id)),
            BEvent::Drop(id) => format!("resource-event (ev-drop {})", nat(id)),
            BEvent::BorrowStart(resource, loan) => {
                format!("borrow-start {} {}", nat(resource), nat(loan))
            }
            BEvent::BorrowEnd(resource, loan) => {
                format!("borrow-end {} {}", nat(resource), nat(loan))
            }
            BEvent::BorrowRead(resource, loan) => {
                format!("borrow-read {} {}", nat(resource), nat(loan))
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Encoded {
    expression: String,
    events: Vec<BEvent>,
    result: BResult,
    final_state: BState,
    final_ctx: Vec<ContextEntry>,
    lowering: String,
}

fn unsupported(typed: &TypedExpr) -> BorrowCorrespondenceError {
    BorrowCorrespondenceError::UnsupportedExpression(format!("{:?}", typed.kind))
}

fn nat(value: u64) -> String {
    if value == 0 {
        "zero".into()
    } else {
        format!("(suc {})", nat(value - 1))
    }
}

fn render_atom(item: &str) -> String {
    if item.contains(' ') && !(item.starts_with('(') && item.ends_with(')')) {
        format!("({item})")
    } else {
        item.to_string()
    }
}

fn render_list(items: &[String]) -> String {
    match items.split_first() {
        None => "nil".into(),
        Some((head, [])) => format!("cons {} nil", render_atom(head)),
        Some((head, tail)) => format!("cons {} ({})", render_atom(head), render_list(tail)),
    }
}

fn render_nat_list(items: &[u64]) -> String {
    let rendered: Vec<String> = items.iter().map(|id| nat(*id)).collect();
    render_list(&rendered)
}

fn render_loans(loans: &[(u64, u64)]) -> String {
    let rendered: Vec<String> = loans
        .iter()
        .map(|(resource, loan)| format!("mk-loan {} {}", nat(*resource), nat(*loan)))
        .collect();
    render_list(&rendered)
}

fn render_state(state: &BState) -> String {
    format!(
        "record bInitial {{ nextId = {}; nextLoan = {}; allocated = {}; deleted = {}; active = {}; seen = {} }}",
        nat(state.next_id),
        nat(state.next_loan),
        render_nat_list(&state.allocated),
        render_nat_list(&state.deleted),
        render_loans(&state.active),
        render_loans(&state.seen)
    )
}

fn neq_proof(left: u64, right: u64) -> Result<String, BorrowCorrespondenceError> {
    if left == right {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "cannot prove inequality of identical IDs".into(),
        ));
    }
    if left == 0 || right == 0 {
        return Ok("λ h. elim h [ ]".into());
    }
    Ok(format!(
        "λ h. {} (eqSucInj h)",
        neq_proof(left - 1, right - 1)?
    ))
}

fn not_mem_proof(id: u64, values: &[u64]) -> Result<String, BorrowCorrespondenceError> {
    match values.split_first() {
        None => Ok("λ mem. elim mem [ ]".into()),
        Some((head, tail)) => {
            if *head == id {
                return Err(BorrowCorrespondenceError::InvalidTrace(format!(
                    "resource {id} is already deleted"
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

fn mem_loan_proof(loan: u64, loans: &[(u64, u64)]) -> Result<String, BorrowCorrespondenceError> {
    for (index, (_, candidate)) in loans.iter().enumerate() {
        if *candidate == loan {
            let mut proof = "mem-loan-id-head".to_string();
            for _ in 0..index {
                proof = format!("mem-loan-id-tail ({proof})");
            }
            return Ok(proof);
        }
    }
    Err(BorrowCorrespondenceError::InvalidTrace(format!(
        "loan {loan} is not active"
    )))
}

fn not_mem_loan_proof(
    loan: u64,
    loans: &[(u64, u64)],
) -> Result<String, BorrowCorrespondenceError> {
    match loans.split_first() {
        None => Ok("notMemLoanIdNil".into()),
        Some((head, tail)) => {
            if head.1 == loan {
                return Err(BorrowCorrespondenceError::InvalidTrace(format!(
                    "loan {loan} was already used"
                )));
            }
            Ok(format!(
                "notMemLoanIdConsNe ({}) ({})",
                neq_proof(loan, head.1)?,
                not_mem_loan_proof(loan, tail)?
            ))
        }
    }
}

fn no_active_loan_proof(
    id: u64,
    loans: &[(u64, u64)],
) -> Result<String, BorrowCorrespondenceError> {
    match loans.split_first() {
        None => Ok("no-active-loan-nil".into()),
        Some((head, tail)) => {
            if head.0 == id {
                return Err(BorrowCorrespondenceError::InvalidTrace(format!(
                    "resource {id} is actively borrowed"
                )));
            }
            Ok(format!(
                "no-active-loan-cons ({}) ({})",
                neq_proof(id, head.0)?,
                no_active_loan_proof(id, tail)?
            ))
        }
    }
}

fn mem_proof(id: u64, values: &[u64]) -> Result<String, BorrowCorrespondenceError> {
    for (index, value) in values.iter().enumerate() {
        if *value == id {
            let mut proof = "mem-head".to_string();
            for _ in 0..index {
                proof = format!("mem-tail ({proof})");
            }
            return Ok(proof);
        }
    }
    Err(BorrowCorrespondenceError::InvalidTrace(format!(
        "resource {id} is not allocated"
    )))
}

fn live_proof(id: u64, state: &BState) -> Result<String, BorrowCorrespondenceError> {
    Ok(format!(
        "({}, {})",
        mem_proof(id, &state.allocated)?,
        not_mem_proof(id, &state.deleted)?
    ))
}

fn b_at_proof(index: u64, ctx: &[ContextEntry]) -> String {
    if index == 0 {
        "b-at-zero".into()
    } else {
        format!("b-at-suc ({})", b_at_proof(index - 1, &ctx[1..]))
    }
}

fn different_proof(id: u64, result: BResult) -> Result<String, BorrowCorrespondenceError> {
    match result {
        BResult::Unit => Ok("b-diff-unit".into()),
        BResult::Handle(other) => Ok(format!("b-diff-handle ({})", neq_proof(id, other)?)),
    }
}

fn clean_lowering(
    original: BSlot,
    body_slot: BSlot,
    result: BResult,
    state: &BState,
) -> Result<(String, Option<BEvent>, BState), BorrowCorrespondenceError> {
    match (original, body_slot) {
        (BSlot::Owned(id), BSlot::Moved(moved)) if moved == id => {
            Ok(("b-clean-moved".into(), None, state.clone()))
        }
        (BSlot::Owned(id), BSlot::Deleted(deleted)) if deleted == id => {
            Ok(("b-clean-deleted".into(), None, state.clone()))
        }
        (BSlot::Owned(id), BSlot::Owned(owned)) if owned == id => match result {
            BResult::Handle(result_id) if result_id == id => {
                Ok(("b-clean-keep".into(), None, state.clone()))
            }
            _ => {
                if state.deleted.contains(&id) {
                    return Err(BorrowCorrespondenceError::InvalidTrace(format!(
                        "cannot drop deleted resource {id}"
                    )));
                }
                Ok((
                    format!(
                        "b-clean-drop ({}) ({}) ({})",
                        different_proof(id, result)?,
                        live_proof(id, state)?,
                        no_active_loan_proof(id, &state.active)?
                    ),
                    Some(BEvent::Drop(id)),
                    state.with_deleted(id),
                ))
            }
        },
        _ => Err(BorrowCorrespondenceError::InvalidTrace(
            "lowering cleanup slot mismatch".into(),
        )),
    }
}

fn discard_lowering(
    result: BResult,
    state: &BState,
) -> Result<(String, Option<BEvent>, BState), BorrowCorrespondenceError> {
    match result {
        BResult::Unit => Ok(("b-discard-unit".into(), None, state.clone())),
        BResult::Handle(id) => {
            if state.deleted.contains(&id) {
                return Err(BorrowCorrespondenceError::InvalidTrace(format!(
                    "cannot discard deleted resource {id}"
                )));
            }
            Ok((
                format!(
                    "b-discard-handle ({}) ({})",
                    live_proof(id, state)?,
                    no_active_loan_proof(id, &state.active)?
                ),
                Some(BEvent::Drop(id)),
                state.with_deleted(id),
            ))
        }
    }
}

fn render_bexpr_child(expression: &str) -> String {
    if expression == "b-unit" || expression == "b-new" {
        expression.to_string()
    } else {
        format!("({expression})")
    }
}

fn render_bresult(result: BResult) -> String {
    match result {
        BResult::Unit => "b-r-unit".into(),
        BResult::Handle(id) => format!("b-r-handle {}", nat(id)),
    }
}

fn no_borrow_result_proof(result: BResult) -> &'static str {
    match result {
        BResult::Unit => "b-no-borrow-unit",
        BResult::Handle(_) => "b-no-borrow-handle",
    }
}

fn accounted_proof(
    allowed: &[u64],
    allocated: &[u64],
    deleted: &[u64],
) -> Result<String, BorrowCorrespondenceError> {
    let Some((head, tail)) = allocated.split_first() else {
        return Ok("b-accounted-nil".into());
    };
    let rest = accounted_proof(allowed, tail, deleted)?;
    if allowed.contains(head) {
        Ok(format!(
            "b-accounted-allowed {{id = {}}} {{allowed = {}}} {{rest = {}}} {{deleted = {}}} ({}) ({rest})",
            nat(*head),
            render_nat_list(allowed),
            render_nat_list(tail),
            render_nat_list(deleted),
            mem_proof(*head, allowed)?
        ))
    } else if deleted.contains(head) {
        Ok(format!(
            "b-accounted-deleted {{id = {}}} {{allowed = {}}} {{rest = {}}} {{deleted = {}}} ({}) ({rest})",
            nat(*head),
            render_nat_list(allowed),
            render_nat_list(tail),
            render_nat_list(deleted),
            mem_proof(*head, deleted)?
        ))
    } else {
        Err(BorrowCorrespondenceError::InvalidTrace(format!(
            "allocated resource {head} is neither allowed nor deleted"
        )))
    }
}

fn end_loan_proof(
    loan: u64,
    loans: &[(u64, u64)],
) -> Result<(String, Vec<(u64, u64)>), BorrowCorrespondenceError> {
    for (index, (_, candidate)) in loans.iter().enumerate() {
        if *candidate == loan {
            let mut rest = loans.to_vec();
            rest.remove(index);
            let mut proof = "end-loan-head".to_string();
            for offset in 0..index {
                let previous = loans[index - offset - 1].1;
                proof = format!("end-loan-tail ({}) ({proof})", neq_proof(loan, previous)?);
            }
            return Ok((proof, rest));
        }
    }
    Err(BorrowCorrespondenceError::InvalidTrace(format!(
        "cannot end inactive loan {loan}"
    )))
}

fn lookup(
    ctx: &[ContextEntry],
    binding: BindingId,
) -> Result<(u64, BSlot), BorrowCorrespondenceError> {
    for (index, entry) in ctx.iter().enumerate() {
        if entry.binding == Some(binding) {
            return Ok((index as u64, entry.slot));
        }
    }
    Err(BorrowCorrespondenceError::InvalidTrace(format!(
        "binding {binding:?} is not in context"
    )))
}

fn update_slot(ctx: &mut [ContextEntry], index: u64, slot: BSlot) {
    ctx[index as usize].slot = slot;
}

fn encode_expr(
    typed: &TypedExpr,
    ctx: &[ContextEntry],
    state: &BState,
) -> Result<Encoded, BorrowCorrespondenceError> {
    match &typed.kind {
        TypedExprKind::Unit => Ok(Encoded {
            expression: "b-unit".into(),
            events: Vec::new(),
            result: BResult::Unit,
            final_state: state.clone(),
            final_ctx: ctx.to_vec(),
            lowering: "bl-unit".into(),
        }),
        TypedExprKind::NewHandle => {
            let id = state.next_id;
            let mut next = state.clone();
            next.next_id += 1;
            next.allocated.insert(0, id);
            let lowering = format!(
                "bl-new ({}) ({})",
                not_mem_proof(id, &state.allocated)?,
                not_mem_proof(id, &state.deleted)?
            );
            Ok(Encoded {
                expression: "b-new".into(),
                events: vec![BEvent::Allocate(id)],
                result: BResult::Handle(id),
                final_state: next,
                final_ctx: ctx.to_vec(),
                lowering,
            })
        }
        TypedExprKind::Let {
            binder,
            value,
            body,
            ..
        } => {
            if !matches!(value.kind, TypedExprKind::NewHandle) {
                return Err(unsupported(typed));
            }
            let value = encode_expr(value, ctx, state)?;
            let BResult::Handle(id) = value.result else {
                return Err(unsupported(typed));
            };
            let mut body_ctx = value.final_ctx.clone();
            body_ctx.insert(
                0,
                ContextEntry {
                    binding: Some(*binder),
                    slot: BSlot::Owned(id),
                },
            );
            let body = encode_expr(body, &body_ctx, &value.final_state)?;
            let mut final_ctx = body.final_ctx.clone();
            let body_slot = final_ctx
                .first()
                .ok_or_else(|| {
                    BorrowCorrespondenceError::InvalidTrace("let body lost its binding".into())
                })?
                .slot;
            final_ctx.remove(0);
            let (clean, drop_event, final_state) =
                clean_lowering(BSlot::Owned(id), body_slot, body.result, &body.final_state)?;
            let mut events = value.events;
            events.extend(body.events);
            if let Some(event) = drop_event {
                events.push(event);
            }
            let expression = format!(
                "b-let {} {}",
                render_bexpr_child(&value.expression),
                render_bexpr_child(&body.expression)
            );
            let lowering = format!(
                "bl-let ({}) b-let-handle ({}) (b-let-clean ({clean}))",
                value.lowering, body.lowering
            );
            Ok(Encoded {
                expression,
                events,
                result: body.result,
                final_state,
                final_ctx,
                lowering,
            })
        }
        TypedExprKind::Begin(exprs) => {
            if exprs.is_empty() {
                return Err(unsupported(typed));
            }
            encode_begin(exprs, ctx, state)
        }
        TypedExprKind::Move(binding) => {
            let (index, slot) = lookup(ctx, *binding)?;
            let BSlot::Owned(id) = slot else {
                return Err(unsupported(typed));
            };
            let mut final_ctx = ctx.to_vec();
            update_slot(&mut final_ctx, index, BSlot::Moved(id));
            let lowering = format!(
                "bl-move ({}) ({})",
                b_at_proof(index, ctx),
                live_proof(id, state)?
            );
            Ok(Encoded {
                expression: format!("b-move {}", nat(index)),
                events: Vec::new(),
                result: BResult::Handle(id),
                final_state: state.clone(),
                final_ctx,
                lowering,
            })
        }
        TypedExprKind::Delete(binding) => {
            let (index, slot) = lookup(ctx, *binding)?;
            let BSlot::Owned(id) = slot else {
                return Err(unsupported(typed));
            };
            if state.deleted.contains(&id) {
                return Err(BorrowCorrespondenceError::InvalidTrace(
                    "delete of deleted resource".into(),
                ));
            }
            let mut final_ctx = ctx.to_vec();
            update_slot(&mut final_ctx, index, BSlot::Deleted(id));
            let mut next = state.clone();
            next.deleted.insert(0, id);
            let lowering = format!(
                "bl-delete {{sf = {}}} ({}) ({}) ({})",
                render_state(&next),
                b_at_proof(index, ctx),
                live_proof(id, state)?,
                no_active_loan_proof(id, &state.active)?
            );
            Ok(Encoded {
                expression: format!("b-delete {}", nat(index)),
                events: vec![BEvent::Delete(id)],
                result: BResult::Unit,
                final_state: next,
                final_ctx,
                lowering,
            })
        }
        TypedExprKind::WithBorrow {
            owner,
            borrower,
            body,
            ..
        } => {
            let (owner_index, slot) = lookup(ctx, *owner)?;
            let BSlot::Owned(resource) = slot else {
                return Err(unsupported(typed));
            };
            if state.deleted.contains(&resource) {
                return Err(BorrowCorrespondenceError::InvalidTrace(
                    "borrow of deleted resource".into(),
                ));
            }
            let loan = state.next_loan;
            let mut started = state.clone();
            started.next_loan += 1;
            started.active.insert(0, (resource, loan));
            started.seen.insert(0, (resource, loan));
            let mut body_ctx = ctx.to_vec();
            body_ctx.insert(
                0,
                ContextEntry {
                    binding: Some(*borrower),
                    slot: BSlot::Borrowed { resource, loan },
                },
            );
            let body = encode_expr(body, &body_ctx, &started)?;
            let mut final_ctx = body.final_ctx.clone();
            if final_ctx.first().map(|entry| entry.slot) != Some(BSlot::Borrowed { resource, loan })
            {
                return Err(BorrowCorrespondenceError::InvalidTrace(
                    "borrow body lost its borrower binding".into(),
                ));
            }
            final_ctx.remove(0);
            let mut ended = body.final_state.clone();
            let (_, active) = end_loan_proof(loan, &ended.active)?;
            let end_proof = mem_loan_proof(loan, &ended.active)?;
            ended.active = active;
            let mut events = vec![BEvent::BorrowStart(resource, loan)];
            events.extend(body.events);
            events.push(BEvent::BorrowEnd(resource, loan));
            let expression = format!(
                "b-with-borrow {} {} {}",
                nat(owner_index),
                nat(loan),
                render_bexpr_child(&body.expression)
            );
            let lowering = format!(
                "bl-with-borrow {{sf = {}}} {{t2 = (cons (borrow-end {} {}) nil)}} ({}) ({}) eq-refl ({}) ({}) ({}) ({})",
                render_state(&ended),
                nat(resource),
                nat(loan),
                b_at_proof(owner_index, ctx),
                live_proof(resource, state)?,
                not_mem_loan_proof(loan, &state.seen)?,
                no_borrow_result_proof(body.result),
                body.lowering,
                end_proof
            );
            Ok(Encoded {
                expression,
                events,
                result: body.result,
                final_state: ended,
                final_ctx,
                lowering,
            })
        }
        TypedExprKind::Read(binding) => {
            let (index, slot) = lookup(ctx, *binding)?;
            let BSlot::Borrowed { resource, loan } = slot else {
                return Err(unsupported(typed));
            };
            let active = mem_loan_proof(loan, &state.active)?;
            Ok(Encoded {
                expression: format!("b-read {}", nat(index)),
                events: vec![BEvent::BorrowRead(resource, loan)],
                result: BResult::Unit,
                final_state: state.clone(),
                final_ctx: ctx.to_vec(),
                lowering: format!(
                    "bl-read ({}) ({}) ({active})",
                    b_at_proof(index, ctx),
                    live_proof(resource, state)?
                ),
            })
        }
        _ => Err(unsupported(typed)),
    }
}

fn encode_begin(
    exprs: &[TypedExpr],
    ctx: &[ContextEntry],
    state: &BState,
) -> Result<Encoded, BorrowCorrespondenceError> {
    if exprs.len() == 1 {
        return encode_expr(&exprs[0], ctx, state);
    }
    let first = encode_expr(&exprs[0], ctx, state)?;
    let (discard, drop_event, discarded_state) =
        discard_lowering(first.result, &first.final_state)?;
    let rest = encode_begin(&exprs[1..], &first.final_ctx, &discarded_state)?;
    let mut events = first.events;
    if let Some(event) = drop_event {
        events.push(event);
    }
    events.extend(rest.events);
    let expression = format!(
        "b-begin {} {}",
        render_bexpr_child(&first.expression),
        render_bexpr_child(&rest.expression)
    );
    let lowering = format!(
        "bl-begin ({}) ({discard}) ({})",
        first.lowering, rest.lowering
    );
    Ok(Encoded {
        expression,
        events,
        result: rest.result,
        final_state: rest.final_state,
        final_ctx: rest.final_ctx,
        lowering,
    })
}

fn prove_events(
    state: &BState,
    events: &[BEvent],
) -> Result<(String, BState), BorrowCorrespondenceError> {
    let Some((event, rest)) = events.split_first() else {
        return Ok(("bts-nil".into(), state.clone()));
    };
    let (proof, next) = match event {
        BEvent::Allocate(id) => {
            let mut next = state.clone();
            next.next_id += 1;
            next.allocated.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (format!("bts-allocate ({ih})"), final_state)
        }
        BEvent::Delete(id) => {
            let not_mem = not_mem_proof(*id, &state.deleted)?;
            let no_active = no_active_loan_proof(*id, &state.active)?;
            let mem_allocated = mem_proof(*id, &state.allocated)?;
            let mut next = state.clone();
            next.deleted.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-delete ({mem_allocated}) ({not_mem}) ({no_active}) ({ih})"),
                final_state,
            )
        }
        BEvent::Drop(id) => {
            let not_mem = not_mem_proof(*id, &state.deleted)?;
            let no_active = no_active_loan_proof(*id, &state.active)?;
            let mem_allocated = mem_proof(*id, &state.allocated)?;
            let mut next = state.clone();
            next.deleted.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-drop ({mem_allocated}) ({not_mem}) ({no_active}) ({ih})"),
                final_state,
            )
        }
        BEvent::BorrowStart(resource, loan) => {
            let mem_allocated = mem_proof(*resource, &state.allocated)?;
            let not_deleted = not_mem_proof(*resource, &state.deleted)?;
            let not_seen = not_mem_loan_proof(*loan, &state.seen)?;
            let mut next = state.clone();
            next.next_loan += 1;
            next.active.insert(0, (*resource, *loan));
            next.seen.insert(0, (*resource, *loan));
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-start ({mem_allocated}) ({not_deleted}) ({not_seen}) ({ih})"),
                final_state,
            )
        }
        BEvent::BorrowEnd(_, loan) => {
            let (_, active) = end_loan_proof(*loan, &state.active)?;
            let ended = mem_loan_proof(*loan, &state.active)?;
            let mut next = state.clone();
            next.active = active;
            let (ih, final_state) = prove_events(&next, rest)?;
            (format!("bts-end ({ended}) ({ih})"), final_state)
        }
        BEvent::BorrowRead(resource, loan) => {
            let not_deleted = not_mem_proof(*resource, &state.deleted)?;
            let active = mem_loan_proof(*loan, &state.active)?;
            let (ih, final_state) = prove_events(state, rest)?;
            (
                format!("bts-read ({not_deleted}) ({active}) ({ih})"),
                final_state,
            )
        }
    };
    Ok((proof, next))
}

pub fn encode_borrow_correspondence(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<BorrowCorrespondenceManifest, BorrowCorrespondenceError> {
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir)
        .map_err(|error| BorrowCorrespondenceError::Coverage(error.to_string()))?;
    let encoded = encode_expr(typed, &[], &BState::initial())?;
    if !encoded.final_ctx.is_empty() {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "closed program leaked a context".into(),
        ));
    }
    if !encoded.final_state.active.is_empty() {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "closed program leaked an active loan".into(),
        ));
    }
    let (proof, proved_final) = prove_events(&BState::initial(), &encoded.events)?;
    if proved_final != encoded.final_state {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "proof final state differs from encoded final state".into(),
        ));
    }
    Ok(BorrowCorrespondenceManifest {
        typed_ir_digest: digest_typed(typed),
        ownership_ir_digest: digest_ownership(&ir),
        specification_digest: specification_digest(contract),
        coverage_digest: digest_coverage(&coverage),
        trace: render_list(
            &encoded
                .events
                .iter()
                .map(|event| event.render())
                .collect::<Vec<_>>(),
        ),
        final_state: render_state(&encoded.final_state),
        proof,
        theorem_name: BORROW_CORRESPONDENCE_THEOREM.into(),
    })
}

pub fn encode_borrow_lowering(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<BorrowLowerManifest, BorrowCorrespondenceError> {
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir)
        .map_err(|error| BorrowCorrespondenceError::Coverage(error.to_string()))?;
    let encoded = encode_expr(typed, &[], &BState::initial())?;
    if !encoded.final_ctx.is_empty() {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "closed program leaked a context".into(),
        ));
    }
    if !encoded.final_state.active.is_empty() {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "closed program leaked an active loan".into(),
        ));
    }
    let (_, proved_final) = prove_events(&BState::initial(), &encoded.events)?;
    if proved_final != encoded.final_state {
        return Err(BorrowCorrespondenceError::InvalidTrace(
            "lowering final state differs from trace final state".into(),
        ));
    }
    let allowed = match encoded.result {
        BResult::Unit => Vec::new(),
        BResult::Handle(id) => vec![id],
    };
    let accounting = accounted_proof(
        &allowed,
        &encoded.final_state.allocated,
        &encoded.final_state.deleted,
    )?;
    Ok(BorrowLowerManifest {
        typed_ir_digest: digest_typed(typed),
        ownership_ir_digest: digest_ownership(&ir),
        specification_digest: specification_digest(contract),
        coverage_digest: digest_coverage(&coverage),
        expression: encoded.expression,
        trace: render_list(
            &encoded
                .events
                .iter()
                .map(|event| event.render())
                .collect::<Vec<_>>(),
        ),
        result: render_bresult(encoded.result),
        final_state: render_state(&encoded.final_state),
        lowering: encoded.lowering,
        accounting,
        theorem_name: BORROW_LOWERING_THEOREM.into(),
    })
}

fn nat_list(digest: Digest) -> String {
    let mut output = String::from("nil");
    for byte in digest.iter().rev() {
        output = format!("(cons {} {output})", byte);
    }
    output
}

pub fn emit_borrow_correspondence_proof(
    base_source: &str,
    manifest: &BorrowCorrespondenceManifest,
) -> String {
    format!(
        r#"{base_source}

-- Canonical tipo borrow-trace correspondence.
abbrev tipoProgramCommitment : ProgramCommitment
tipoProgramCommitment =
  mk-program-commitment {typed} {ownership} {specification} {coverage}

abbrev tipoBorrowTrace : List BEvent
tipoBorrowTrace = {trace}

abbrev tipoBorrowFinal : BState
tipoBorrowFinal = {final_state}

tipoBorrowTraceSafe : BorrowTraceSafeFrom bInitial tipoBorrowTrace tipoBorrowFinal
unfolding removeLoanId removeLoanIdCons eqDec eqDecSuc
tipoBorrowTraceSafe =
  {proof}

tipoBorrowSemanticSafety :
  CommittedBorrowSemanticSafety tipoProgramCommitment tipoBorrowTrace tipoBorrowFinal
tipoBorrowSemanticSafety =
  committed-borrow-semantic-safe
    tipoBorrowTraceSafe
    (borrowTraceSafeSound tipoBorrowTraceSafe)
    no-active-loans-nil
"#,
        typed = nat_list(manifest.typed_ir_digest),
        ownership = nat_list(manifest.ownership_ir_digest),
        specification = nat_list(manifest.specification_digest),
        coverage = nat_list(manifest.coverage_digest),
        trace = manifest.trace,
        final_state = manifest.final_state,
        proof = manifest.proof,
    )
}

pub fn borrow_correspondence_source_digest(source: &str) -> Digest {
    Sha256::digest(source.as_bytes()).into()
}

pub fn check_borrow_correspondence_source(
    typed: &TypedExpr,
    contract: &Contract,
    base_source: &str,
    theorem: &str,
    proof_source: &str,
) -> Result<BorrowCorrespondenceManifest, BorrowCorrespondenceError> {
    if theorem != BORROW_CORRESPONDENCE_THEOREM {
        return Err(BorrowCorrespondenceError::TheoremMismatch);
    }
    let manifest = encode_borrow_correspondence(typed, contract)?;
    let expected = emit_borrow_correspondence_proof(base_source, &manifest);
    if proof_source != expected {
        return Err(BorrowCorrespondenceError::ProofSourceMismatch);
    }
    Ok(manifest)
}

pub fn emit_borrow_lowering_proof(base_source: &str, manifest: &BorrowLowerManifest) -> String {
    format!(
        r#"{base_source}

-- Canonical tipo borrow-aware lowering.
abbrev tipoProgramCommitment : ProgramCommitment
tipoProgramCommitment =
  mk-program-commitment {typed} {ownership} {specification} {coverage}

abbrev tipoBorrowExpr : BExpr
tipoBorrowExpr = {expression}
abbrev tipoBorrowTrace : List BEvent
tipoBorrowTrace = {trace}
abbrev tipoBorrowResult : BVal
tipoBorrowResult = {result}
abbrev tipoBorrowFinal : BState
tipoBorrowFinal = {final_state}

tipoBorrowLower :
  BorrowLower nil tipoBorrowExpr bInitial tipoBorrowTrace tipoBorrowResult tipoBorrowFinal nil
unfolding append setAtB removeLoanId removeLoanIdCons eqDec eqDecSuc
tipoBorrowLower =
  {lowering}

tipoBorrowTraceSafe :
  BorrowTraceSafeFrom bInitial tipoBorrowTrace tipoBorrowFinal
tipoBorrowTraceSafe =
  borrowLowerTraceSafe tipoBorrowLower

tipoBorrowResultLive : BLiveRVal tipoBorrowResult tipoBorrowFinal
tipoBorrowResultLive =
  borrowLowerResultLive tipoBorrowLower

tipoBorrowAccountedEvidence :
  BAccounted (escapeB tipoBorrowResult) tipoBorrowFinal.allocated tipoBorrowFinal.deleted
unfolding escapeB
tipoBorrowAccountedEvidence =
  {accounting}

tipoBorrowAccounted :
  BAccounted (escapeB tipoBorrowResult) tipoBorrowFinal.allocated tipoBorrowFinal.deleted
unfolding ownedIdsB escapeB append
tipoBorrowAccounted =
  borrowLowerAccounted b-accounted-nil tipoBorrowLower

tipoBorrowLowerSemanticSafety :
  CommittedBorrowLowerSemanticSafety
    tipoProgramCommitment tipoBorrowExpr tipoBorrowTrace tipoBorrowResult tipoBorrowFinal
tipoBorrowLowerSemanticSafety =
  committed-borrow-lower-safe
    tipoBorrowLower
    tipoBorrowTraceSafe
    no-active-loans-nil
    tipoBorrowResultLive
    tipoBorrowAccounted
    (borrowLowerExecutes tipoBorrowLower)
"#,
        typed = nat_list(manifest.typed_ir_digest),
        ownership = nat_list(manifest.ownership_ir_digest),
        specification = nat_list(manifest.specification_digest),
        coverage = nat_list(manifest.coverage_digest),
        expression = manifest.expression,
        trace = manifest.trace,
        result = manifest.result,
        final_state = manifest.final_state,
        lowering = manifest.lowering,
        accounting = manifest.accounting,
    )
}

pub fn borrow_lowering_source_digest(source: &str) -> Digest {
    Sha256::digest(source.as_bytes()).into()
}

pub fn check_borrow_lowering_source(
    typed: &TypedExpr,
    contract: &Contract,
    base_source: &str,
    theorem: &str,
    proof_source: &str,
) -> Result<BorrowLowerManifest, BorrowCorrespondenceError> {
    if theorem != BORROW_LOWERING_THEOREM {
        return Err(BorrowCorrespondenceError::TheoremMismatch);
    }
    let manifest = encode_borrow_lowering(typed, contract)?;
    let expected = emit_borrow_lowering_proof(base_source, &manifest);
    if proof_source != expected {
        return Err(BorrowCorrespondenceError::ProofSourceMismatch);
    }
    Ok(manifest)
}
