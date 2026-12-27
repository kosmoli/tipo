use tipo_syntax::Span;

use crate::resolve::BindingId;
use crate::typecheck::Type;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize)]
pub enum CleanupReason {
    LetScope,
    Parameter,
    Temporary,
    BeginTail,
    Condition,
    ArgumentCalleeError,
    ArgumentNonCallable,
    BorrowEnd,
    ModuleGlobal,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum CleanupAction {
    DropBinding {
        binding: BindingId,
        keep_result: bool,
    },
    DiscardResult,
    EndBorrow,
    DropGlobal {
        binding: BindingId,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CleanupNode {
    pub span: Span,
    pub reason: CleanupReason,
    pub action: CleanupAction,
}

pub type CleanupPlan = Vec<CleanupNode>;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OwnedExpr {
    pub span: Span,
    pub kind: OwnedExprKind,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum OwnedExprKind {
    Int(i64),
    Bool(bool),
    Unit,
    NewHandle,
    Var(BindingId),
    Lambda {
        param: BindingId,
        body: Box<OwnedExpr>,
        return_cleanup: CleanupPlan,
    },
    Apply {
        func: Box<OwnedExpr>,
        arg: Box<OwnedExpr>,
        on_callee_error: CleanupPlan,
        on_non_callable: CleanupPlan,
    },
    Let {
        binder: BindingId,
        value: Box<OwnedExpr>,
        body: Box<OwnedExpr>,
        cleanup: CleanupPlan,
    },
    If {
        cond: Box<OwnedExpr>,
        then_expr: Box<OwnedExpr>,
        else_expr: Box<OwnedExpr>,
        bad_cond_cleanup: CleanupPlan,
    },
    Begin {
        steps: Vec<OwnedStmt>,
        tail: Box<OwnedExpr>,
        error_tail_cleanup: CleanupPlan,
    },
    Move(BindingId),
    Delete(BindingId),
    WithBorrow {
        owner: BindingId,
        borrower: BindingId,
        body: Box<OwnedExpr>,
        cleanup: CleanupPlan,
    },
    Read(BindingId),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub enum OwnedStmt {
    Eval(OwnedExpr),
    Cleanup(CleanupPlan),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OwnedDecl {
    pub binder: BindingId,
    pub ty: Option<Type>,
    pub value: OwnedExpr,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct OwnedProgram {
    pub declarations: Vec<OwnedDecl>,
    pub body: OwnedExpr,
    pub exit_cleanup: CleanupPlan,
}
