mod ast;
mod eval;
mod parser;
mod resolve;
mod trace;
mod typecheck;

pub use ast::{Expr, ExprKind, Module, ModuleDecl, TypeExpr};
pub use eval::{
    eval, eval_module, live_resources, reachable_resources, runtime_value_matches_type,
    terminal_resources_match, validate_execution, validate_runtime_value, EvalError, EvalOutcome,
    Frame, ResourceState, RuntimeTypeError, State, Value,
};
pub use parser::{parse_expr, parse_module, parse_type_expr, ParseExprError};
pub use resolve::{
    resolve, resolve_module, BindingId, ResolveError, ResolvedExpr, ResolvedExprKind,
    ResolvedModule, ResolvedModuleDecl,
};
pub use trace::{
    no_double_delete, replay_trace, resource_safe, validate_trace, LoanId, ResourceId, Trace,
    TraceEvent, TraceValidationError, ValidatedTrace,
};
pub use typecheck::{
    check, check_module, check_resolved, Ownership, RegionId, Type, TypeError, TypedExpr,
    TypedExprKind, TypedModule, TypedModuleDecl,
};

use tipo_syntax::parse_all;

pub fn parse_program(input: &str) -> Result<Expr, String> {
    let datums = parse_all(input).map_err(|error| error.to_string())?;
    if datums.len() != 1 {
        return Err(format!("expected one program, found {}", datums.len()));
    }
    parse_expr(&datums[0]).map_err(|error| error.to_string())
}
