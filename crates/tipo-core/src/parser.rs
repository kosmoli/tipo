use std::collections::HashSet;

use tipo_syntax::{parse_all, Datum, DatumKind, Span};

use crate::ast::{Expr, ExprKind, Module, ModuleDecl, TypeExpr};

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
                "lambda" if args.len() == 2 => {
                    let params = list_items(&args[0])?;
                    if params.len() != 1 {
                        return Err(error(
                            "M1.1 lambda requires exactly one parameter",
                            args[0].span.clone(),
                        ));
                    }
                    let param = symbol(&params[0])?.to_string();
                    ExprKind::Lambda {
                        param,
                        body: Box::new(parse_expr(&args[1])?),
                    }
                }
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
                "read" if args.len() == 1 => ExprKind::Read(symbol(&args[0])?.to_string()),
                "with-borrow" if args.len() == 3 => ExprKind::WithBorrow {
                    owner: symbol(&args[0])?.to_string(),
                    borrower: symbol(&args[1])?.to_string(),
                    body: Box::new(parse_expr(&args[2])?),
                },
                _ if args.len() == 1 => ExprKind::Apply {
                    func: Box::new(Expr {
                        kind: ExprKind::Var(head.to_string()),
                        span: items[0].span.clone(),
                    }),
                    arg: Box::new(parse_expr(&args[0])?),
                },
                _ => {
                    return Err(error(
                        format!("unsupported or malformed core form '{head}'"),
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

pub fn parse_type_expr(datum: &Datum) -> Result<TypeExpr, ParseExprError> {
    let span = datum.span.clone();
    let kind = match &datum.kind {
        DatumKind::Symbol(name) => match name.as_str() {
            "Int" => TypeExpr::Int,
            "Bool" => TypeExpr::Bool,
            "Unit" => TypeExpr::Unit,
            "Handle" => TypeExpr::Handle,
            _ => return Err(error(format!("unknown type '{name}'"), span)),
        },
        DatumKind::List(items) => {
            let Some((head, args)) = items.split_first() else {
                return Err(error("empty type expression", span));
            };
            if symbol(head)? != "->" {
                return Err(error("expected '->' type constructor", span));
            }
            if args.len() < 2 {
                return Err(error("arrow type requires a parameter and result", span));
            }
            let params = args[..args.len() - 1]
                .iter()
                .map(parse_type_expr)
                .collect::<Result<Vec<_>, _>>()?;
            let result = Box::new(parse_type_expr(&args[args.len() - 1])?);
            TypeExpr::Arrow { params, result }
        }
        _ => return Err(error("invalid type expression", span)),
    };
    Ok(kind)
}

pub fn parse_module(input: &str) -> Result<Module, String> {
    let datums = parse_all(input).map_err(|error| error.to_string())?;
    let mut declarations = Vec::new();
    let mut declared_names = HashSet::new();
    let mut pending: Option<(String, TypeExpr)> = None;
    let mut body = None;

    for datum in datums {
        let is_form = matches!(&datum.kind, DatumKind::List(items)
            if items.first().and_then(|item| match &item.kind {
                DatumKind::Symbol(name) => Some(name.as_str()),
                _ => None,
            }) == Some("declare") || items.first().and_then(|item| match &item.kind {
                DatumKind::Symbol(name) => Some(name.as_str()),
                _ => None,
            }) == Some("define"));

        if is_form {
            let items = list_items(&datum).map_err(|error| error.to_string())?;
            let head = symbol(&items[0]).map_err(|error| error.to_string())?;
            match head {
                "declare" => {
                    if body.is_some() {
                        return Err("declaration after module body".into());
                    }
                    if pending.is_some() {
                        return Err("declare before previous define".into());
                    }
                    if items.len() != 3 {
                        return Err("declare requires name and type".into());
                    }
                    let name = symbol(&items[1])
                        .map_err(|error| error.to_string())?
                        .to_string();
                    if !declared_names.insert(name.clone()) {
                        return Err(format!("duplicate declare '{name}'"));
                    }
                    let ty = parse_type_expr(&items[2]).map_err(|error| error.to_string())?;
                    pending = Some((name, ty));
                }
                "define" => {
                    if body.is_some() {
                        return Err("declaration after module body".into());
                    }
                    if items.len() != 3 {
                        return Err("define requires name and value".into());
                    }
                    let name = symbol(&items[1])
                        .map_err(|error| error.to_string())?
                        .to_string();
                    let Some((declared_name, ty)) = pending.take() else {
                        return Err("define requires a preceding declare".into());
                    };
                    if name != declared_name {
                        return Err(format!(
                            "define name '{name}' does not match declare '{declared_name}'"
                        ));
                    }
                    let value = parse_expr(&items[2]).map_err(|error| error.to_string())?;
                    declarations.push(ModuleDecl {
                        name,
                        ty,
                        value,
                        span: datum.span.clone(),
                    });
                }
                _ => unreachable!(),
            }
        } else {
            if pending.is_some() {
                return Err("module body before define".into());
            }
            if body.is_some() {
                return Err("M1.1 module accepts exactly one body expression".into());
            }
            body = Some(parse_expr(&datum).map_err(|error| error.to_string())?);
        }
    }

    if pending.is_some() {
        return Err("declare without define".into());
    }
    let body = body.ok_or_else(|| "M1.1 module requires a body expression".to_string())?;
    Ok(Module { declarations, body })
}
