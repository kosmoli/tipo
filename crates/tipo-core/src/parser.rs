use tipo_syntax::{Datum, DatumKind, Span};

use crate::ast::{Expr, ExprKind};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseExprError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for ParseExprError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} at bytes {}..{}",
            self.message, self.span.start, self.span.end
        )
    }
}

impl std::error::Error for ParseExprError {}

fn error(message: impl Into<String>, span: Span) -> ParseExprError {
    ParseExprError {
        message: message.into(),
        span,
    }
}

fn symbol(datum: &Datum) -> Result<&str, ParseExprError> {
    match &datum.kind {
        DatumKind::Symbol(name) => Ok(name),
        _ => Err(error("expected symbol", datum.span.clone())),
    }
}

fn list_items(datum: &Datum) -> Result<&[Datum], ParseExprError> {
    match &datum.kind {
        DatumKind::List(items) => Ok(items),
        _ => Err(error("expected list", datum.span.clone())),
    }
}

pub fn parse_expr(datum: &Datum) -> Result<Expr, ParseExprError> {
    let span = datum.span.clone();
    let kind = match &datum.kind {
        DatumKind::Int(value) => ExprKind::Int(*value),
        DatumKind::Bool(value) => ExprKind::Bool(*value),
        DatumKind::Symbol(name) => ExprKind::Var(name.clone()),
        DatumKind::List(items) => {
            let Some((head, args)) = items.split_first() else {
                return Err(error("empty application is not supported in M0", span));
            };
            let head = symbol(head)?;
            match head {
                "unit" if args.is_empty() => ExprKind::Unit,
                "new-handle" if args.is_empty() => ExprKind::NewHandle,
                "let" if args.len() == 2 => {
                    let bindings = list_items(&args[0])?;
                    if bindings.len() != 1 {
                        return Err(error(
                            "M0 let requires exactly one binding",
                            args[0].span.clone(),
                        ));
                    }
                    let binding = list_items(&bindings[0])?;
                    if binding.len() != 2 {
                        return Err(error(
                            "binding must be (name value)",
                            bindings[0].span.clone(),
                        ));
                    }
                    let name = symbol(&binding[0])?.to_string();
                    ExprKind::Let {
                        name,
                        value: Box::new(parse_expr(&binding[1])?),
                        body: Box::new(parse_expr(&args[1])?),
                    }
                }
                "if" if args.len() == 3 => ExprKind::If {
                    cond: Box::new(parse_expr(&args[0])?),
                    then_expr: Box::new(parse_expr(&args[1])?),
                    else_expr: Box::new(parse_expr(&args[2])?),
                },
                "begin" => {
                    ExprKind::Begin(args.iter().map(parse_expr).collect::<Result<Vec<_>, _>>()?)
                }
                "move" if args.len() == 1 => ExprKind::Move(symbol(&args[0])?.to_string()),
                "delete" if args.len() == 1 => ExprKind::Delete(symbol(&args[0])?.to_string()),
                "borrow" if args.len() == 1 => ExprKind::Borrow(symbol(&args[0])?.to_string()),
                "read" if args.len() == 1 => ExprKind::Read(symbol(&args[0])?.to_string()),
                "with-borrow" if args.len() == 3 => ExprKind::WithBorrow {
                    owner: symbol(&args[0])?.to_string(),
                    borrower: symbol(&args[1])?.to_string(),
                    body: Box::new(parse_expr(&args[2])?),
                },
                _ => {
                    return Err(error(
                        format!("unsupported or malformed M0 form '{head}'"),
                        span,
                    ))
                }
            }
        }
        DatumKind::String(_) => {
            return Err(error("string expressions are not part of M0 core", span))
        }
        DatumKind::Vector(_) => {
            return Err(error("vector expressions are not part of M0 core", span))
        }
        DatumKind::Quote(_)
        | DatumKind::Quasiquote(_)
        | DatumKind::Unquote(_)
        | DatumKind::UnquoteSplicing(_) => {
            return Err(error("quotation is not an M0 expression", span))
        }
    };
    Ok(Expr { kind, span })
}
