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
    allocated: Vec<u64>,
    deleted: Vec<u64>,
    active: Vec<(u64, u64)>,
    seen: Vec<(u64, u64)>,
}

impl BState {
    fn initial() -> Self {
        Self {
            allocated: Vec::new(),
            deleted: Vec::new(),
            active: Vec::new(),
            seen: Vec::new(),
        }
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
    events: Vec<BEvent>,
    result: BResult,
    final_state: BState,
    final_ctx: Vec<ContextEntry>,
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
        "record bInitial {{ allocated = {}; deleted = {}; active = {}; seen = {} }}",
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

fn drop_resource(id: u64, state: &BState) -> Result<(BEvent, BState), BorrowCorrespondenceError> {
    if state.deleted.contains(&id) {
        return Err(BorrowCorrespondenceError::InvalidTrace(format!(
            "cannot drop deleted resource {id}"
        )));
    }
    let mut next = state.clone();
    next.deleted.insert(0, id);
    Ok((BEvent::Drop(id), next))
}

fn drop_result(
    result: BResult,
    state: &BState,
) -> Result<(Option<BEvent>, BState), BorrowCorrespondenceError> {
    match result {
        BResult::Unit => Ok((None, state.clone())),
        BResult::Handle(id) => {
            let (event, next) = drop_resource(id, state)?;
            Ok((Some(event), next))
        }
    }
}

fn encode_expr(
    typed: &TypedExpr,
    ctx: &[ContextEntry],
    state: &BState,
) -> Result<Encoded, BorrowCorrespondenceError> {
    match &typed.kind {
        TypedExprKind::Unit => Ok(Encoded {
            events: Vec::new(),
            result: BResult::Unit,
            final_state: state.clone(),
            final_ctx: ctx.to_vec(),
        }),
        TypedExprKind::NewHandle => {
            let id = state.allocated.len() as u64;
            let mut next = state.clone();
            next.allocated.insert(0, id);
            Ok(Encoded {
                events: vec![BEvent::Allocate(id)],
                result: BResult::Handle(id),
                final_state: next,
                final_ctx: ctx.to_vec(),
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
            let (drop_event, final_state) = match body_slot {
                BSlot::Moved(_) | BSlot::Deleted(_) => (None, body.final_state.clone()),
                BSlot::Owned(owned) if owned == id => match body.result {
                    BResult::Handle(result_id) if result_id == id => {
                        (None, body.final_state.clone())
                    }
                    _ => {
                        let (event, next) = drop_resource(id, &body.final_state)?;
                        (Some(event), next)
                    }
                },
                _ => {
                    return Err(BorrowCorrespondenceError::InvalidTrace(
                        "let cleanup slot mismatch".into(),
                    ))
                }
            };
            let mut events = value.events;
            events.extend(body.events);
            if let Some(event) = drop_event {
                events.push(event);
            }
            Ok(Encoded {
                events,
                result: body.result,
                final_state,
                final_ctx,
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
            Ok(Encoded {
                events: Vec::new(),
                result: BResult::Handle(id),
                final_state: state.clone(),
                final_ctx,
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
            Ok(Encoded {
                events: vec![BEvent::Delete(id)],
                result: BResult::Unit,
                final_state: next,
                final_ctx,
            })
        }
        TypedExprKind::WithBorrow {
            owner,
            borrower,
            body,
            ..
        } => {
            let (_, slot) = lookup(ctx, *owner)?;
            let BSlot::Owned(resource) = slot else {
                return Err(unsupported(typed));
            };
            if state.deleted.contains(&resource) {
                return Err(BorrowCorrespondenceError::InvalidTrace(
                    "borrow of deleted resource".into(),
                ));
            }
            let loan = state.seen.len() as u64;
            let mut started = state.clone();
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
            let index = ended
                .active
                .iter()
                .position(|(_, candidate)| *candidate == loan)
                .ok_or_else(|| {
                    BorrowCorrespondenceError::InvalidTrace(format!(
                        "cannot end inactive loan {loan}"
                    ))
                })?;
            ended.active.remove(index);
            let mut events = vec![BEvent::BorrowStart(resource, loan)];
            events.extend(body.events);
            events.push(BEvent::BorrowEnd(resource, loan));
            Ok(Encoded {
                events,
                result: body.result,
                final_state: ended,
                final_ctx,
            })
        }
        TypedExprKind::Read(binding) => {
            let (_, slot) = lookup(ctx, *binding)?;
            let BSlot::Borrowed { resource, loan } = slot else {
                return Err(unsupported(typed));
            };
            if !state.active.iter().any(|(_, candidate)| *candidate == loan) {
                return Err(BorrowCorrespondenceError::InvalidTrace(
                    "read of inactive loan".into(),
                ));
            }
            Ok(Encoded {
                events: vec![BEvent::BorrowRead(resource, loan)],
                result: BResult::Unit,
                final_state: state.clone(),
                final_ctx: ctx.to_vec(),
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
    let (drop_event, discarded_state) = drop_result(first.result, &first.final_state)?;
    let rest = encode_begin(&exprs[1..], &first.final_ctx, &discarded_state)?;
    let mut events = first.events;
    if let Some(event) = drop_event {
        events.push(event);
    }
    events.extend(rest.events);
    Ok(Encoded {
        events,
        result: rest.result,
        final_state: rest.final_state,
        final_ctx: rest.final_ctx,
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
            next.allocated.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (format!("bts-allocate ({ih})"), final_state)
        }
        BEvent::Delete(id) => {
            let not_mem = not_mem_proof(*id, &state.deleted)?;
            let no_active = no_active_loan_proof(*id, &state.active)?;
            let mut next = state.clone();
            next.deleted.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-delete ({not_mem}) ({no_active}) ({ih})"),
                final_state,
            )
        }
        BEvent::Drop(id) => {
            let not_mem = not_mem_proof(*id, &state.deleted)?;
            let no_active = no_active_loan_proof(*id, &state.active)?;
            let mut next = state.clone();
            next.deleted.insert(0, *id);
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-drop ({not_mem}) ({no_active}) ({ih})"),
                final_state,
            )
        }
        BEvent::BorrowStart(resource, loan) => {
            let not_deleted = not_mem_proof(*resource, &state.deleted)?;
            let not_seen = not_mem_loan_proof(*loan, &state.seen)?;
            let mut next = state.clone();
            next.active.insert(0, (*resource, *loan));
            next.seen.insert(0, (*resource, *loan));
            let (ih, final_state) = prove_events(&next, rest)?;
            (
                format!("bts-start ({not_deleted}) ({not_seen}) ({ih})"),
                final_state,
            )
        }
        BEvent::BorrowEnd(_, loan) => {
            let (ended, active) = end_loan_proof(*loan, &state.active)?;
            let mut next = state.clone();
            next.active = active;
            let (ih, final_state) = prove_events(&next, rest)?;
            (format!("bts-end ({ended}) ({ih})"), final_state)
        }
        BEvent::BorrowRead(_, loan) => {
            let active = mem_loan_proof(*loan, &state.active)?;
            let (ih, final_state) = prove_events(state, rest)?;
            (format!("bts-read ({active}) ({ih})"), final_state)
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
