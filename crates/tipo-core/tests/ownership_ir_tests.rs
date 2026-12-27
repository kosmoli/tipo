use tipo_core::{
    check_coverage_expr, check_resolved, lower_typed, parse_program, resolve, CleanupAction,
    CleanupReason, OwnedExprKind, Ownership, TypedExprKind,
};

fn typed(source: &str) -> tipo_core::TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    check_resolved(&resolved).unwrap()
}

fn cleanups(source: &str) -> Vec<(CleanupReason, Option<tipo_core::BindingId>)> {
    let ir = lower_typed(&typed(source));
    let mut nodes = Vec::new();
    collect(&ir, &mut nodes);
    nodes
}

fn raw_cleanups(source: &str) -> Vec<(CleanupReason, Option<tipo_core::BindingId>)> {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    let ir = tipo_core::lower_resolved(&resolved);
    let mut nodes = Vec::new();
    collect(&ir, &mut nodes);
    nodes
}

fn collect(
    expr: &tipo_core::OwnedExpr,
    out: &mut Vec<(CleanupReason, Option<tipo_core::BindingId>)>,
) {
    match &expr.kind {
        OwnedExprKind::Int(_)
        | OwnedExprKind::Bool(_)
        | OwnedExprKind::Unit
        | OwnedExprKind::NewHandle
        | OwnedExprKind::Var(_)
        | OwnedExprKind::Move(_)
        | OwnedExprKind::Delete(_)
        | OwnedExprKind::Read(_) => {}
        OwnedExprKind::Lambda {
            body,
            return_cleanup,
            ..
        } => {
            collect_plan(return_cleanup, out);
            collect(body, out);
        }
        OwnedExprKind::Apply {
            func,
            arg,
            on_callee_error,
            on_non_callable,
            ..
        } => {
            collect_plan(on_callee_error, out);
            collect_plan(on_non_callable, out);
            collect(func, out);
            collect(arg, out);
        }
        OwnedExprKind::Let {
            value,
            body,
            cleanup,
            ..
        } => {
            collect_plan(cleanup, out);
            collect(value, out);
            collect(body, out);
        }
        OwnedExprKind::If {
            cond,
            then_expr,
            else_expr,
            bad_cond_cleanup,
            ..
        } => {
            collect_plan(bad_cond_cleanup, out);
            collect(cond, out);
            collect(then_expr, out);
            collect(else_expr, out);
        }
        OwnedExprKind::Begin {
            steps,
            tail,
            error_tail_cleanup,
            ..
        } => {
            for step in steps {
                match step {
                    tipo_core::OwnedStmt::Eval(expr) => collect(expr, out),
                    tipo_core::OwnedStmt::Cleanup(plan) => collect_plan(plan, out),
                }
            }
            collect_plan(error_tail_cleanup, out);
            collect(tail, out);
        }
        OwnedExprKind::WithBorrow { body, cleanup, .. } => {
            collect_plan(cleanup, out);
            collect(body, out);
        }
    }
}

fn collect_plan(
    plan: &[tipo_core::CleanupNode],
    out: &mut Vec<(CleanupReason, Option<tipo_core::BindingId>)>,
) {
    for node in plan {
        let binding = match node.action {
            CleanupAction::DropBinding { binding, .. } => Some(binding),
            _ => None,
        };
        out.push((node.reason, binding));
    }
}

#[test]
fn lowering_let_handle_inserts_scope_drop() {
    let nodes = cleanups("(let ((h (new-handle))) (unit))");
    assert_eq!(
        nodes,
        vec![(CleanupReason::LetScope, Some(tipo_core::BindingId(0)))]
    );
}

#[test]
fn lowering_lambda_handle_parameter_inserts_return_drop() {
    let source = "(declare f (-> Handle Unit))\n(define f (lambda (h) (unit)))\n(unit)";
    let module = tipo_core::parse_module(source).unwrap();
    let typed_module = tipo_core::check_module(&module).unwrap();
    let ir = lower_typed(&typed_module.declarations[0].value);
    assert!(matches!(ir.kind, OwnedExprKind::Lambda { .. }));
    let mut nodes = Vec::new();
    collect(&ir, &mut nodes);
    assert_eq!(
        nodes,
        vec![(CleanupReason::Parameter, Some(tipo_core::BindingId(1)))]
    );
}

#[test]
fn lowering_begin_inserts_temporary_and_error_tail_drops() {
    let nodes = cleanups("(begin (new-handle) (new-handle))");
    assert_eq!(
        nodes,
        vec![
            (CleanupReason::Temporary, None),
            (CleanupReason::BeginTail, None)
        ]
    );
}

#[test]
fn lowering_if_inserts_condition_drop() {
    let nodes = raw_cleanups("(if (new-handle) (unit) (unit))");
    assert_eq!(nodes, vec![(CleanupReason::Condition, None)]);
}

#[test]
fn lowering_apply_inserts_both_argument_error_drops() {
    let source = "(declare f (-> Handle Unit))\n(define f (lambda (h) (unit)))\n(f (new-handle))";
    let module = tipo_core::parse_module(source).unwrap();
    let typed_module = tipo_core::check_module(&module).unwrap();
    let ir = lower_typed(&typed_module.body);
    let mut nodes = Vec::new();
    collect(&ir, &mut nodes);
    assert_eq!(
        nodes,
        vec![
            (CleanupReason::ArgumentCalleeError, None),
            (CleanupReason::ArgumentNonCallable, None)
        ]
    );
}

#[test]
fn lowering_borrow_inserts_end_borrow_cleanup() {
    let nodes = cleanups("(let ((h (new-handle))) (with-borrow h b (read b)))");
    assert_eq!(
        nodes,
        vec![
            (CleanupReason::LetScope, Some(tipo_core::BindingId(0))),
            (CleanupReason::BorrowEnd, None)
        ]
    );
}

#[test]
fn coverage_rejects_structure_mismatch() {
    let typed = typed("(new-handle)");
    let mut ir = lower_typed(&typed);
    ir.kind = OwnedExprKind::Int(0);
    assert!(check_coverage_expr(&typed, &ir).is_err());
}

#[test]
fn coverage_accepts_canonical_lowering() {
    let typed = typed("(let ((h (new-handle))) (with-borrow h b (read b)))");
    let ir = lower_typed(&typed);
    let report = check_coverage_expr(&typed, &ir).unwrap();
    assert_eq!(report.obligations, 2);
    assert_eq!(report.cleanups, 2);
}

#[test]
fn coverage_rejects_missing_drop() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let mut ir = lower_typed(&typed);
    let OwnedExprKind::Let { cleanup, .. } = &mut ir.kind else {
        panic!("expected let");
    };
    cleanup.clear();
    assert!(check_coverage_expr(&typed, &ir).is_err());
}

#[test]
fn coverage_rejects_duplicate_drop() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let mut ir = lower_typed(&typed);
    let OwnedExprKind::Let { cleanup, .. } = &mut ir.kind else {
        panic!("expected let");
    };
    cleanup.push(cleanup[0].clone());
    assert!(check_coverage_expr(&typed, &ir).is_err());
}

#[test]
fn coverage_rejects_orphan_cleanup() {
    let typed = typed("(let ((x 1)) (unit))");
    let mut ir = lower_typed(&typed);
    let OwnedExprKind::Let { cleanup, .. } = &mut ir.kind else {
        panic!("expected let");
    };
    cleanup.push(tipo_core::CleanupNode {
        span: typed.span,
        reason: CleanupReason::LetScope,
        action: CleanupAction::DropBinding {
            binding: tipo_core::BindingId(0),
            keep_result: true,
        },
    });
    assert!(check_coverage_expr(&typed, &ir).is_err());
}

#[test]
fn coverage_rejects_wrong_cleanup_reason() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let mut ir = lower_typed(&typed);
    let OwnedExprKind::Let { cleanup, .. } = &mut ir.kind else {
        panic!("expected let");
    };
    cleanup[0].reason = CleanupReason::Temporary;
    assert!(check_coverage_expr(&typed, &ir).is_err());
}

#[test]
fn typed_handle_ownership_is_preserved_by_lowering() {
    let typed = typed("(new-handle)");
    assert_eq!(typed.ownership, Ownership::Owned);
    assert!(matches!(typed.kind, TypedExprKind::NewHandle));
    let ir = lower_typed(&typed);
    assert!(matches!(ir.kind, OwnedExprKind::NewHandle));
}
