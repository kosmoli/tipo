use tipo_core::{
    check_certificate, check_module, check_module_certificate, check_program_correct,
    check_resolved, derive_semantic_safety, digest_effect_ir, erase_program_correct,
    generate_certificate, generate_module_certificate, parse_contract, parse_module,
    parse_module_contract, parse_program, resolve, verify_erasure, verify_module_erasure,
    CertificateError, EffectIr, EffectSummary, Env, LoanId, ModuleCertificateError, ResourceId,
    Trace, TraceEvent,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn contract() -> tipo_core::Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

fn module_inputs() -> (tipo_core::Module, tipo_core::ModuleContract) {
    (
        parse_module(
            "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
             (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) \
             (id #t)",
        )
        .unwrap(),
        parse_module_contract(
            "(module-contract bool-module \
               (declaration id \
                 (contract id-bool \
                   (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
               (declaration answer \
                 (contract answer-unit \
                   (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
               (body \
                 (contract body-bool (require #t) (ensure (result) (= result #t)))))",
        )
        .unwrap(),
    )
}

#[test]
fn literal_and_variable_summaries_are_empty() {
    assert_eq!(
        EffectIr::infer_expr(&typed("(unit)")).summary,
        EffectSummary::default()
    );
    assert_eq!(
        EffectIr::infer_expr(&typed("42")).summary,
        EffectSummary::default()
    );
    assert_eq!(
        EffectIr::infer_expr(&typed("(let ((x 1)) x)")).summary,
        EffectSummary::default().union(EffectSummary {
            drop: true,
            ..EffectSummary::default()
        })
    );
}

#[test]
fn resource_operations_set_exact_summary_flags() {
    let allocate = EffectIr::infer_expr(&typed("(new-handle)")).summary;
    assert!(allocate.allocate);
    assert!(!allocate.move_owned);
    assert!(!allocate.delete);
    assert!(!allocate.drop);

    let move_owned = EffectIr::infer_expr(&typed("(let ((h (new-handle))) (move h))")).summary;
    assert!(move_owned.move_owned);

    let delete = EffectIr::infer_expr(&typed("(let ((h (new-handle))) (delete h))")).summary;
    assert!(delete.delete);

    let borrow = EffectIr::infer_expr(&typed(
        "(let ((h (new-handle))) (with-borrow h b (read b)))",
    ))
    .summary;
    assert!(borrow.borrow_start);
    assert!(borrow.borrow_end);
    assert!(borrow.borrow_read);
}

#[test]
fn let_begin_and_function_cleanup_are_conservative() {
    let let_unit = EffectIr::infer_expr(&typed("(let ((x 1)) x)")).summary;
    assert!(let_unit.drop);

    let begin = EffectIr::infer_expr(&typed("(begin (unit) (unit))")).summary;
    assert!(begin.drop);

    let module =
        parse_module("(declare id (-> Bool Bool)) (define id (lambda (x) x)) (id #t)").unwrap();
    let typed_module = check_module(&module).unwrap();
    assert!(
        EffectIr::infer_expr(&typed_module.declarations[0].value)
            .summary
            .drop
    );
    assert!(EffectIr::infer_module(&typed_module).summary.drop);
}

#[test]
fn if_and_module_summaries_union_all_children() {
    let conditional = EffectIr::infer_expr(&typed(
        "(if #t (let ((h (new-handle))) (unit)) (let ((h (new-handle))) (delete h)))",
    ))
    .summary;
    assert!(conditional.allocate);

    let (module, _) = module_inputs();
    let typed_module = check_module(&module).unwrap();
    let summary = EffectIr::infer_module(&typed_module).summary;
    assert!(summary.drop);
}

#[test]
fn event_coverage_accepts_only_matching_internal_events() {
    let all = EffectSummary {
        allocate: true,
        move_owned: true,
        delete: true,
        drop: true,
        borrow_start: true,
        borrow_end: true,
        borrow_read: true,
    };
    let normal = [
        TraceEvent::Allocate(ResourceId(0)),
        TraceEvent::Move(ResourceId(0)),
        TraceEvent::Delete(ResourceId(0)),
        TraceEvent::Drop(ResourceId(0)),
        TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::BorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
        TraceEvent::ReadBorrow {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
    ];
    for event in normal {
        assert!(all.allows(&event), "{event:?}");
    }

    let errors = [
        TraceEvent::DoubleDelete(ResourceId(0)),
        TraceEvent::UseAfterFree(ResourceId(0)),
        TraceEvent::DeleteWhileBorrowed(ResourceId(0)),
        TraceEvent::DropWhileBorrowed(ResourceId(0)),
        TraceEvent::MoveWhileBorrowed(ResourceId(0)),
        TraceEvent::UseAfterMove(ResourceId(0)),
        TraceEvent::InvalidDelete(ResourceId(0)),
        TraceEvent::InvalidRead(ResourceId(0)),
        TraceEvent::UseAfterBorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
    ];
    for event in errors {
        assert!(!all.allows(&event), "{event:?}");
    }

    let mut trace = Trace::default();
    trace.push(TraceEvent::Allocate(ResourceId(0)));
    assert!(EffectIr::infer_expr(&typed("(new-handle)")).is_safe(&trace));
    assert!(!EffectIr::infer_expr(&typed("(unit)")).is_safe(&trace));
}

#[test]
fn effect_digest_is_stable_and_sensitive() {
    let pure = EffectIr::infer_expr(&typed("(unit)"));
    let pure_again = EffectIr::infer_expr(&typed("(unit)"));
    let allocate = EffectIr::infer_expr(&typed("(new-handle)"));
    assert_eq!(pure.digest(), pure_again.digest());
    assert_eq!(pure.digest(), digest_effect_ir(&pure));
    assert_ne!(pure.digest(), allocate.digest());

    let mut changed = pure.clone();
    changed.version += 1;
    assert_ne!(pure.digest(), changed.digest());
}

#[test]
fn certificate_report_and_erasure_bind_effect_ir() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let certificate = generate_certificate(&typed, &env, &contract);
    let expected = EffectIr::infer_expr(&typed).digest();
    assert_eq!(certificate.effect_ir_digest, expected);

    let report = check_certificate(&typed, &env, &contract, &certificate).unwrap();
    assert_eq!(report.effect_ir_digest, expected);

    let correct = check_program_correct(&typed, &env, &contract, &certificate).unwrap();
    assert_eq!(correct.effect_ir.digest(), expected);
    assert!(derive_semantic_safety(&correct).effect_safe);

    let erased = erase_program_correct(&correct);
    assert_eq!(erased.effect_ir_digest, expected);
    let erasure = verify_erasure(&typed, &env, &contract, &certificate).unwrap();
    assert_eq!(erasure.erased.effect_ir_digest, expected);
}

#[test]
fn certificate_rejects_effect_digest_and_theorem_tampering() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let env = Env::fixture();
    let contract = contract();
    let mut certificate = generate_certificate(&typed, &env, &contract);
    certificate.effect_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &certificate),
        Err(CertificateError::EffectIrDigestMismatch)
    ));

    let mut certificate = generate_certificate(&typed, &env, &contract);
    certificate.theorem = "DerivationCorrect/1".into();
    assert!(matches!(
        check_certificate(&typed, &env, &contract, &certificate),
        Err(CertificateError::TheoremMismatch)
    ));
}

#[test]
fn module_certificate_and_erasure_bind_effect_ir() {
    let (module, contract) = module_inputs();
    let env = Env::fixture();
    let certificate = generate_module_certificate(&module, &env, &contract).unwrap();
    let typed = check_module(&module).unwrap();
    let expected = EffectIr::infer_module(&typed).digest();
    assert_eq!(certificate.effect_ir_digest, expected);

    let correct = check_module_certificate(&module, &env, &contract, &certificate).unwrap();
    assert_eq!(correct.report.effect_ir_digest, expected);
    assert_eq!(correct.effect_ir.digest(), expected);

    let erasure = verify_module_erasure(&module, &env, &contract, &certificate).unwrap();
    assert_eq!(erasure.erased.effect_ir_digest, expected);
    assert!(erasure.semantic_safety.effect_safe);
}

#[test]
fn module_certificate_rejects_effect_digest_tampering() {
    let (module, contract) = module_inputs();
    let env = Env::fixture();
    let mut certificate = generate_module_certificate(&module, &env, &contract).unwrap();
    certificate.effect_ir_digest[0] ^= 0xff;
    assert!(matches!(
        check_module_certificate(&module, &env, &contract, &certificate),
        Err(ModuleCertificateError::EffectIrDigestMismatch)
    ));
}
