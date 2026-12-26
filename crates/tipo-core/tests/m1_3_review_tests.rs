use tipo_core::{
    check_module, eval_module, parse_module, parse_program, validate_trace, LoanId, ResourceId,
    Trace, TraceEvent, TypeError, Value,
};

#[test]
fn rejects_top_level_handle_declaration() {
    let module = parse_module("(declare h Handle)\n(define h (new-handle))\n(unit)").unwrap();
    assert!(matches!(
        check_module(&module),
        Err(TypeError::TopLevelAffineResource(_))
    ));
}

#[test]
fn rejects_global_handle_double_return() {
    let module = parse_module(
        "(declare h Handle)\n\
         (define h (new-handle))\n\
         (declare get (-> Unit Handle))\n\
         (define get (lambda (u) h))\n\
         (let ((a (get (unit))))\n\
           (let ((b (get (unit))))\n\
             (begin (delete a) (delete b))))",
    )
    .unwrap();
    assert!(matches!(
        check_module(&module),
        Err(TypeError::TopLevelAffineResource(_))
    ));
}

#[test]
fn lexical_scope_ignores_caller_shadow() {
    let module = parse_module(
        "(declare id (-> Int Int))\n\
         (define id (lambda (x) x))\n\
         (declare f (-> Int Int))\n\
         (define f (lambda (x) (id x)))\n\
         (declare zero (-> Int Int))\n\
         (define zero (lambda (x) 0))\n\
         (let ((id zero)) (f 42))",
    )
    .unwrap();
    assert!(check_module(&module).is_ok());
    assert_eq!(eval_module(&module).result, Ok(Value::Int(42)));
}

#[test]
fn lexical_scope_returns_global_function_not_borrow() {
    let module = parse_module(
        "(declare id (-> Int Int))\n\
         (define id (lambda (x) x))\n\
         (declare fetch (-> Unit (-> Int Int)))\n\
         (define fetch (lambda (u) id))\n\
         (let ((h (new-handle)))\n\
           (with-borrow h id (fetch (unit))))",
    )
    .unwrap();
    assert!(check_module(&module).is_ok());
    let outcome = eval_module(&module);
    assert!(matches!(outcome.result, Ok(Value::Function { .. })));
}

#[test]
fn accidental_recursion_is_lexical_not_recursive() {
    let module = parse_module(
        "(declare id (-> Int Int))\n\
         (define id (lambda (x) x))\n\
         (declare f (-> Int Int))\n\
         (define f (lambda (x) (id x)))\n\
         (let ((id f)) (f 42))",
    )
    .unwrap();
    assert!(check_module(&module).is_ok());
    assert_eq!(eval_module(&module).result, Ok(Value::Int(42)));
}

#[test]
fn borrow_after_delete_reports_use_after_delete() {
    let program =
        parse_program("(let ((h (new-handle))) (begin (delete h) (with-borrow h b (read b))))")
            .unwrap();
    assert!(matches!(
        tipo_core::check(&program),
        Err(TypeError::UseAfterDelete(_))
    ));
}

#[test]
fn rejects_duplicate_top_level_declaration() {
    assert!(
        parse_module("(declare x Int)\n(define x 1)\n(declare x Int)\n(define x 2)\nx").is_err()
    );
}

#[test]
fn rejects_declaration_after_module_body() {
    assert!(
        parse_module("(declare x Int)\n(define x 1)\nx\n(declare y Int)\n(define y 2)").is_err()
    );
}

#[test]
fn trace_validator_rejects_loan_id_reuse() {
    let mut trace = Trace::default();
    trace.push(TraceEvent::Allocate(ResourceId(0)));
    for _ in 0..2 {
        trace.push(TraceEvent::BorrowStart {
            resource: ResourceId(0),
            loan: LoanId(0),
        });
        trace.push(TraceEvent::BorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        });
    }
    assert!(validate_trace(&trace).is_err());
}
