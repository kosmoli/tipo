use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha256Digest, Sha256};

use crate::trace::{Trace, TraceEvent};
use crate::typecheck::{TypedExpr, TypedExprKind, TypedModule};

pub const EFFECT_IR_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectSummary {
    pub allocate: bool,
    pub move_owned: bool,
    pub delete: bool,
    pub drop: bool,
    pub borrow_start: bool,
    pub borrow_end: bool,
    pub borrow_read: bool,
}

impl EffectSummary {
    pub fn union(self, other: Self) -> Self {
        Self {
            allocate: self.allocate || other.allocate,
            move_owned: self.move_owned || other.move_owned,
            delete: self.delete || other.delete,
            drop: self.drop || other.drop,
            borrow_start: self.borrow_start || other.borrow_start,
            borrow_end: self.borrow_end || other.borrow_end,
            borrow_read: self.borrow_read || other.borrow_read,
        }
    }

    pub fn allows(self, event: &TraceEvent) -> bool {
        match event {
            TraceEvent::Allocate(_) => self.allocate,
            TraceEvent::Move(_) => self.move_owned,
            TraceEvent::Delete(_) => self.delete,
            TraceEvent::Drop(_) => self.drop,
            TraceEvent::BorrowStart { .. } => self.borrow_start,
            TraceEvent::BorrowEnd { .. } => self.borrow_end,
            TraceEvent::ReadBorrow { .. } => self.borrow_read,
            TraceEvent::DoubleDelete(_)
            | TraceEvent::UseAfterFree(_)
            | TraceEvent::DeleteWhileBorrowed(_)
            | TraceEvent::DropWhileBorrowed(_)
            | TraceEvent::MoveWhileBorrowed(_)
            | TraceEvent::UseAfterMove(_)
            | TraceEvent::InvalidDelete(_)
            | TraceEvent::InvalidRead(_)
            | TraceEvent::UseAfterBorrowEnd { .. } => false,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EffectIr {
    pub version: u32,
    pub summary: EffectSummary,
}

impl Default for EffectIr {
    fn default() -> Self {
        Self {
            version: EFFECT_IR_VERSION,
            summary: EffectSummary::default(),
        }
    }
}

impl EffectIr {
    pub fn infer_expr(typed: &TypedExpr) -> Self {
        Self {
            version: EFFECT_IR_VERSION,
            summary: summary_of_expr(typed),
        }
    }

    pub fn infer_module(module: &TypedModule) -> Self {
        let mut summary = module
            .declarations
            .iter()
            .fold(EffectSummary::default(), |summary, declaration| {
                summary.union(summary_of_expr(&declaration.value))
            });
        summary = summary.union(summary_of_expr(&module.body));
        Self {
            version: EFFECT_IR_VERSION,
            summary,
        }
    }

    pub fn is_safe(&self, trace: &Trace) -> bool {
        trace.events.iter().all(|event| self.summary.allows(event))
    }

    pub fn digest(&self) -> [u8; 32] {
        digest_effect_ir(self)
    }
}

fn summary_of_expr(typed: &TypedExpr) -> EffectSummary {
    match &typed.kind {
        TypedExprKind::Int(_) | TypedExprKind::Bool(_) | TypedExprKind::Unit => {
            EffectSummary::default()
        }
        TypedExprKind::NewHandle => EffectSummary {
            allocate: true,
            ..EffectSummary::default()
        },
        TypedExprKind::Var(_) => EffectSummary::default(),
        TypedExprKind::Lambda { body, .. } => summary_of_expr(body).union(EffectSummary {
            drop: true,
            ..EffectSummary::default()
        }),
        TypedExprKind::Apply { func, arg, .. } => summary_of_expr(func)
            .union(summary_of_expr(arg))
            .union(EffectSummary {
                drop: true,
                ..EffectSummary::default()
            }),
        TypedExprKind::Let { value, body, .. } => summary_of_expr(value)
            .union(summary_of_expr(body))
            .union(EffectSummary {
                drop: true,
                ..EffectSummary::default()
            }),
        TypedExprKind::If {
            cond,
            then_expr,
            else_expr,
            ..
        } => summary_of_expr(cond)
            .union(summary_of_expr(then_expr))
            .union(summary_of_expr(else_expr)),
        TypedExprKind::Begin(exprs) => {
            let mut summary = EffectSummary::default();
            for (index, expr) in exprs.iter().enumerate() {
                summary = summary.union(summary_of_expr(expr));
                if index + 1 < exprs.len() {
                    summary.drop = true;
                }
            }
            summary
        }
        TypedExprKind::Move(_) => EffectSummary {
            move_owned: true,
            ..EffectSummary::default()
        },
        TypedExprKind::Delete(_) => EffectSummary {
            delete: true,
            ..EffectSummary::default()
        },
        TypedExprKind::WithBorrow { body, .. } => summary_of_expr(body).union(EffectSummary {
            borrow_start: true,
            borrow_end: true,
            ..EffectSummary::default()
        }),
        TypedExprKind::Read(_) => EffectSummary {
            borrow_read: true,
            ..EffectSummary::default()
        },
    }
}

pub fn digest_effect_ir(effect_ir: &EffectIr) -> [u8; 32] {
    let bytes = serde_json::to_vec(effect_ir).expect("effect IR must serialize");
    let mut hasher = Sha256::new();
    hasher.update(b"tipo-effect-ir/v2\0");
    hasher.update(bytes);
    hasher.finalize().into()
}
