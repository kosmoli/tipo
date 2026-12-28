use std::fmt;

use serde::Serialize;
use sha2::{Digest as Sha2Digest, Sha256};

use crate::certificate::{digest_coverage, digest_ownership, digest_typed, Digest};
use crate::contract::{specification_digest, Contract};
use crate::coverage::check_coverage_expr;
use crate::lower::lower_typed;
use crate::resolve::BindingId;
use crate::typecheck::{TypedExpr, TypedExprKind};

pub const CORRESPONDENCE_THEOREM: &str = "tipoSemanticSafety";

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CorrespondenceManifest {
    pub typed_ir_digest: Digest,
    pub ownership_ir_digest: Digest,
    pub specification_digest: Digest,
    pub coverage_digest: Digest,
    pub expression: String,
    pub ops: String,
    pub result: String,
    pub final_state: String,
    pub lowering: String,
    pub accounting: String,
    pub theorem_name: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CorrespondenceError {
    UnsupportedExpression(String),
    TheoremMismatch,
    ProofSourceMismatch,
    Coverage(String),
}

impl fmt::Display for CorrespondenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CorrespondenceError::UnsupportedExpression(message) => {
                write!(f, "unsupported correspondence expression: {message}")
            }
            CorrespondenceError::TheoremMismatch => write!(f, "correspondence theorem mismatch"),
            CorrespondenceError::ProofSourceMismatch => write!(f, "proof source mismatch"),
            CorrespondenceError::Coverage(message) => write!(f, "coverage failure: {message}"),
        }
    }
}

impl std::error::Error for CorrespondenceError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Owned(u64),
    Moved(u64),
    Deleted(u64),
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ContextEntry {
    binding: Option<BindingId>,
    slot: Slot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct StateModel {
    next: u64,
    allocated: Vec<u64>,
    deleted: Vec<u64>,
}

impl StateModel {
    fn initial() -> Self {
        Self {
            next: 0,
            allocated: Vec::new(),
            deleted: Vec::new(),
        }
    }

    fn with_deleted(&self, id: u64) -> Self {
        let mut state = self.clone();
        state.deleted.insert(0, id);
        state
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RVal {
    Unit,
    Handle(u64),
}

#[derive(Clone, Debug)]
struct Encoded {
    expression: String,
    ops: Vec<String>,
    result: RVal,
    final_state: StateModel,
    final_ctx: Vec<ContextEntry>,
    lowering: String,
}

fn unsupported(typed: &TypedExpr) -> CorrespondenceError {
    CorrespondenceError::UnsupportedExpression(format!("{:?}", typed.kind))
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
    let rendered: Vec<String> = items.iter().map(|id| id.to_string()).collect();
    render_list(&rendered)
}

fn render_state(state: &StateModel) -> String {
    if state.next == 0 && state.allocated.is_empty() && state.deleted.is_empty() {
        return "initial".into();
    }
    if state.next == 1 && state.allocated == [0] && state.deleted.is_empty() {
        return "state1".into();
    }
    if state.next == 1 && state.allocated == [0] && state.deleted == [0] {
        return "state2".into();
    }
    format!(
        "record initial {{ nextId = {}; allocated = {}; deleted = {} }}",
        state.next,
        render_nat_list(&state.allocated),
        render_nat_list(&state.deleted)
    )
}

fn render_result(result: RVal) -> String {
    match result {
        RVal::Unit => "r-unit".into(),
        RVal::Handle(id) => format!("r-handle {}", nat_literal(id)),
    }
}

fn render_ops(ops: &[String]) -> String {
    render_list(ops)
}

fn render_expr_child(expression: &str) -> String {
    if expression == "e-unit" || expression == "e-new" {
        expression.to_string()
    } else {
        format!("({expression})")
    }
}

fn nat_literal(value: u64) -> String {
    if value == 0 {
        "zero".into()
    } else {
        format!("(suc {})", nat_literal(value - 1))
    }
}

fn neq_proof(left: u64, right: u64) -> Result<String, CorrespondenceError> {
    if left == right {
        return Err(CorrespondenceError::UnsupportedExpression(
            "cannot prove equality of identical resource IDs".into(),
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

fn not_mem_proof(id: u64, values: &[u64]) -> Result<String, CorrespondenceError> {
    match values.split_first() {
        None => Ok("λ mem. elim mem [ ]".into()),
        Some((head, tail)) => {
            if *head == id {
                return Err(CorrespondenceError::UnsupportedExpression(format!(
                    "resource {id} is unexpectedly present in deletion history"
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

fn mem_proof(id: u64, values: &[u64]) -> Result<String, CorrespondenceError> {
    for (index, value) in values.iter().enumerate() {
        if *value == id {
            let mut proof = "mem-head".to_string();
            for _ in 0..index {
                proof = format!("mem-tail ({proof})");
            }
            return Ok(proof);
        }
    }
    Err(CorrespondenceError::UnsupportedExpression(format!(
        "resource {id} is not allocated"
    )))
}

fn below_proof(id: u64, limit: u64) -> Result<String, CorrespondenceError> {
    if id >= limit {
        return Err(CorrespondenceError::UnsupportedExpression(format!(
            "resource {id} is not below {limit}"
        )));
    }
    if id + 1 == limit {
        Ok(format!("belowSelfSuc {id}"))
    } else {
        Ok(format!(
            "belowMonoSuc _ _ ({})",
            below_proof(id, limit - 1)?
        ))
    }
}

fn all_below_proof(limit: u64, values: &[u64]) -> Result<String, CorrespondenceError> {
    match values.split_first() {
        None => Ok("all-below-nil".into()),
        Some((head, tail)) => Ok(format!(
            "all-below-cons ({}) ({})",
            below_proof(*head, limit)?,
            all_below_proof(limit, tail)?
        )),
    }
}

fn fresh_proof(state: &StateModel) -> Result<String, CorrespondenceError> {
    Ok(format!(
        "(allBelowNotMemSelf _ ({}), allBelowNotMemSelf _ ({}))",
        all_below_proof(state.next, &state.allocated)?,
        all_below_proof(state.next, &state.deleted)?
    ))
}

fn live_proof(id: u64, state: &StateModel) -> Result<String, CorrespondenceError> {
    Ok(format!(
        "({}, {})",
        mem_proof(id, &state.allocated)?,
        not_mem_proof(id, &state.deleted)?
    ))
}

fn at_proof(index: u64, ctx: &[ContextEntry]) -> Result<String, CorrespondenceError> {
    if index == 0 {
        return Ok("at-zero".into());
    }
    let tail = ctx.get(1..).ok_or_else(|| {
        CorrespondenceError::UnsupportedExpression("context index out of range".into())
    })?;
    Ok(format!("at-suc ({})", at_proof(index - 1, tail)?))
}

fn different_proof(id: u64, result: RVal) -> Result<String, CorrespondenceError> {
    match result {
        RVal::Unit => Ok("diff-unit".into()),
        RVal::Handle(other) => Ok(format!("diff-handle ({})", neq_proof(other, id)?)),
    }
}

fn accounted_proof(
    allowed: &[u64],
    allocated: &[u64],
    deleted: &[u64],
) -> Result<String, CorrespondenceError> {
    let Some((head, tail)) = allocated.split_first() else {
        return Ok("accounted-nil".into());
    };
    let rest = accounted_proof(allowed, tail, deleted)?;
    if allowed.contains(head) {
        Ok(format!(
            "accounted-allowed {{id = {head}}} {{allowed = {}}} {{rest = {}}} {{deleted = {}}} ({}) ({rest})",
            render_nat_list(allowed),
            render_nat_list(tail),
            render_nat_list(deleted),
            mem_proof(*head, allowed)?
        ))
    } else if deleted.contains(head) {
        Ok(format!(
            "accounted-deleted {{id = {head}}} {{allowed = {}}} {{rest = {}}} {{deleted = {}}} ({}) ({rest})",
            render_nat_list(allowed),
            render_nat_list(tail),
            render_nat_list(deleted),
            mem_proof(*head, deleted)?
        ))
    } else {
        Err(CorrespondenceError::UnsupportedExpression(format!(
            "allocated resource {head} is neither allowed nor deleted"
        )))
    }
}

fn discard_result(
    result: RVal,
    state: &StateModel,
) -> Result<(String, Vec<String>, StateModel), CorrespondenceError> {
    match result {
        RVal::Unit => Ok(("discard-unit".into(), Vec::new(), state.clone())),
        RVal::Handle(id) => {
            if state.deleted.contains(&id) {
                return Err(CorrespondenceError::UnsupportedExpression(format!(
                    "cannot discard deleted resource {id}"
                )));
            }
            Ok((
                format!("discard-handle ({})", live_proof(id, state)?),
                vec![format!("free implicit-drop {}", nat_literal(id))],
                state.with_deleted(id),
            ))
        }
    }
}

fn clean_result(
    original: Slot,
    body_slot: Slot,
    result: RVal,
    state: &StateModel,
) -> Result<(String, Vec<String>, StateModel), CorrespondenceError> {
    match (original, body_slot) {
        (Slot::Owned(id), Slot::Moved(moved)) if moved == id => {
            Ok(("clean-moved".into(), Vec::new(), state.clone()))
        }
        (Slot::Owned(id), Slot::Deleted(deleted)) if deleted == id => {
            Ok(("clean-deleted".into(), Vec::new(), state.clone()))
        }
        (Slot::Owned(id), Slot::Owned(owned)) if owned == id => match result {
            RVal::Handle(result_id) if result_id == id => {
                Ok(("clean-keep eq-refl".into(), Vec::new(), state.clone()))
            }
            _ => {
                if state.deleted.contains(&id) {
                    return Err(CorrespondenceError::UnsupportedExpression(format!(
                        "cannot drop deleted resource {id}"
                    )));
                }
                Ok((
                    format!(
                        "clean-drop ({}) ({})",
                        different_proof(id, result)?,
                        live_proof(id, state)?
                    ),
                    vec![format!("free implicit-drop {}", nat_literal(id))],
                    state.with_deleted(id),
                ))
            }
        },
        _ => Err(CorrespondenceError::UnsupportedExpression(
            "cleanup slot does not match the allocated binding".into(),
        )),
    }
}

fn lookup_binding(
    ctx: &[ContextEntry],
    binding: BindingId,
) -> Result<(u64, Slot), CorrespondenceError> {
    for (index, entry) in ctx.iter().enumerate() {
        if entry.binding == Some(binding) {
            return Ok((index as u64, entry.slot));
        }
    }
    Err(CorrespondenceError::UnsupportedExpression(format!(
        "binding {binding:?} is not in the resource context"
    )))
}

fn update_slot(ctx: &mut [ContextEntry], index: u64, slot: Slot) {
    ctx[index as usize].slot = slot;
}

fn encode_expr(
    typed: &TypedExpr,
    ctx: &[ContextEntry],
    state: &StateModel,
) -> Result<Encoded, CorrespondenceError> {
    match &typed.kind {
        TypedExprKind::Unit => Ok(Encoded {
            expression: "e-unit".into(),
            ops: Vec::new(),
            result: RVal::Unit,
            final_state: state.clone(),
            final_ctx: ctx.to_vec(),
            lowering: "lower-unit".into(),
        }),
        TypedExprKind::NewHandle => {
            let id = state.next;
            let mut final_state = state.clone();
            final_state.next += 1;
            final_state.allocated.insert(0, id);
            Ok(Encoded {
                expression: "e-new".into(),
                ops: vec!["alloc".into()],
                result: RVal::Handle(id),
                final_state,
                final_ctx: ctx.to_vec(),
                lowering: format!("lower-new {}", fresh_proof(state)?),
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
            let RVal::Handle(id) = value.result else {
                return Err(unsupported(typed));
            };
            let mut body_ctx = value.final_ctx.clone();
            body_ctx.insert(
                0,
                ContextEntry {
                    binding: Some(*binder),
                    slot: Slot::Owned(id),
                },
            );
            let body = encode_expr(body, &body_ctx, &value.final_state)?;
            let mut final_ctx = body.final_ctx.clone();
            let body_entry = final_ctx.first().ok_or_else(|| {
                CorrespondenceError::UnsupportedExpression("let body lost its binding".into())
            })?;
            let body_slot = body_entry.slot;
            final_ctx.remove(0);
            let (clean, cleanup_ops, final_state) =
                clean_result(Slot::Owned(id), body_slot, body.result, &body.final_state)?;
            let mut ops = value.ops;
            ops.extend(body.ops);
            ops.extend(cleanup_ops);
            Ok(Encoded {
                expression: format!(
                    "e-let {} {}",
                    render_expr_child(&value.expression),
                    render_expr_child(&body.expression)
                ),
                ops,
                result: body.result,
                final_state,
                final_ctx,
                lowering: format!(
                    "lower-let\n    ({})\n    ({})\n    ({clean})",
                    value.lowering, body.lowering
                ),
            })
        }
        TypedExprKind::Begin(exprs) => {
            if exprs.is_empty() {
                return Err(unsupported(typed));
            }
            encode_begin(exprs, ctx, state)
        }
        TypedExprKind::Move(binding) => {
            let (index, slot) = lookup_binding(ctx, *binding)?;
            let Slot::Owned(id) = slot else {
                return Err(unsupported(typed));
            };
            let mut final_ctx = ctx.to_vec();
            update_slot(&mut final_ctx, index, Slot::Moved(id));
            Ok(Encoded {
                expression: format!("e-move {}", nat_literal(index)),
                ops: Vec::new(),
                result: RVal::Handle(id),
                final_state: state.clone(),
                final_ctx,
                lowering: format!(
                    "lower-move ({}) ({})",
                    at_proof(index, ctx)?,
                    live_proof(id, state)?
                ),
            })
        }
        TypedExprKind::Delete(binding) => {
            let (index, slot) = lookup_binding(ctx, *binding)?;
            let Slot::Owned(id) = slot else {
                return Err(unsupported(typed));
            };
            let mut final_ctx = ctx.to_vec();
            update_slot(&mut final_ctx, index, Slot::Deleted(id));
            Ok(Encoded {
                expression: format!("e-delete {}", nat_literal(index)),
                ops: vec![format!("free explicit-delete {}", nat_literal(id))],
                result: RVal::Unit,
                final_state: state.with_deleted(id),
                final_ctx,
                lowering: format!(
                    "lower-delete ({}) ({})",
                    at_proof(index, ctx)?,
                    live_proof(id, state)?
                ),
            })
        }
        _ => Err(unsupported(typed)),
    }
}

fn encode_begin(
    exprs: &[TypedExpr],
    ctx: &[ContextEntry],
    state: &StateModel,
) -> Result<Encoded, CorrespondenceError> {
    if exprs.len() == 1 {
        return encode_expr(&exprs[0], ctx, state);
    }
    let first = encode_expr(&exprs[0], ctx, state)?;
    let (discard, discard_ops, discarded_state) = discard_result(first.result, &first.final_state)?;
    let rest = encode_begin(&exprs[1..], &first.final_ctx, &discarded_state)?;
    let mut ops = first.ops;
    ops.extend(discard_ops);
    ops.extend(rest.ops);
    Ok(Encoded {
        expression: format!(
            "e-begin {} {}",
            render_expr_child(&first.expression),
            render_expr_child(&rest.expression)
        ),
        ops,
        result: rest.result,
        final_state: rest.final_state,
        final_ctx: rest.final_ctx,
        lowering: format!(
            "lower-begin\n    ({})\n    ({discard})\n    ({})",
            first.lowering, rest.lowering
        ),
    })
}

pub fn encode_correspondence(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<CorrespondenceManifest, CorrespondenceError> {
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir)
        .map_err(|error| CorrespondenceError::Coverage(error.to_string()))?;
    let encoded = encode_expr(typed, &[], &StateModel::initial())?;
    if !encoded.final_ctx.is_empty() {
        return Err(CorrespondenceError::UnsupportedExpression(
            "closed program leaked a resource context".into(),
        ));
    }
    let allowed = match encoded.result {
        RVal::Unit => Vec::new(),
        RVal::Handle(id) => vec![id],
    };
    let accounting = accounted_proof(
        &allowed,
        &encoded.final_state.allocated,
        &encoded.final_state.deleted,
    )?;
    Ok(CorrespondenceManifest {
        typed_ir_digest: digest_typed(typed),
        ownership_ir_digest: digest_ownership(&ir),
        specification_digest: specification_digest(contract),
        coverage_digest: digest_coverage(&coverage),
        expression: encoded.expression,
        ops: render_ops(&encoded.ops),
        result: render_result(encoded.result),
        final_state: render_state(&encoded.final_state),
        lowering: encoded.lowering,
        accounting,
        theorem_name: CORRESPONDENCE_THEOREM.into(),
    })
}

fn nat_list(digest: Digest) -> String {
    let mut output = String::from("nil");
    for byte in digest.iter().rev() {
        output = format!("(cons {} {output})", byte);
    }
    output
}

pub fn emit_correspondence_proof(base_source: &str, manifest: &CorrespondenceManifest) -> String {
    format!(
        r#"{base_source}

-- Canonical tipo program correspondence.
abbrev tipoProgramCommitment : ProgramCommitment
tipoProgramCommitment =
  mk-program-commitment {typed} {ownership} {specification} {coverage}

abbrev tipoExpr : Expr
tipoExpr = {expression}
abbrev tipoOps : Ops
tipoOps = {ops}
abbrev tipoResult : RVal
tipoResult = {result}
abbrev tipoFinal : State
tipoFinal = {final_state}

tipoLowering : Lower nil tipoExpr initial tipoOps tipoResult tipoFinal nil
unfolding bindSlot append setAt
tipoLowering =
  {lowering}

tipoCovered : CoveredLower nil tipoExpr initial tipoOps tipoResult tipoFinal nil
unfolding escape ownedIds append
tipoCovered =
  covered-lower accounted-nil tipoLowering ({accounting})

tipoRun : RawRuns tipoOps initial (ok tipoFinal)
tipoRun =
  loweringExecutes tipoLowering

tipoSemanticSafety :
  CommittedSemanticSafety tipoProgramCommitment tipoExpr tipoOps tipoResult tipoFinal
unfolding escape ownedIds append
tipoSemanticSafety =
  committed-semantic-safe (programCorrectSemanticSafety tipoCovered tipoRun)
"#,
        typed = nat_list(manifest.typed_ir_digest),
        ownership = nat_list(manifest.ownership_ir_digest),
        specification = nat_list(manifest.specification_digest),
        coverage = nat_list(manifest.coverage_digest),
        expression = manifest.expression,
        ops = manifest.ops,
        result = manifest.result,
        final_state = manifest.final_state,
        lowering = manifest.lowering,
        accounting = manifest.accounting,
    )
}

pub fn correspondence_source_digest(source: &str) -> Digest {
    Sha256::digest(source.as_bytes()).into()
}

pub fn check_correspondence_source(
    typed: &TypedExpr,
    contract: &Contract,
    base_source: &str,
    theorem: &str,
    proof_source: &str,
) -> Result<CorrespondenceManifest, CorrespondenceError> {
    if theorem != CORRESPONDENCE_THEOREM {
        return Err(CorrespondenceError::TheoremMismatch);
    }
    let manifest = encode_correspondence(typed, contract)?;
    let expected = emit_correspondence_proof(base_source, &manifest);
    if proof_source != expected {
        return Err(CorrespondenceError::ProofSourceMismatch);
    }
    Ok(manifest)
}
