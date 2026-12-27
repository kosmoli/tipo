use std::collections::HashMap;
use std::fmt;

use serde::Serialize;
use sha2::{Digest as Sha2Digest, Sha256};
use tipo_syntax::{parse_all, Datum, DatumKind};

use crate::eval::{eval_typed, Value};
use crate::typecheck::TypedExpr;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum ContractExpr {
    Int(i64),
    Bool(bool),
    Unit,
    Var(String),
    Result,
    Eq(Box<ContractExpr>, Box<ContractExpr>),
    Lt(Box<ContractExpr>, Box<ContractExpr>),
    Le(Box<ContractExpr>, Box<ContractExpr>),
    Gt(Box<ContractExpr>, Box<ContractExpr>),
    Ge(Box<ContractExpr>, Box<ContractExpr>),
    Not(Box<ContractExpr>),
    And(Vec<ContractExpr>),
    Or(Vec<ContractExpr>),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Contract {
    pub name: String,
    pub require: ContractExpr,
    pub ensure: ContractExpr,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContractError {
    Parse(String),
    UnboundVariable(String),
    Type(String),
    RequireFailed,
    EnsureFailed,
    Evaluation(String),
}

impl fmt::Display for ContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ContractError::Parse(message) => write!(f, "contract parse error: {message}"),
            ContractError::UnboundVariable(name) => write!(f, "unbound contract variable: {name}"),
            ContractError::Type(message) => write!(f, "contract type error: {message}"),
            ContractError::RequireFailed => write!(f, "contract require clause is false"),
            ContractError::EnsureFailed => write!(f, "contract ensure clause is false"),
            ContractError::Evaluation(message) => write!(f, "contract evaluation error: {message}"),
        }
    }
}

impl std::error::Error for ContractError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContractReport {
    pub require_satisfied: bool,
    pub ensure_satisfied: bool,
    pub result: Value,
}

fn symbol(datum: &Datum) -> Result<&str, ContractError> {
    match &datum.kind {
        DatumKind::Symbol(name) => Ok(name),
        _ => Err(ContractError::Parse("expected symbol".into())),
    }
}

fn list(datum: &Datum) -> Result<&[Datum], ContractError> {
    match &datum.kind {
        DatumKind::List(items) => Ok(items),
        _ => Err(ContractError::Parse("expected list".into())),
    }
}

fn parse_contract_expr(datum: &Datum) -> Result<ContractExpr, ContractError> {
    match &datum.kind {
        DatumKind::Int(value) => Ok(ContractExpr::Int(*value)),
        DatumKind::Bool(value) => Ok(ContractExpr::Bool(*value)),
        DatumKind::Symbol(name) if name == "result" => Ok(ContractExpr::Result),
        DatumKind::Symbol(name) => Ok(ContractExpr::Var(name.clone())),
        DatumKind::List(items) => {
            if items.is_empty() {
                return Err(ContractError::Parse("empty contract expression".into()));
            }
            let head = symbol(&items[0])?;
            match head {
                "unit" if items.len() == 1 => Ok(ContractExpr::Unit),
                "=" if items.len() == 3 => Ok(ContractExpr::Eq(
                    Box::new(parse_contract_expr(&items[1])?),
                    Box::new(parse_contract_expr(&items[2])?),
                )),
                "<" if items.len() == 3 => Ok(ContractExpr::Lt(
                    Box::new(parse_contract_expr(&items[1])?),
                    Box::new(parse_contract_expr(&items[2])?),
                )),
                "<=" if items.len() == 3 => Ok(ContractExpr::Le(
                    Box::new(parse_contract_expr(&items[1])?),
                    Box::new(parse_contract_expr(&items[2])?),
                )),
                ">" if items.len() == 3 => Ok(ContractExpr::Gt(
                    Box::new(parse_contract_expr(&items[1])?),
                    Box::new(parse_contract_expr(&items[2])?),
                )),
                ">=" if items.len() == 3 => Ok(ContractExpr::Ge(
                    Box::new(parse_contract_expr(&items[1])?),
                    Box::new(parse_contract_expr(&items[2])?),
                )),
                "not" if items.len() == 2 => {
                    Ok(ContractExpr::Not(Box::new(parse_contract_expr(&items[1])?)))
                }
                "and" => Ok(ContractExpr::And(
                    items[1..]
                        .iter()
                        .map(parse_contract_expr)
                        .collect::<Result<Vec<_>, _>>()?,
                )),
                "or" => Ok(ContractExpr::Or(
                    items[1..]
                        .iter()
                        .map(parse_contract_expr)
                        .collect::<Result<Vec<_>, _>>()?,
                )),
                _ => Err(ContractError::Parse(format!(
                    "unsupported contract operator or arity: {head}"
                ))),
            }
        }
        _ => Err(ContractError::Parse("unsupported contract datum".into())),
    }
}

fn validate_expr(
    expr: &ContractExpr,
    allow_result: bool,
    variables: &mut Vec<String>,
) -> Result<(), ContractError> {
    match expr {
        ContractExpr::Int(_) | ContractExpr::Bool(_) | ContractExpr::Unit => Ok(()),
        ContractExpr::Result if allow_result => Ok(()),
        ContractExpr::Result => Err(ContractError::UnboundVariable("result".into())),
        ContractExpr::Var(name) => {
            variables.push(name.clone());
            Err(ContractError::UnboundVariable(name.clone()))
        }
        ContractExpr::Eq(left, right)
        | ContractExpr::Lt(left, right)
        | ContractExpr::Le(left, right)
        | ContractExpr::Gt(left, right)
        | ContractExpr::Ge(left, right) => {
            validate_expr(left, allow_result, variables)?;
            validate_expr(right, allow_result, variables)
        }
        ContractExpr::Not(inner) => validate_expr(inner, allow_result, variables),
        ContractExpr::And(exprs) | ContractExpr::Or(exprs) => {
            for expr in exprs {
                validate_expr(expr, allow_result, variables)?;
            }
            Ok(())
        }
    }
}

pub fn parse_contract(input: &str) -> Result<Contract, ContractError> {
    let datums = parse_all(input).map_err(|error| ContractError::Parse(error.to_string()))?;
    if datums.len() != 1 {
        return Err(ContractError::Parse(format!(
            "expected one contract, found {}",
            datums.len()
        )));
    }
    let items = list(&datums[0])?;
    if items.len() != 4 || symbol(&items[0])? != "contract" {
        return Err(ContractError::Parse(
            "expected (contract name (require ...) (ensure (result) ...))".into(),
        ));
    }
    let name = symbol(&items[1])?.to_string();
    let require_items = list(&items[2])?;
    if require_items.len() != 2 || symbol(&require_items[0])? != "require" {
        return Err(ContractError::Parse("expected require clause".into()));
    }
    let ensure_items = list(&items[3])?;
    if ensure_items.len() != 3 || symbol(&ensure_items[0])? != "ensure" {
        return Err(ContractError::Parse("expected ensure clause".into()));
    }
    let result_items = list(&ensure_items[1])?;
    if result_items.len() != 1 || symbol(&result_items[0])? != "result" {
        return Err(ContractError::Parse(
            "ensure currently accepts only (result)".into(),
        ));
    }
    let require = parse_contract_expr(&require_items[1])?;
    let ensure = parse_contract_expr(&ensure_items[2])?;
    validate_expr(&require, false, &mut Vec::new())?;
    validate_expr(&ensure, true, &mut Vec::new())?;
    Ok(Contract {
        name,
        require,
        ensure,
    })
}

fn values_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => left == right,
        (Value::Bool(left), Value::Bool(right)) => left == right,
        (Value::Unit, Value::Unit) => true,
        (Value::Handle(left), Value::Handle(right)) => left == right,
        (
            Value::Borrow {
                resource: left_resource,
                loan: left_loan,
            },
            Value::Borrow {
                resource: right_resource,
                loan: right_loan,
            },
        ) => left_resource == right_resource && left_loan == right_loan,
        _ => false,
    }
}

fn eval_contract_expr(
    expr: &ContractExpr,
    environment: &HashMap<String, Value>,
) -> Result<Value, ContractError> {
    match expr {
        ContractExpr::Int(value) => Ok(Value::Int(*value)),
        ContractExpr::Bool(value) => Ok(Value::Bool(*value)),
        ContractExpr::Unit => Ok(Value::Unit),
        ContractExpr::Var(name) => environment
            .get(name)
            .cloned()
            .ok_or_else(|| ContractError::UnboundVariable(name.clone())),
        ContractExpr::Result => environment
            .get("result")
            .cloned()
            .ok_or_else(|| ContractError::UnboundVariable("result".into())),
        ContractExpr::Eq(left, right) => {
            let left = eval_contract_expr(left, environment)?;
            let right = eval_contract_expr(right, environment)?;
            Ok(Value::Bool(values_equal(&left, &right)))
        }
        ContractExpr::Lt(left, right) => {
            compare_contract_expr(left, right, environment, |left, right| left < right)
        }
        ContractExpr::Le(left, right) => {
            compare_contract_expr(left, right, environment, |left, right| left <= right)
        }
        ContractExpr::Gt(left, right) => {
            compare_contract_expr(left, right, environment, |left, right| left > right)
        }
        ContractExpr::Ge(left, right) => {
            compare_contract_expr(left, right, environment, |left, right| left >= right)
        }
        ContractExpr::Not(inner) => match eval_contract_expr(inner, environment)? {
            Value::Bool(value) => Ok(Value::Bool(!value)),
            other => Err(ContractError::Type(format!(
                "not expects Bool, found {other:?}"
            ))),
        },
        ContractExpr::And(exprs) => {
            for expr in exprs {
                match eval_contract_expr(expr, environment)? {
                    Value::Bool(true) => {}
                    Value::Bool(false) => return Ok(Value::Bool(false)),
                    other => {
                        return Err(ContractError::Type(format!(
                            "and expects Bool, found {other:?}"
                        )))
                    }
                }
            }
            Ok(Value::Bool(true))
        }
        ContractExpr::Or(exprs) => {
            for expr in exprs {
                match eval_contract_expr(expr, environment)? {
                    Value::Bool(false) => {}
                    Value::Bool(true) => return Ok(Value::Bool(true)),
                    other => {
                        return Err(ContractError::Type(format!(
                            "or expects Bool, found {other:?}"
                        )))
                    }
                }
            }
            Ok(Value::Bool(false))
        }
    }
}

fn compare_contract_expr(
    left: &ContractExpr,
    right: &ContractExpr,
    environment: &HashMap<String, Value>,
    compare: impl FnOnce(i64, i64) -> bool,
) -> Result<Value, ContractError> {
    let left = eval_contract_expr(left, environment)?;
    let right = eval_contract_expr(right, environment)?;
    match (left, right) {
        (Value::Int(left), Value::Int(right)) => Ok(Value::Bool(compare(left, right))),
        (left, right) => Err(ContractError::Type(format!(
            "ordering expects Int, found {left:?} and {right:?}"
        ))),
    }
}

pub fn check_contract(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<ContractReport, ContractError> {
    validate_expr(&contract.require, false, &mut Vec::new())?;
    validate_expr(&contract.ensure, true, &mut Vec::new())?;
    match eval_contract_expr(&contract.require, &HashMap::new())? {
        Value::Bool(true) => {}
        Value::Bool(false) => return Err(ContractError::RequireFailed),
        other => {
            return Err(ContractError::Type(format!(
                "require expects Bool, found {other:?}"
            )))
        }
    }
    let outcome = eval_typed(typed);
    let result = outcome
        .result
        .map_err(|error| ContractError::Evaluation(error.to_string()))?;
    let mut environment = HashMap::new();
    environment.insert("result".to_string(), result.clone());
    match eval_contract_expr(&contract.ensure, &environment)? {
        Value::Bool(true) => {}
        Value::Bool(false) => return Err(ContractError::EnsureFailed),
        other => {
            return Err(ContractError::Type(format!(
                "ensure expects Bool, found {other:?}"
            )))
        }
    }
    Ok(ContractReport {
        require_satisfied: true,
        ensure_satisfied: true,
        result,
    })
}

pub fn specification_digest(contract: &Contract) -> [u8; 32] {
    let bytes = serde_json::to_vec(contract).expect("contract must serialize");
    Sha256::digest(bytes).into()
}
