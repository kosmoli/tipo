use tipo_core::{
    bind_module_contract, check_module, check_module_contract, module_specification_digest,
    parse_module, parse_module_contract, ModuleContractError,
};

fn module_source() -> &'static str {
    "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
     (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) \
     (id #t)"
}

fn contract_source() -> &'static str {
    "(module-contract bool-module \
       (declaration id \
         (contract id-bool \
           (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
       (declaration answer \
         (contract answer-unit \
           (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
       (body \
         (contract body-bool (require #t) (ensure (result) (= result #t)))))"
}

#[test]
fn parses_total_ordered_module_contract() {
    let contract = parse_module_contract(contract_source()).unwrap();
    assert_eq!(contract.name, "bool-module");
    assert_eq!(contract.declarations.len(), 2);
    assert_eq!(contract.declarations[0].target, "id");
    assert_eq!(contract.declarations[1].target, "answer");
    assert_eq!(contract.body.name, "body-bool");
    assert!(contract.body.parameter.is_none());
}

#[test]
fn rejects_missing_or_duplicate_attachments() {
    for input in [
        "(module-contract empty)",
        "(module-contract missing-body (declaration id (contract c (require #t) (ensure (result) #t))))",
        "(module-contract missing-declarations (body (contract b (require #t) (ensure (result) #t))))",
        "(module-contract duplicate-body \
           (declaration id (contract c (require #t) (ensure (result) #t))) \
           (body (contract b1 (require #t) (ensure (result) #t))) \
           (body (contract b2 (require #t) (ensure (result) #t))))",
        "(module-contract duplicate-target \
           (declaration id (contract c1 (require #t) (ensure (result) #t))) \
           (declaration id (contract c2 (require #t) (ensure (result) #t))) \
           (body (contract b (require #t) (ensure (result) #t))))",
    ] {
        assert!(parse_module_contract(input).is_err(), "accepted {input}");
    }
}

#[test]
fn rejects_unknown_or_malformed_clauses() {
    for input in [
        "(module-contract bad (unknown id (contract c (require #t) (ensure (result) #t))) (body (contract b (require #t) (ensure (result) #t))))",
        "(module-contract bad (declaration id) (body (contract b (require #t) (ensure (result) #t))))",
        "(module-contract bad (declaration id (contract c (require #t))) (body (contract b (require #t) (ensure (result) #t))))",
        "(module-contract bad (declaration id (contract c (require #t) (ensure (result) #t))))",
    ] {
        assert!(parse_module_contract(input).is_err(), "accepted {input}");
    }
}

#[test]
fn binds_ordered_declarations_to_fresh_binders() {
    let module = parse_module(module_source()).unwrap();
    let typed = check_module(&module).unwrap();
    let contract = parse_module_contract(contract_source()).unwrap();
    let bound = bind_module_contract(&module, &typed, &contract).unwrap();
    assert_eq!(bound.declarations.len(), 2);
    assert_eq!(bound.declarations[0].index, 0);
    assert_eq!(bound.declarations[0].binder, typed.declarations[0].binder);
    assert_eq!(bound.declarations[1].index, 1);
    assert_eq!(bound.declarations[1].binder, typed.declarations[1].binder);
    assert_eq!(bound.body.name, "body-bool");
}

#[test]
fn rejects_wrong_order_count_and_target_names() {
    let module = parse_module(module_source()).unwrap();
    let typed = check_module(&module).unwrap();
    let reordered = parse_module_contract(
        "(module-contract bool-module \
           (declaration answer (contract a (forall (x Unit) (require #t) (ensure (result) #t)))) \
           (declaration id (contract i (forall (x Bool) (require #t) (ensure (result) #t)))) \
           (body (contract b (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(matches!(
        bind_module_contract(&module, &typed, &reordered),
        Err(ModuleContractError::NameMismatch { .. })
    ));

    let missing = parse_module_contract(
        "(module-contract bool-module \
           (declaration id (contract i (forall (x Bool) (require #t) (ensure (result) #t)))) \
           (body (contract b (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(matches!(
        bind_module_contract(&module, &typed, &missing),
        Err(ModuleContractError::CountMismatch { .. })
    ));

    let unknown = parse_module_contract(
        "(module-contract bool-module \
           (declaration other (contract i (forall (x Bool) (require #t) (ensure (result) #t)))) \
           (declaration answer (contract a (forall (x Unit) (require #t) (ensure (result) #t)))) \
           (body (contract b (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(matches!(
        bind_module_contract(&module, &typed, &unknown),
        Err(ModuleContractError::NameMismatch { .. })
    ));
}

#[test]
fn rejects_contract_kind_mismatches() {
    let module = parse_module(module_source()).unwrap();
    let typed = check_module(&module).unwrap();
    let closed_arrow = parse_module_contract(
        "(module-contract bad \
           (declaration id (contract i (require #t) (ensure (result) #t))) \
           (declaration answer (contract a (forall (x Unit) (require #t) (ensure (result) #t)))) \
           (body (contract b (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(matches!(
        bind_module_contract(&module, &typed, &closed_arrow),
        Err(ModuleContractError::ContractKindMismatch { .. })
    ));

    let quantified_body = parse_module_contract(
        "(module-contract bad \
           (declaration id (contract i (forall (x Bool) (require #t) (ensure (result) #t))) ) \
           (declaration answer (contract a (forall (x Unit) (require #t) (ensure (result) #t)))) \
           (body (contract b (forall (x Bool) (require #t) (ensure (result) #t)))))",
    )
    .unwrap();
    assert!(matches!(
        bind_module_contract(&module, &typed, &quantified_body),
        Err(ModuleContractError::ContractKindMismatch { .. })
    ));
}

#[test]
fn module_digest_is_stable_and_sensitive() {
    let left = parse_module_contract(contract_source()).unwrap();
    let whitespace = parse_module_contract(
        "(module-contract bool-module\n \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    assert_eq!(
        module_specification_digest(&left),
        module_specification_digest(&whitespace)
    );

    let reordered = parse_module_contract(
        "(module-contract bool-module \
           (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    assert_ne!(
        module_specification_digest(&left),
        module_specification_digest(&reordered)
    );

    let changed_body = parse_module_contract(
        "(module-contract bool-module \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (body (contract body-bool (require #t) (ensure (result) #f))))",
    )
    .unwrap();
    assert_ne!(
        module_specification_digest(&left),
        module_specification_digest(&changed_body)
    );
}

#[test]
fn module_contract_json_round_trip() {
    let contract = parse_module_contract(contract_source()).unwrap();
    let json = serde_json::to_vec(&contract).unwrap();
    let decoded: tipo_core::ModuleContract = serde_json::from_slice(&json).unwrap();
    assert_eq!(decoded, contract);
}

#[test]
fn checks_module_with_global_function_calls() {
    let module = parse_module(
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
         (declare call (-> Bool Bool)) (define call (lambda (x) (id x))) \
         (call #t)",
    )
    .unwrap();
    let contract = parse_module_contract(
        "(module-contract globals \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration call (contract call-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    let report = check_module_contract(&module, &contract).unwrap();
    assert!(report.specification_satisfied());
    assert_eq!(report.declarations.len(), 2);
}

#[test]
fn retains_canonical_witness_call_evidence() {
    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)").unwrap();
    let contract = parse_module_contract(
        "(module-contract evidence \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    let report = check_module_contract(&module, &contract).unwrap();
    let calls = &report.declarations[0].calls;
    assert_eq!(calls.len(), 2);
    assert_eq!(calls[0].witness, tipo_core::Value::Bool(false));
    assert_eq!(calls[1].witness, tipo_core::Value::Bool(true));
    assert_eq!(
        calls[0].call.result.as_ref().unwrap(),
        &tipo_core::Value::Bool(false)
    );
    assert_eq!(
        calls[1].call.result.as_ref().unwrap(),
        &tipo_core::Value::Bool(true)
    );
}

#[test]
fn checks_closed_non_arrow_declaration_contract() {
    let module = parse_module("(declare answer Int) (define answer 42) (unit)").unwrap();
    let contract = parse_module_contract(
        "(module-contract constants \
           (declaration answer (contract answer-int (require #t) (ensure (result) (= result 42)))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    assert!(check_module_contract(&module, &contract)
        .unwrap()
        .specification_satisfied());
}

#[test]
fn rejects_false_declaration_require_and_ensure() {
    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)").unwrap();
    let false_require = parse_module_contract(
        "(module-contract bad \
           (declaration id (contract id-bool (forall (x Bool) (require (= x #t)) (ensure (result) #t)))) \
           (body (contract body-bool (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(check_module_contract(&module, &false_require).is_err());

    let false_ensure = parse_module_contract(
        "(module-contract bad \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result #f))))) \
           (body (contract body-bool (require #t) (ensure (result) #t))))",
    )
    .unwrap();
    assert!(check_module_contract(&module, &false_ensure).is_err());
}

#[test]
fn rejects_false_body_ensure() {
    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)").unwrap();
    let contract = parse_module_contract(
        "(module-contract bad \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-bool (require #t) (ensure (result) #f))))",
    )
    .unwrap();
    assert!(check_module_contract(&module, &contract).is_err());
}

#[test]
fn quantified_witness_calls_reset_resource_ids() {
    let module = parse_module(
        "(declare alloc (-> Bool Handle)) (define alloc (lambda (x) (new-handle))) (unit)",
    )
    .unwrap();
    let contract = parse_module_contract(
        "(module-contract alloc-bool \
           (declaration alloc (contract alloc-bool (forall (x Bool) (require #t) (ensure (result) #t)))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let report = check_module_contract(&module, &contract).unwrap();
    assert!(report.specification_satisfied());
}
