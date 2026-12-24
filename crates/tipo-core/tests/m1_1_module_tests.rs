use tipo_core::{check_module, eval_module, parse_module, Type, TypeError};

#[test]
fn module_identity_function_returns_int() {
    let module =
        parse_module("(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)").unwrap();
    assert!(check_module(&module).is_ok());
    assert_eq!(eval_module(&module).result, Ok(tipo_core::Value::Int(42)));
}

#[test]
fn module_passes_owned_handle_between_functions() {
    let module = parse_module(
        "(declare pass (-> Handle Handle))\n\
         (define pass (lambda (x) (move x)))\n\
         (declare consume (-> Handle Unit))\n\
         (define consume (lambda (x) (delete x)))\n\
         (let ((h (new-handle))) (let ((h2 (pass (move h)))) (consume (move h2))))",
    )
    .unwrap();
    assert!(check_module(&module).is_ok());
    let outcome = eval_module(&module);
    assert!(outcome.result.is_ok());
    assert!(tipo_core::resource_safe(&outcome.trace));
}

#[test]
fn module_rejects_handle_copy_into_owned_parameter() {
    let module = parse_module(
        "(declare consume (-> Handle Unit))\n\
         (define consume (lambda (x) (delete x)))\n\
         (let ((h (new-handle))) (consume h))",
    )
    .unwrap();
    assert!(check_module(&module).is_err());
}

#[test]
fn module_rejects_use_after_cross_function_move() {
    let module = parse_module(
        "(declare consume (-> Handle Unit))\n\
         (define consume (lambda (x) (delete x)))\n\
         (let ((h (new-handle))) (begin (consume (move h)) (delete h)))",
    )
    .unwrap();
    assert!(matches!(
        check_module(&module),
        Err(TypeError::UseAfterMove(_))
    ));
}

#[test]
fn module_rejects_signature_mismatch() {
    let module =
        parse_module("(declare bad (-> Int Int))\n(define bad (lambda (x) #t))\n(bad 1)").unwrap();
    assert!(check_module(&module).is_err());
}

#[test]
fn module_rejects_recursive_function() {
    let module =
        parse_module("(declare loop (-> Int Int))\n(define loop (lambda (x) (loop x)))\n(loop 1)")
            .unwrap();
    assert!(check_module(&module).is_err());
}

#[test]
fn module_rejects_closure_capture() {
    let module = parse_module(
        "(declare make (-> Int Handle))\n\
         (define make (lambda (x) (let ((h (new-handle))) (lambda (y) h))))\n\
         (let ((f (make 1))) (unit))",
    )
    .unwrap();
    assert!(check_module(&module).is_err());
}

#[test]
fn module_functions_can_call_previous_declarations() {
    let module = parse_module(
        "(declare id (-> Int Int))\n\
         (define id (lambda (x) x))\n\
         (declare const (-> Int Int))\n\
         (define const (lambda (x) (id x)))\n\
         (const 7)",
    )
    .unwrap();
    assert!(check_module(&module).is_ok());
    assert_eq!(eval_module(&module).result, Ok(tipo_core::Value::Int(7)));
}

#[test]
fn typed_module_body_has_function_result_type() {
    let module =
        parse_module("(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)").unwrap();
    let typed = check_module(&module).unwrap();
    assert_eq!(typed.body.ty, Type::Int);
}
