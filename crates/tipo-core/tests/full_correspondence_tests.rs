use tipo_core::proof_core_correspondence::PROOF_CORE_THEOREM;
use tipo_core::{
    check_module, check_module_correspondence_source, check_resolved,
    check_typed_proof_core_source, emit_module_correspondence_source, emit_typed_proof_core_source,
    encode_typed_proof_core_run, generate_module_certificate, parse_module, parse_module_contract,
    parse_program, resolve, Env, FullCorrespondenceError, MODULE_CORRESPONDENCE_THEOREM,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn typed_module_body(source: &str) -> tipo_core::TypedExpr {
    let module = parse_module(source).unwrap();
    let typed = check_module(&module).unwrap();
    typed.body
}

#[test]
fn bridges_literals_variables_let_begin_and_if() {
    let cases = [
        ("(unit)", "t-unit", "tt-unit"),
        ("#t", "t-bool b-true", "tt-bool"),
        ("42", "t-int", "tt-int"),
        (
            "(let ((x 41)) (begin x (if #t 42 0)))",
            "t-let tt-int",
            "tt-int",
        ),
        ("(begin)", "t-unit", "tt-unit"),
    ];
    for (source, expression, result) in cases {
        let manifest = encode_typed_proof_core_run(&typed(source)).unwrap();
        assert!(
            manifest.expression.starts_with(expression),
            "{source}: {}",
            manifest.expression
        );
        assert_eq!(manifest.result, result, "{source}");
    }
    let control =
        encode_typed_proof_core_run(&typed("(let ((x 41)) (begin x (if #t 42 0)))")).unwrap();
    assert!(control.expression.contains("t-begin"));
    assert!(control.expression.contains("t-if"));
}

#[test]
fn bridges_shadowed_move_delete_and_borrow_read() {
    let delete = typed("(let ((h (new-handle))) (let ((h (new-handle))) (delete h)))");
    assert!(encode_typed_proof_core_run(&delete).is_ok());

    let borrow = typed("(let ((h (new-handle))) (with-borrow h r (read r)))");
    assert!(encode_typed_proof_core_run(&borrow).is_ok());

    let moved = typed("(let ((h (new-handle))) (move h))");
    encode_typed_proof_core_run(&moved).unwrap();
}

#[test]
fn rejects_unsupported_typed_forms() {
    let negative = typed("-1");
    assert!(matches!(
        encode_typed_proof_core_run(&negative),
        Err(FullCorrespondenceError::UnsupportedExpression(_))
    ));

    let lambda_module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)").unwrap();
    let lambda = check_module(&lambda_module).unwrap().declarations[0]
        .value
        .clone();
    assert!(matches!(
        encode_typed_proof_core_run(&lambda),
        Err(FullCorrespondenceError::UnsupportedExpression(_))
    ));

    let application =
        typed_module_body("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)");
    assert!(matches!(
        encode_typed_proof_core_run(&application),
        Err(FullCorrespondenceError::UnsupportedExpression(_))
    ));

    let global = typed_module_body("(declare answer Int) (define answer 42) answer");
    assert!(matches!(
        encode_typed_proof_core_run(&global),
        Err(FullCorrespondenceError::UnboundGlobal(_))
    ));
}

#[test]
fn typed_proof_source_regenerates_and_checks_with_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let program = typed("(let ((h (new-handle))) (with-borrow h r (read r)))");
    let source = emit_typed_proof_core_source(&base, &program).unwrap();
    assert!(check_typed_proof_core_source(&base, &program, PROOF_CORE_THEOREM, &source).is_ok());
    assert!(check_typed_proof_core_source(
        &base,
        &program,
        PROOF_CORE_THEOREM,
        &format!("{source}\n-- tampered\n")
    )
    .is_err());

    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
    let receipt = check_antt_proof(&config, &source, PROOF_CORE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1826);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}

fn module_inputs() -> (
    tipo_core::Module,
    tipo_core::ModuleContract,
    tipo_core::ModuleCertificate,
) {
    let module = parse_module(
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
         (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) \
         (unit)",
    )
    .unwrap();
    let contract = parse_module_contract(
        "(module-contract bool-module \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let certificate = generate_module_certificate(&module, &Env::fixture(), &contract).unwrap();
    (module, contract, certificate)
}

#[test]
fn module_correspondence_source_regenerates_and_checks_with_real_antt() {
    use std::path::PathBuf;
    use tipo_core::{check_antt_proof, AnttConfig, ANTT_EXPECTED_COMMIT};

    let base = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let (module, contract, certificate) = module_inputs();
    let source =
        emit_module_correspondence_source(&base, &module, &Env::fixture(), &contract, &certificate)
            .unwrap();
    let manifest = check_module_correspondence_source(
        &base,
        &module,
        &Env::fixture(),
        &contract,
        &certificate,
        MODULE_CORRESPONDENCE_THEOREM,
        &source,
    )
    .unwrap();
    assert_eq!(manifest.evidence_count, 4);
    assert!(manifest.body_evidence);
    assert!(check_module_correspondence_source(
        &base,
        &module,
        &Env::fixture(),
        &contract,
        &certificate,
        MODULE_CORRESPONDENCE_THEOREM,
        &format!("{source}\n-- tampered\n")
    )
    .is_err());

    let mut config = AnttConfig::new("/home/komo/works/tipo-tools/rattle/antt/target/release/antt");
    config.source = Some(PathBuf::from("/home/komo/works/tipo-tools/rattle"));
    config.expected_commit = Some(ANTT_EXPECTED_COMMIT.into());
    let receipt = check_antt_proof(&config, &source, MODULE_CORRESPONDENCE_THEOREM).unwrap();
    assert_eq!(receipt.admitted, 1837);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}

#[test]
fn module_correspondence_includes_closed_constant_declaration() {
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let module = parse_module("(declare answer Int) (define answer 42) (unit)").unwrap();
    let contract = parse_module_contract(
        "(module-contract constants \
           (declaration answer (contract answer-int (require #t) (ensure (result) (= result 42)))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let certificate = generate_module_certificate(&module, &Env::fixture(), &contract).unwrap();
    let source =
        emit_module_correspondence_source(&base, &module, &Env::fixture(), &contract, &certificate)
            .unwrap();
    assert!(source.contains("tipoFullModuleDecl0Safety"));
    assert!(source.contains("CommittedProofCoreSafety"));
}

#[test]
fn module_correspondence_rejects_global_dependent_function_bodies() {
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let module = parse_module(
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
         (declare call (-> Bool Bool)) (define call (lambda (x) (id x))) \
         (unit)",
    )
    .unwrap();
    let contract = parse_module_contract(
        "(module-contract globals \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration call (contract call-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let certificate = generate_module_certificate(&module, &Env::fixture(), &contract).unwrap();
    assert!(emit_module_correspondence_source(
        &base,
        &module,
        &Env::fixture(),
        &contract,
        &certificate,
    )
    .is_err());
}

#[test]
fn module_correspondence_rejects_unsupported_contract_predicates() {
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)").unwrap();
    let contract = parse_module_contract(
        "(module-contract unsupported \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (not #f))))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let certificate = generate_module_certificate(&module, &Env::fixture(), &contract).unwrap();
    assert!(emit_module_correspondence_source(
        &base,
        &module,
        &Env::fixture(),
        &contract,
        &certificate,
    )
    .is_err());
}

#[test]
fn module_correspondence_uses_digest_only_body_fallback() {
    let base = std::fs::read_to_string(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt"),
    )
    .unwrap();
    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)").unwrap();
    let contract = parse_module_contract(
        "(module-contract fallback \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();
    let certificate = generate_module_certificate(&module, &Env::fixture(), &contract).unwrap();
    let source =
        emit_module_correspondence_source(&base, &module, &Env::fixture(), &contract, &certificate)
            .unwrap();
    let manifest = check_module_correspondence_source(
        &base,
        &module,
        &Env::fixture(),
        &contract,
        &certificate,
        MODULE_CORRESPONDENCE_THEOREM,
        &source,
    )
    .unwrap();
    assert!(!manifest.body_evidence);
    assert!(!source.contains("tipoFullModuleBodySafety"));
}
