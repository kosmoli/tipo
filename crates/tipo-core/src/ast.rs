use tipo_syntax::Span;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expr {
    pub kind: ExprKind,
    pub span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExprKind {
    Int(i64),
    Bool(bool),
    Unit,
    NewHandle,
    Var(String),
    Let {
        name: String,
        value: Box<Expr>,
        body: Box<Expr>,
    },
    If {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
    },
    Begin(Vec<Expr>),
    Move(String),
    Delete(String),
    Borrow(String),
    WithBorrow {
        owner: String,
        borrower: String,
        body: Box<Expr>,
    },
    Read(String),
}
