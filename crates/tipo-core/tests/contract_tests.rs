use tipo_core::{
    check_contract, check_resolved, parse_contract, parse_program, resolve, specification_digest,
    ContractError,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

#[test]
fn parses_closed_expression_contract() {
    let contract =
        parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
            .unwrap();
    assert_eq!(contract.name, "unit-result");
    assert!(check_contract(&typed("(unit)"), &contract).is_ok());
}

#[test]
fn rejects_contract_without_ensure() {
    assert!(parse_contract("(contract bad (require #t))").is_err());
}

#[test]
fn rejects_unknown_contract_operator() {
    assert!(
        parse_contract("(contract bad (require #t) (ensure (result) (frobnicate result)))")
            .is_err()
    );
}

#[test]
fn rejects_result_in_require() {
    assert!(matches!(
        parse_contract("(contract bad (require (= result 0)) (ensure (result) #t))"),
        Err(ContractError::UnboundVariable(_))
    ));
}

#[test]
fn rejects_unbound_ensure_variable() {
    assert!(matches!(
        parse_contract("(contract bad (require #t) (ensure (result) (= x 0)))"),
        Err(ContractError::UnboundVariable(_))
    ));
}

#[test]
fn satisfied_contract_is_accepted() {
    let contract =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 42)))").unwrap();
    assert!(check_contract(&typed("42"), &contract).is_ok());
}

#[test]
fn false_require_is_rejected() {
    let contract =
        parse_contract("(contract answer (require #f) (ensure (result) (= result 42)))").unwrap();
    assert!(matches!(
        check_contract(&typed("42"), &contract),
        Err(ContractError::RequireFailed)
    ));
}

#[test]
fn false_ensure_is_rejected() {
    let contract =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 41)))").unwrap();
    assert!(matches!(
        check_contract(&typed("42"), &contract),
        Err(ContractError::EnsureFailed)
    ));
}

#[test]
fn boolean_contract_is_supported() {
    let contract = parse_contract(
        "(contract bool-result (require #t) (ensure (result) (and result (not #f))))",
    )
    .unwrap();
    assert!(check_contract(&typed("#t"), &contract).is_ok());
}

#[test]
fn specification_digest_is_stable_and_sensitive() {
    let left =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 42)))").unwrap();
    let right =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 42)))").unwrap();
    let changed =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 43)))").unwrap();
    assert_eq!(specification_digest(&left), specification_digest(&right));
    assert_ne!(specification_digest(&left), specification_digest(&changed));
}
