use tipo_core::{
    check_module, check_module_certificate, digest_named_typed_module, generate_module_certificate,
    parse_module, parse_module_contract, verify_module_erasure, Env, ModuleCertificateError,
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

fn inputs() -> (tipo_core::Module, tipo_core::ModuleContract) {
    (
        parse_module(module_source()).unwrap(),
        parse_module_contract(contract_source()).unwrap(),
    )
}

#[test]
fn module_certificate_round_trip() {
    let (module, contract) = inputs();
    let env = Env::default();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();
    let correct = check_module_certificate(&module, &env, &contract, &certificate).unwrap();
    assert!(correct.report.specification_satisfied);
    assert_eq!(correct.report.declaration_count, 2);

    let json = serde_json::to_vec(&certificate).unwrap();
    let decoded: tipo_core::ModuleCertificate = serde_json::from_slice(&json).unwrap();
    assert_eq!(decoded, certificate);
    assert!(check_module_certificate(&module, &env, &contract, &decoded).is_ok());
}

#[test]
fn rejects_digest_tampering() {
    let (module, contract) = inputs();
    let env = Env::default();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();

    let mut specification = certificate.clone();
    specification.specification_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &specification),
        Err(ModuleCertificateError::SpecificationMismatch)
    ));

    let mut typed = certificate.clone();
    typed.typed_ir_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &typed),
        Err(ModuleCertificateError::TypedIrDigestMismatch)
    ));

    let mut ownership = certificate.clone();
    ownership.ownership_ir_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &ownership),
        Err(ModuleCertificateError::OwnershipIrDigestMismatch)
    ));

    let mut coverage = certificate.clone();
    coverage.coverage_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &coverage),
        Err(ModuleCertificateError::CoverageDigestMismatch)
    ));

    let mut computational = certificate.clone();
    computational.computational_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &computational),
        Err(ModuleCertificateError::ComputationalDigestMismatch)
    ));
}

#[test]
fn rejects_metadata_tampering() {
    let (module, contract) = inputs();
    let env = Env::default();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();

    let mut version = certificate.clone();
    version.version += 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &version),
        Err(ModuleCertificateError::VersionMismatch)
    ));

    let mut wrong_env = certificate.clone();
    wrong_env.env.dependency_digest[0] ^= 1;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &wrong_env),
        Err(ModuleCertificateError::EnvironmentMismatch)
    ));

    let mut name = certificate.clone();
    name.specification_name = "other".into();
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &name),
        Err(ModuleCertificateError::SpecificationNameMismatch)
    ));

    let mut obligations = certificate.clone();
    obligations.obligations.pop();
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &obligations),
        Err(ModuleCertificateError::ObligationsMismatch)
    ));

    let mut theorem = certificate.clone();
    theorem.theorem = "Other/1".into();
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &theorem),
        Err(ModuleCertificateError::TheoremMismatch)
    ));
}

#[test]
fn rejects_source_and_contract_tampering() {
    let (module, contract) = inputs();
    let env = Env::default();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();

    let changed_module = parse_module(
        "(declare id (-> Bool Bool)) (define id (lambda (x) (if x #t #f))) \
         (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) \
         (id #t)",
    )
    .unwrap();
    assert!(matches!(
        check_module_certificate(&changed_module, &env, &contract, &certificate),
        Err(ModuleCertificateError::TypedIrDigestMismatch)
    ));

    let changed_contract = parse_module_contract(
        "(module-contract bool-module \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration answer (contract answer-unit-renamed (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    assert!(matches!(
        check_module_certificate(&module, &env, &changed_contract, &certificate),
        Err(ModuleCertificateError::SpecificationMismatch)
    ));
}

#[test]
fn named_module_digest_binds_names_and_order() {
    let left_module = parse_module(
        "(declare a (-> Bool Bool)) (define a (lambda (x) x)) \
         (declare b (-> Bool Bool)) (define b (lambda (x) x)) (a #t)",
    )
    .unwrap();
    let right_module = parse_module(
        "(declare b (-> Bool Bool)) (define b (lambda (x) x)) \
         (declare a (-> Bool Bool)) (define a (lambda (x) x)) (b #t)",
    )
    .unwrap();
    let left_typed = check_module(&left_module).unwrap();
    let right_typed = check_module(&right_module).unwrap();
    assert_ne!(
        digest_named_typed_module(&left_module, &left_typed),
        digest_named_typed_module(&right_module, &right_typed)
    );
}

#[test]
fn module_erasure_round_trip_and_tamper_rejection() {
    let (module, contract) = inputs();
    let env = Env::default();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();
    let report = verify_module_erasure(&module, &env, &contract, &certificate).unwrap();
    assert!(report.module_execution_equal);
    assert!(report.declaration_checks_equal);
    assert!(report.semantic_safety.all());

    let mut tampered = certificate.clone();
    tampered.computational_digest[0] ^= 1;
    assert!(verify_module_erasure(&module, &env, &contract, &tampered).is_err());
}

#[test]
fn module_certificate_rejects_unknown_json_fields() {
    let (module, contract) = inputs();
    let certificate = generate_module_certificate(&module, &Env::default(), &contract).unwrap();
    let mut json = serde_json::to_value(&certificate).unwrap();
    json["call_logs"] = serde_json::json!([]);
    assert!(serde_json::from_value::<tipo_core::ModuleCertificate>(json).is_err());
}
