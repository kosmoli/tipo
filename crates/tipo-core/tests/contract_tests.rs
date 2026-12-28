use tipo_core::{
    check_contract, check_module, check_resolved, parse_contract, parse_module, parse_program,
    resolve, specification_digest, ContractError, TypedExpr, Value,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn typed_function(source: &str) -> TypedExpr {
    let module = parse_module(source).unwrap();
    let typed = check_module(&module).unwrap();
    typed.declarations[0].value.clone()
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

#[test]
fn parses_finite_quantified_contract() {
    let contract = parse_contract(
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();
    let parameter = contract.parameter.unwrap();
    assert_eq!(parameter.name, "x");
    assert_eq!(parameter.ty, tipo_core::QuantifiedParameterType::Bool);
}

#[test]
fn parses_unit_quantified_contract() {
    let contract = parse_contract(
        "(contract unit-id (forall (x Unit) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();
    let parameter = contract.parameter.unwrap();
    assert_eq!(parameter.name, "x");
    assert_eq!(parameter.ty, tipo_core::QuantifiedParameterType::Unit);
}

#[test]
fn rejects_infinite_or_unsupported_quantification() {
    for input in [
        "(contract bad (forall (x Int) (require #t) (ensure (result) #t)))",
        "(contract bad (forall (x Handle) (require #t) (ensure (result) #t)))",
        "(contract bad (forall (x (-> Int Int)) (require #t) (ensure (result) #t)))",
    ] {
        assert!(parse_contract(input).is_err(), "accepted {input}");
    }
}

#[test]
fn rejects_reserved_or_malformed_quantifier_binders() {
    for input in [
        "(contract bad (forall (result Bool) (require #t) (ensure (result) #t)))",
        "(contract bad (forall () (require #t) (ensure (result) #t)))",
        "(contract bad (forall (x y Bool) (require #t) (ensure (result) #t)))",
        "(contract bad (forall x (require #t) (ensure (result) #t)))",
    ] {
        assert!(parse_contract(input).is_err(), "accepted {input}");
    }
}

#[test]
fn quantified_binder_scopes_both_clauses_but_not_result_in_require() {
    assert!(parse_contract(
        "(contract bad (forall (x Bool) (require (= result x)) (ensure (result) #t)))"
    )
    .is_err());
    assert!(parse_contract(
        "(contract bad (forall (x Bool) (require #t) (ensure (result) (= y x)))"
    )
    .is_err());
}

#[test]
fn legacy_contract_json_and_digest_remain_compatible() {
    use sha2::{Digest, Sha256};

    let contract =
        parse_contract("(contract answer (require #t) (ensure (result) (= result 42)))").unwrap();
    let bytes = serde_json::to_vec(&contract).unwrap();
    assert_eq!(
        bytes,
        br#"{"name":"answer","require":{"Bool":true},"ensure":{"Eq":["Result",{"Int":42}]}}"#
    );
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    assert_eq!(specification_digest(&contract), digest);
}

#[test]
fn quantified_digest_is_sensitive_to_binder_and_body() {
    let left = parse_contract(
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();
    let renamed = parse_contract(
        "(contract id-bool (forall (y Bool) (require #t) (ensure (result) (= result y))))",
    )
    .unwrap();
    let changed = parse_contract(
        "(contract id-bool (forall (x Bool) (require #f) (ensure (result) (= result x))))",
    )
    .unwrap();
    assert_ne!(specification_digest(&left), specification_digest(&renamed));
    assert_ne!(specification_digest(&left), specification_digest(&changed));
}

#[test]
fn bool_identity_quantified_contract_is_accepted() {
    let function = typed_function("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)");
    let contract = parse_contract(
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();
    let report = check_contract(&function, &contract).unwrap();
    assert!(report.require_satisfied);
    assert!(report.ensure_satisfied);
    assert!(matches!(report.result, Value::Function { .. }));
}

#[test]
fn unit_constant_quantified_contract_is_accepted() {
    let function =
        typed_function("(declare answer (-> Unit Int)) (define answer (lambda (x) 42)) (unit)");
    let contract = parse_contract(
        "(contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))",
    )
    .unwrap();
    assert!(check_contract(&function, &contract).is_ok());
}

#[test]
fn false_quantified_require_is_rejected() {
    let function = typed_function("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)");
    let contract = parse_contract(
        "(contract id-bool (forall (x Bool) (require (= x #t)) (ensure (result) #t)))",
    )
    .unwrap();
    assert!(matches!(
        check_contract(&function, &contract),
        Err(ContractError::RequireFailed)
    ));
}

#[test]
fn false_quantified_ensure_is_rejected() {
    let function = typed_function("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)");
    let contract = parse_contract(
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result #f))))",
    )
    .unwrap();
    assert!(matches!(
        check_contract(&function, &contract),
        Err(ContractError::EnsureFailed)
    ));
}

#[test]
fn quantified_contract_rejects_wrong_function_and_parameter_types() {
    let contract =
        parse_contract("(contract id-bool (forall (x Bool) (require #t) (ensure (result) #t)))")
            .unwrap();
    assert!(matches!(
        check_contract(&typed("(unit)"), &contract),
        Err(ContractError::Type(_))
    ));
    let int_function =
        typed_function("(declare id (-> Int Int)) (define id (lambda (x) x)) (unit)");
    assert!(matches!(
        check_contract(&int_function, &contract),
        Err(ContractError::Type(_))
    ));
}

#[test]
fn quantified_resource_calls_validate_each_witness() {
    let function = typed_function(
        "(declare alloc (-> Bool Handle)) (define alloc (lambda (x) (new-handle))) (unit)",
    );
    let contract =
        parse_contract("(contract alloc-bool (forall (x Bool) (require #t) (ensure (result) #t)))")
            .unwrap();
    assert!(check_contract(&function, &contract).is_ok());
}
