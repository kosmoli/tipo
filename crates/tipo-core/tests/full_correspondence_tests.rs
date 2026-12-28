use tipo_core::proof_core_correspondence::PROOF_CORE_THEOREM;
use tipo_core::{
    check_module, check_resolved, check_typed_proof_core_source, emit_typed_proof_core_source,
    encode_typed_proof_core_run, parse_module, parse_program, resolve, FullCorrespondenceError,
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
    assert_eq!(receipt.admitted, 544);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
}
