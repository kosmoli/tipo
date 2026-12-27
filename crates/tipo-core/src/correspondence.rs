use std::fmt;

use serde::Serialize;
use sha2::{Digest as Sha2Digest, Sha256};

use crate::certificate::{digest_coverage, digest_ownership, digest_typed, Digest};
use crate::contract::{specification_digest, Contract};
use crate::coverage::check_coverage_expr;
use crate::lower::lower_typed;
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

#[derive(Clone, Debug)]
struct Encoding {
    expression: String,
    ops: String,
    result: String,
    final_state: String,
    lowering: String,
    accounting: String,
}

fn unsupported(typed: &TypedExpr) -> CorrespondenceError {
    CorrespondenceError::UnsupportedExpression(format!("{:?}", typed.kind))
}

fn encode_shape(typed: &TypedExpr) -> Result<Encoding, CorrespondenceError> {
    match &typed.kind {
        TypedExprKind::Unit => Ok(Encoding {
            expression: "e-unit".into(),
            ops: "nil".into(),
            result: "r-unit".into(),
            final_state: "initial".into(),
            lowering: "lower-unit".into(),
            accounting: "accounted-nil".into(),
        }),
        TypedExprKind::NewHandle => Ok(Encoding {
            expression: "e-new".into(),
            ops: "cons alloc nil".into(),
            result: "r-handle zero".into(),
            final_state: "state1".into(),
            lowering: "lower-new (notMemZeroNil, notMemZeroNil)".into(),
            accounting: "accounted-allowed {id = zero} {allowed = cons zero nil} {rest = nil} {deleted = nil} mem-head accounted-nil".into(),
        }),
        TypedExprKind::Let {
            binder,
            value,
            body,
            ..
        } => {
            if !matches!(value.kind, TypedExprKind::NewHandle) {
                return Err(unsupported(typed));
            }
            let (expression, ops, result, final_state, body_lowering, clean) = match &body.kind {
                TypedExprKind::Unit => (
                    "e-let e-new e-unit",
                    "cons alloc (cons (free implicit-drop zero) nil)",
                    "r-unit",
                    "state2",
                    "lower-unit",
                    "clean-drop diff-unit (mem-head, notMemZeroNil)",
                ),
                TypedExprKind::Move(id) if *id == *binder => (
                    "e-let e-new (e-move zero)",
                    "cons alloc nil",
                    "r-handle zero",
                    "state1",
                    "lower-move at-zero (mem-head, notMemZeroNil)",
                    "clean-moved",
                ),
                TypedExprKind::Delete(id) if *id == *binder => (
                    "e-let e-new (e-delete zero)",
                    "cons alloc (cons (free explicit-delete zero) nil)",
                    "r-unit",
                    "state2",
                    "lower-delete at-zero (mem-head, notMemZeroNil)",
                    "clean-deleted",
                ),
                _ => return Err(unsupported(typed)),
            };
            let lowering = format!(
                "lower-let\n    (lower-new (notMemZeroNil, notMemZeroNil))\n    ({body_lowering})\n    ({clean})"
            );
            let accounting = match result {
                "r-unit" => "accounted-deleted {id = zero} {allowed = nil} {rest = nil} {deleted = cons zero nil} mem-head accounted-nil",
                _ => "accounted-allowed {id = zero} {allowed = cons zero nil} {rest = nil} {deleted = nil} mem-head accounted-nil",
            };
            Ok(Encoding {
                expression: expression.into(),
                ops: ops.into(),
                result: result.into(),
                final_state: final_state.into(),
                lowering,
                accounting: accounting.into(),
            })
        }
        TypedExprKind::Begin(exprs) if exprs.len() == 2 => {
            if !matches!(exprs[0].kind, TypedExprKind::NewHandle)
                || !matches!(exprs[1].kind, TypedExprKind::Unit)
            {
                return Err(unsupported(typed));
            }
            Ok(Encoding {
                expression: "e-begin e-new e-unit".into(),
                ops: "cons alloc (cons (free implicit-drop zero) nil)".into(),
                result: "r-unit".into(),
                final_state: "state2".into(),
                lowering: "lower-begin\n    (lower-new (notMemZeroNil, notMemZeroNil))\n    (discard-handle (mem-head, notMemZeroNil))\n    lower-unit".into(),
                accounting: "accounted-deleted {id = zero} {allowed = nil} {rest = nil} {deleted = cons zero nil} mem-head accounted-nil".into(),
            })
        }
        _ => Err(unsupported(typed)),
    }
}

pub fn encode_correspondence(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<CorrespondenceManifest, CorrespondenceError> {
    let ir = lower_typed(typed);
    let coverage = check_coverage_expr(typed, &ir)
        .map_err(|error| CorrespondenceError::Coverage(error.to_string()))?;
    let encoding = encode_shape(typed)?;
    Ok(CorrespondenceManifest {
        typed_ir_digest: digest_typed(typed),
        ownership_ir_digest: digest_ownership(&ir),
        specification_digest: specification_digest(contract),
        coverage_digest: digest_coverage(&coverage),
        expression: encoding.expression,
        ops: encoding.ops,
        result: encoding.result,
        final_state: encoding.final_state,
        lowering: encoding.lowering,
        accounting: encoding.accounting,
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
