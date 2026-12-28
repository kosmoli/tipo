use std::collections::{HashMap, HashSet};
use std::fmt;

use serde::{Deserialize, Serialize};
use sha2::{Digest as Sha2Digest, Sha256};
use tipo_syntax::{parse_all, Datum, DatumKind};

use crate::ast::Module;
use crate::eval::{apply_value, eval_typed, validate_execution, EvalOutcome, Value};
use crate::resolve::BindingId;
use crate::typecheck::{Type, TypedExpr, TypedModule, TypedModuleDecl};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuantifiedParameterType {
    Bool,
    Unit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantifiedParameter {
    pub name: String,
    pub ty: QuantifiedParameterType,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contract {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<QuantifiedParameter>,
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

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleContractDeclaration {
    pub target: String,
    pub contract: Contract,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleContract {
    pub name: String,
    pub declarations: Vec<ModuleContractDeclaration>,
    pub body: Contract,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModuleContractError {
    Parse(String),
    Contract(ContractError),
    DuplicateTarget(String),
    DuplicateBody,
    CountMismatch {
        expected: usize,
        found: usize,
    },
    NameMismatch {
        index: usize,
        expected: String,
        found: String,
    },
    ContractKindMismatch {
        target: String,
    },
    Module(crate::typecheck::TypeError),
    Coverage(crate::coverage::CoverageError),
    Execution(String),
}

impl fmt::Display for ModuleContractError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Parse(message) => write!(f, "module contract parse error: {message}"),
            Self::Contract(error) => write!(f, "module contract error: {error}"),
            Self::DuplicateTarget(target) => write!(f, "duplicate module contract target {target}"),
            Self::DuplicateBody => write!(f, "duplicate module body contract"),
            Self::CountMismatch { expected, found } => {
                write!(
                    f,
                    "module contract count mismatch: expected {expected}, found {found}"
                )
            }
            Self::NameMismatch {
                index,
                expected,
                found,
            } => write!(
                f,
                "module contract target mismatch at {index}: expected {expected}, found {found}"
            ),
            Self::ContractKindMismatch { target } => {
                write!(f, "module contract kind mismatch for {target}")
            }
            Self::Module(error) => write!(f, "module checking failed: {error}"),
            Self::Coverage(error) => write!(f, "module coverage failed: {error}"),
            Self::Execution(error) => write!(f, "module execution failed: {error}"),
        }
    }
}

impl std::error::Error for ModuleContractError {}

pub struct BoundModuleDeclaration<'a> {
    pub index: usize,
    pub binder: BindingId,
    pub typed: &'a TypedModuleDecl,
    pub contract: &'a Contract,
}

pub struct BoundModuleContract<'a> {
    pub declarations: Vec<BoundModuleDeclaration<'a>>,
    pub body: &'a Contract,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ContractReport {
    pub require_satisfied: bool,
    pub ensure_satisfied: bool,
    pub result: Value,
}

pub(crate) struct ContractCheck {
    pub report: ContractReport,
    pub outcome: EvalOutcome,
    pub calls: Vec<ContractCallEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContractCallEvidence {
    pub witness: Value,
    pub call: EvalOutcome,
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
    bound_variables: &HashSet<String>,
) -> Result<(), ContractError> {
    match expr {
        ContractExpr::Int(_) | ContractExpr::Bool(_) | ContractExpr::Unit => Ok(()),
        ContractExpr::Result if allow_result => Ok(()),
        ContractExpr::Result => Err(ContractError::UnboundVariable("result".into())),
        ContractExpr::Var(name) if bound_variables.contains(name) => Ok(()),
        ContractExpr::Var(name) => Err(ContractError::UnboundVariable(name.clone())),
        ContractExpr::Eq(left, right)
        | ContractExpr::Lt(left, right)
        | ContractExpr::Le(left, right)
        | ContractExpr::Gt(left, right)
        | ContractExpr::Ge(left, right) => {
            validate_expr(left, allow_result, bound_variables)?;
            validate_expr(right, allow_result, bound_variables)
        }
        ContractExpr::Not(inner) => validate_expr(inner, allow_result, bound_variables),
        ContractExpr::And(exprs) | ContractExpr::Or(exprs) => {
            for expr in exprs {
                validate_expr(expr, allow_result, bound_variables)?;
            }
            Ok(())
        }
    }
}

fn parse_require_clause(datum: &Datum) -> Result<ContractExpr, ContractError> {
    let items = list(datum)?;
    if items.len() != 2 || symbol(&items[0])? != "require" {
        return Err(ContractError::Parse("expected require clause".into()));
    }
    parse_contract_expr(&items[1])
}

fn parse_ensure_clause(datum: &Datum) -> Result<ContractExpr, ContractError> {
    let items = list(datum)?;
    if items.len() != 3 || symbol(&items[0])? != "ensure" {
        return Err(ContractError::Parse("expected ensure clause".into()));
    }
    let result_items = list(&items[1])?;
    if result_items.len() != 1 || symbol(&result_items[0])? != "result" {
        return Err(ContractError::Parse(
            "ensure currently accepts only (result)".into(),
        ));
    }
    parse_contract_expr(&items[2])
}

pub fn parse_contract(input: &str) -> Result<Contract, ContractError> {
    let datums = parse_all(input).map_err(|error| ContractError::Parse(error.to_string()))?;
    if datums.len() != 1 {
        return Err(ContractError::Parse(format!(
            "expected one contract, found {}",
            datums.len()
        )));
    }
    parse_contract_datum(&datums[0])
}

pub(crate) fn parse_contract_datum(datum: &Datum) -> Result<Contract, ContractError> {
    let items = list(datum)?;
    if items.is_empty() || symbol(&items[0])? != "contract" {
        return Err(ContractError::Parse("expected contract form".into()));
    }
    let name = symbol(
        items
            .get(1)
            .ok_or_else(|| ContractError::Parse("expected contract name".into()))?,
    )?
    .to_string();

    match items.len() {
        4 => {
            let require = parse_require_clause(&items[2])?;
            let ensure = parse_ensure_clause(&items[3])?;
            validate_expr(&require, false, &HashSet::new())?;
            validate_expr(&ensure, true, &HashSet::new())?;
            Ok(Contract {
                name,
                parameter: None,
                require,
                ensure,
            })
        }
        3 => {
            let forall_items = list(&items[2])?;
            if forall_items.len() != 4 || symbol(&forall_items[0])? != "forall" {
                return Err(ContractError::Parse(
                    "expected (contract name (forall (x Bool|Unit) (require ...) (ensure (result) ...)))"
                        .into(),
                ));
            }
            let binder = list(&forall_items[1])?;
            if binder.len() != 2 {
                return Err(ContractError::Parse(
                    "forall requires exactly one binder and one type".into(),
                ));
            }
            let parameter_name = symbol(&binder[0])?.to_string();
            if parameter_name == "result" {
                return Err(ContractError::Parse(
                    "forall binder must not be named result".into(),
                ));
            }
            let parameter_type = match symbol(&binder[1])? {
                "Bool" => QuantifiedParameterType::Bool,
                "Unit" => QuantifiedParameterType::Unit,
                other => {
                    return Err(ContractError::Parse(format!(
                        "quantified parameter type must be Bool or Unit, found {other}"
                    )))
                }
            };
            let require = parse_require_clause(&forall_items[2])?;
            let ensure = parse_ensure_clause(&forall_items[3])?;
            let mut bound = HashSet::new();
            bound.insert(parameter_name.clone());
            validate_expr(&require, false, &bound)?;
            validate_expr(&ensure, true, &bound)?;
            Ok(Contract {
                name,
                parameter: Some(QuantifiedParameter {
                    name: parameter_name,
                    ty: parameter_type,
                }),
                require,
                ensure,
            })
        }
        _ => Err(ContractError::Parse(
            "expected (contract name (require ...) (ensure (result) ...))".into(),
        )),
    }
}

pub fn parse_module_contract(input: &str) -> Result<ModuleContract, ModuleContractError> {
    let datums = parse_all(input).map_err(|error| ModuleContractError::Parse(error.to_string()))?;
    if datums.len() != 1 {
        return Err(ModuleContractError::Parse(format!(
            "expected one module contract, found {}",
            datums.len()
        )));
    }
    let items = list(&datums[0]).map_err(ModuleContractError::Contract)?;
    if items.len() < 2
        || symbol(&items[0]).map_err(ModuleContractError::Contract)? != "module-contract"
    {
        return Err(ModuleContractError::Parse(
            "expected (module-contract name attachment+)".into(),
        ));
    }
    let name = symbol(&items[1])
        .map_err(ModuleContractError::Contract)?
        .to_string();
    let mut declarations = Vec::new();
    let mut targets = HashSet::new();
    let mut body = None;
    for attachment in &items[2..] {
        let clause = list(attachment).map_err(ModuleContractError::Contract)?;
        let head = clause
            .first()
            .ok_or_else(|| ModuleContractError::Parse("empty module contract clause".into()))?;
        match symbol(head).map_err(ModuleContractError::Contract)? {
            "declaration" => {
                if clause.len() != 3 {
                    return Err(ModuleContractError::Parse(
                        "declaration requires a target and contract".into(),
                    ));
                }
                let target = symbol(&clause[1])
                    .map_err(ModuleContractError::Contract)?
                    .to_string();
                if !targets.insert(target.clone()) {
                    return Err(ModuleContractError::DuplicateTarget(target));
                }
                let contract =
                    parse_contract_datum(&clause[2]).map_err(ModuleContractError::Contract)?;
                declarations.push(ModuleContractDeclaration { target, contract });
            }
            "body" => {
                if clause.len() != 2 {
                    return Err(ModuleContractError::Parse(
                        "body requires exactly one contract".into(),
                    ));
                }
                if body.is_some() {
                    return Err(ModuleContractError::DuplicateBody);
                }
                body =
                    Some(parse_contract_datum(&clause[1]).map_err(ModuleContractError::Contract)?);
            }
            other => {
                return Err(ModuleContractError::Parse(format!(
                    "unknown module contract clause {other}"
                )))
            }
        }
    }
    if declarations.is_empty() {
        return Err(ModuleContractError::Parse(
            "module contract requires at least one declaration".into(),
        ));
    }
    let body = body.ok_or_else(|| {
        ModuleContractError::Parse("module contract requires one body contract".into())
    })?;
    Ok(ModuleContract {
        name,
        declarations,
        body,
    })
}

pub fn module_specification_digest(contract: &ModuleContract) -> [u8; 32] {
    let bytes = serde_json::to_vec(contract).expect("module contract must serialize");
    let mut hasher = Sha256::new();
    hasher.update(b"tipo-module-contract-v1\0");
    hasher.update(bytes);
    hasher.finalize().into()
}

pub fn bind_module_contract<'a>(
    module: &Module,
    typed: &'a TypedModule,
    contract: &'a ModuleContract,
) -> Result<BoundModuleContract<'a>, ModuleContractError> {
    if module.declarations.len() != typed.declarations.len() {
        return Err(ModuleContractError::CountMismatch {
            expected: module.declarations.len(),
            found: typed.declarations.len(),
        });
    }
    if contract.declarations.len() != module.declarations.len() {
        return Err(ModuleContractError::CountMismatch {
            expected: module.declarations.len(),
            found: contract.declarations.len(),
        });
    }
    if contract.body.parameter.is_some() {
        return Err(ModuleContractError::ContractKindMismatch {
            target: "body".into(),
        });
    }
    let mut declarations = Vec::new();
    for (index, (source, attachment)) in module
        .declarations
        .iter()
        .zip(&contract.declarations)
        .enumerate()
    {
        if source.name != attachment.target {
            return Err(ModuleContractError::NameMismatch {
                index,
                expected: source.name.clone(),
                found: attachment.target.clone(),
            });
        }
        let typed_decl = &typed.declarations[index];
        let kind_matches = match typed_decl.ty {
            Type::Arrow { .. } => attachment.contract.parameter.is_some(),
            _ => attachment.contract.parameter.is_none(),
        };
        if !kind_matches {
            return Err(ModuleContractError::ContractKindMismatch {
                target: source.name.clone(),
            });
        }
        declarations.push(BoundModuleDeclaration {
            index,
            binder: typed_decl.binder,
            typed: typed_decl,
            contract: &attachment.contract,
        });
    }
    Ok(BoundModuleContract {
        declarations,
        body: &contract.body,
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

fn quantified_parameter_type(parameter: QuantifiedParameterType) -> Type {
    match parameter {
        QuantifiedParameterType::Bool => Type::Bool,
        QuantifiedParameterType::Unit => Type::Unit,
    }
}

fn quantified_witnesses(parameter: QuantifiedParameterType) -> Vec<Value> {
    match parameter {
        QuantifiedParameterType::Bool => vec![Value::Bool(false), Value::Bool(true)],
        QuantifiedParameterType::Unit => vec![Value::Unit],
    }
}

fn quantified_result_type(
    typed: &TypedExpr,
    parameter: &QuantifiedParameter,
) -> Result<Type, ContractError> {
    let Type::Arrow { params, result } = &typed.ty else {
        return Err(ContractError::Type(
            "quantified contract requires a function".into(),
        ));
    };
    if params.len() != 1 {
        return Err(ContractError::Type(
            "quantified contract requires a unary function".into(),
        ));
    }
    let expected = quantified_parameter_type(parameter.ty);
    if params[0] != expected {
        return Err(ContractError::Type(format!(
            "quantified parameter type mismatch: expected {expected:?}, found {:?}",
            params[0]
        )));
    }
    Ok((**result).clone())
}

pub(crate) fn check_contract_with_evidence(
    typed: &TypedExpr,
    contract: &Contract,
    evaluate: impl FnOnce(&TypedExpr) -> EvalOutcome,
    apply: impl Fn(&Value, Value, &EvalOutcome) -> EvalOutcome,
) -> Result<ContractCheck, ContractError> {
    let mut bound_variables = HashSet::new();
    if let Some(parameter) = &contract.parameter {
        bound_variables.insert(parameter.name.clone());
    }
    validate_expr(&contract.require, false, &bound_variables)?;
    validate_expr(&contract.ensure, true, &bound_variables)?;

    if let Some(parameter) = &contract.parameter {
        let result_type = quantified_result_type(typed, parameter)?;
        let witnesses = quantified_witnesses(parameter.ty);
        for witness in &witnesses {
            let mut environment = HashMap::new();
            environment.insert(parameter.name.clone(), witness.clone());
            match eval_contract_expr(&contract.require, &environment)? {
                Value::Bool(true) => {}
                Value::Bool(false) => return Err(ContractError::RequireFailed),
                other => {
                    return Err(ContractError::Type(format!(
                        "require expects Bool, found {other:?}"
                    )))
                }
            }
        }

        let outcome = evaluate(typed);
        let function = outcome
            .result
            .clone()
            .map_err(|error| ContractError::Evaluation(error.to_string()))?;
        if !matches!(function, Value::Function { .. }) {
            return Err(ContractError::Type(
                "quantified contract target did not evaluate to a function".into(),
            ));
        }

        let mut calls = Vec::with_capacity(witnesses.len());
        for witness in witnesses {
            let call = apply(&function, witness.clone(), &outcome);
            validate_execution(&call, &result_type).map_err(ContractError::Evaluation)?;
            let result = call
                .result
                .clone()
                .map_err(|error| ContractError::Evaluation(error.to_string()))?;
            calls.push(ContractCallEvidence {
                witness: witness.clone(),
                call: call.clone(),
            });
            let mut environment = HashMap::new();
            environment.insert(parameter.name.clone(), witness);
            environment.insert("result".to_string(), result);
            match eval_contract_expr(&contract.ensure, &environment)? {
                Value::Bool(true) => {}
                Value::Bool(false) => return Err(ContractError::EnsureFailed),
                other => {
                    return Err(ContractError::Type(format!(
                        "ensure expects Bool, found {other:?}"
                    )))
                }
            }
        }

        return Ok(ContractCheck {
            report: ContractReport {
                require_satisfied: true,
                ensure_satisfied: true,
                result: function,
            },
            outcome,
            calls,
        });
    }

    match eval_contract_expr(&contract.require, &HashMap::new())? {
        Value::Bool(true) => {}
        Value::Bool(false) => return Err(ContractError::RequireFailed),
        other => {
            return Err(ContractError::Type(format!(
                "require expects Bool, found {other:?}"
            )))
        }
    }
    let outcome = evaluate(typed);
    let result = outcome
        .result
        .clone()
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
    Ok(ContractCheck {
        report: ContractReport {
            require_satisfied: true,
            ensure_satisfied: true,
            result,
        },
        outcome,
        calls: Vec::new(),
    })
}

pub fn check_contract(
    typed: &TypedExpr,
    contract: &Contract,
) -> Result<ContractReport, ContractError> {
    check_contract_with_evidence(typed, contract, eval_typed, |function, argument, _| {
        apply_value(function, argument)
    })
    .map(|check| check.report)
}

pub fn specification_digest(contract: &Contract) -> [u8; 32] {
    let bytes = serde_json::to_vec(contract).expect("contract must serialize");
    Sha256::digest(bytes).into()
}
