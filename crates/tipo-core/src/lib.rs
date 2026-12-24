mod ast;
mod eval;
mod parser;
mod resolve;
mod trace;
mod typecheck;

pub use ast::{Expr, ExprKind};
pub use eval::{eval, EvalError, EvalOutcome, ResourceState, State, Value};
pub use parser::{parse_expr, ParseExprError};
pub use resolve::{resolve, BindingId, ResolveError, ResolvedExpr, ResolvedExprKind};
pub use trace::{no_double_delete, resource_safe, LoanId, ResourceId, Trace, TraceEvent};
pub use typecheck::{
    check, check_resolved, Ownership, RegionId, Type, TypeError, TypedExpr, TypedExprKind,
};

use tipo_syntax::parse_all;

pub fn parse_program(input: &str) -> Result<Expr, String> {
    let datums = parse_all(input).map_err(|error| error.to_string())?;
    if datums.len() != 1 {
        return Err(format!("expected one program, found {}", datums.len()));
    }
    parse_expr(&datums[0]).map_err(|error| error.to_string())
}
