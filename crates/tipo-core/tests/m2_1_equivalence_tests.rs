mod support;

use tipo_core::{
    check_coverage_expr, check_coverage_module, check_module, check_resolved, eval, eval_module,
    eval_owned, eval_owned_program, eval_typed, eval_typed_module, lower_resolved,
    lower_resolved_module, lower_typed, lower_typed_module, parse_module, parse_program, resolve,
    resolve_module,
};

#[test]
fn raw_expression_lowering_preserves_semantics() {
    let cases = [
        "(let ((h (new-handle))) (unit))",
        "(begin (new-handle) (new-handle) (unit))",
        "(let ((h (new-handle))) (move h))",
        "(let ((h (new-handle))) (delete h))",
        "(let ((h (new-handle))) (with-borrow h b (read b)))",
        "(let ((h (new-handle))) (begin (read h) (move h)))",
        "(let ((h (new-handle))) (begin (read h) (new-handle)))",
        "(if (new-handle) (unit) (unit))",
        "(let ((f 1)) (f (new-handle)))",
        "(let ((f (new-handle))) (begin (move f) (f (new-handle))))",
    ];
    for source in cases {
        let program = parse_program(source).unwrap();
        let resolved = resolve(&program).unwrap();
        let legacy = eval(&program);
        let owned = eval_owned(&lower_resolved(&resolved));
        support::assert_same_outcome(&legacy, &owned, source);
    }
}

#[test]
fn typed_expression_lowering_preserves_semantics_and_coverage() {
    let cases = [
        "(let ((h (new-handle))) (unit))",
        "(begin (new-handle) (new-handle) (unit))",
        "(let ((h (new-handle))) (move h))",
        "(let ((h (new-handle))) (delete h))",
        "(let ((h (new-handle))) (with-borrow h b (read b)))",
        "(let ((h (new-handle))) (let ((h2 (new-handle))) (move h)))",
    ];
    for source in cases {
        let program = parse_program(source).unwrap();
        let resolved = resolve(&program).unwrap();
        let typed = check_resolved(&resolved).unwrap();
        let ir = lower_typed(&typed);
        check_coverage_expr(&typed, &ir).unwrap();
        let legacy = eval(&program);
        let owned = eval_typed(&typed);
        support::assert_same_outcome(&legacy, &owned, source);
    }
}

#[test]
fn raw_module_lowering_preserves_semantics() {
    let cases = [
        "(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)",
        "(declare make (-> Unit Handle))\n(define make (lambda (u) (new-handle)))\n(make (unit))",
        "(declare pass (-> Handle Handle))\n(define pass (lambda (h) (move h)))\n(pass (new-handle))",
        "(declare ignore (-> Handle Unit))\n(define ignore (lambda (h) (unit)))\n(ignore (new-handle))",
        "(declare bad (-> Handle Unit))\n(define bad (lambda (h) (unit)))\n(let ((h (new-handle))) (begin (read h) (move h)))",
    ];
    for source in cases {
        let module = parse_module(source).unwrap();
        let resolved = resolve_module(&module).unwrap();
        let legacy = eval_module(&module);
        let owned = eval_owned_program(&lower_resolved_module(&resolved));
        support::assert_same_outcome(&legacy, &owned, source);
    }
}

#[test]
fn typed_module_lowering_preserves_semantics_and_coverage() {
    let cases = [
        "(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)",
        "(declare make (-> Unit Handle))\n(define make (lambda (u) (new-handle)))\n(make (unit))",
        "(declare pass (-> Handle Handle))\n(define pass (lambda (h) (move h)))\n(pass (new-handle))",
        "(declare ignore (-> Handle Unit))\n(define ignore (lambda (h) (unit)))\n(ignore (new-handle))",
        "(declare consume (-> Handle Unit))\n(define consume (lambda (h) (delete h)))\n(let ((h (new-handle))) (consume (move h)))",
    ];
    for source in cases {
        let module = parse_module(source).unwrap();
        let typed = check_module(&module).unwrap();
        let ir = lower_typed_module(&typed);
        check_coverage_module(&typed, &ir).unwrap();
        let legacy = eval_module(&module);
        let owned = eval_typed_module(&typed);
        support::assert_same_outcome(&legacy, &owned, source);
    }
}
