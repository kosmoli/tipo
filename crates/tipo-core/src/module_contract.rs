use crate::contract::{
    bind_module_contract, check_contract_with_evidence, ContractReport, ModuleContract,
    ModuleContractError,
};
use crate::coverage::check_coverage_module;
use crate::eval::{apply_value_with_globals, eval_typed_module, validate_execution, EvalOutcome};
use crate::lower::lower_typed_module;
use crate::trace::ValidatedTrace;
use crate::typecheck::{check_module, Ownership, TypedExpr, TypedExprKind, TypedModule};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleContractCheck {
    pub outcome: EvalOutcome,
    pub validated_trace: ValidatedTrace,
    pub contract_report: ContractReport,
    pub calls: Vec<crate::contract::ContractCallEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleContractReport {
    pub declarations: Vec<ModuleContractCheck>,
    pub body: ModuleContractCheck,
}

impl ModuleContractReport {
    pub fn specification_satisfied(&self) -> bool {
        self.declarations.iter().all(|check| {
            check.contract_report.require_satisfied && check.contract_report.ensure_satisfied
        }) && self.body.contract_report.require_satisfied
            && self.body.contract_report.ensure_satisfied
    }
}

fn eval_typed_module_declaration(module: &TypedModule, index: usize) -> EvalOutcome {
    let mut prefix = module.clone();
    prefix.declarations.truncate(index + 1);
    let declaration = &prefix.declarations[index];
    prefix.body = TypedExpr {
        kind: TypedExprKind::Var(declaration.binder),
        ty: declaration.ty.clone(),
        ownership: Ownership::Copy,
        span: declaration.value.span,
    };
    eval_typed_module(&prefix)
}

pub fn check_module_contract(
    module: &crate::ast::Module,
    contract: &ModuleContract,
) -> Result<ModuleContractReport, ModuleContractError> {
    let typed = check_module(module).map_err(ModuleContractError::Module)?;
    let bound = bind_module_contract(module, &typed, contract)?;
    let ownership_ir = lower_typed_module(&typed);
    check_coverage_module(&typed, &ownership_ir).map_err(ModuleContractError::Coverage)?;

    let mut declarations = Vec::new();
    for declaration in &bound.declarations {
        let index = declaration.index;
        let check = check_contract_with_evidence(
            &declaration.typed.value,
            declaration.contract,
            |_| eval_typed_module_declaration(&typed, index),
            |function, argument, outcome| {
                apply_value_with_globals(function, argument, &outcome.terminal_state.globals)
            },
        )
        .map_err(ModuleContractError::Contract)?;
        let validated_trace = validate_execution(&check.outcome, &declaration.typed.ty)
            .map_err(ModuleContractError::Execution)?;
        declarations.push(ModuleContractCheck {
            outcome: check.outcome,
            validated_trace,
            contract_report: check.report,
            calls: check.calls,
        });
    }

    let body_outcome = eval_typed_module(&typed);
    let body_check = check_contract_with_evidence(
        &typed.body,
        bound.body,
        |_| body_outcome,
        |_, _, _| unreachable!("closed body contract does not apply a function"),
    )
    .map_err(ModuleContractError::Contract)?;
    let body_validated_trace = validate_execution(&body_check.outcome, &typed.body.ty)
        .map_err(ModuleContractError::Execution)?;

    Ok(ModuleContractReport {
        declarations,
        body: ModuleContractCheck {
            outcome: body_check.outcome,
            validated_trace: body_validated_trace,
            contract_report: body_check.report,
            calls: body_check.calls,
        },
    })
}
