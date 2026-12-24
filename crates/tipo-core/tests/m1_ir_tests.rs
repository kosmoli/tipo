use tipo_core::{
    check_resolved, parse_program, resolve, BindingId, Ownership, ResolvedExpr, ResolvedExprKind,
    Type,
};

fn let_binder(expr: &ResolvedExpr) -> BindingId {
    match &expr.kind {
        ResolvedExprKind::Let { binder, .. } => *binder,
        other => panic!("expected let, got {other:?}"),
    }
}

fn collect_binding_ids(expr: &ResolvedExpr, out: &mut Vec<BindingId>) {
    match &expr.kind {
        ResolvedExprKind::Let {
            binder,
            value,
            body,
        } => {
            out.push(*binder);
            collect_binding_ids(value, out);
            collect_binding_ids(body, out);
        }
        ResolvedExprKind::Var(id)
        | ResolvedExprKind::Move(id)
        | ResolvedExprKind::Delete(id)
        | ResolvedExprKind::Read(id) => out.push(*id),
        ResolvedExprKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            out.push(*owner);
            out.push(*borrower);
            collect_binding_ids(body, out);
        }
        ResolvedExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => {
            collect_binding_ids(cond, out);
            collect_binding_ids(then_expr, out);
            collect_binding_ids(else_expr, out);
        }
        ResolvedExprKind::Lambda { param, body } => {
            out.push(*param);
            collect_binding_ids(body, out);
        }
        ResolvedExprKind::Apply { func, arg } => {
            collect_binding_ids(func, out);
            collect_binding_ids(arg, out);
        }
        ResolvedExprKind::Begin(exprs) => {
            for expr in exprs {
                collect_binding_ids(expr, out);
            }
        }
        ResolvedExprKind::Int(_)
        | ResolvedExprKind::Bool(_)
        | ResolvedExprKind::Unit
        | ResolvedExprKind::NewHandle => {}
    }
}

#[test]
fn binding_ids_are_unique_across_if_branches() {
    let program = parse_program("(if #t (let ((x 1)) x) (let ((y 2)) y))").unwrap();
    let resolved = resolve(&program).unwrap();
    let ResolvedExprKind::If {
        then_expr,
        else_expr,
        ..
    } = &resolved.kind
    else {
        panic!("expected if");
    };
    assert_ne!(let_binder(then_expr), let_binder(else_expr));
}

#[test]
fn resolved_shadowing_points_to_nearest_binder() {
    let program = parse_program("(let ((x 1)) (let ((x 2)) x))").unwrap();
    let resolved = resolve(&program).unwrap();
    let ResolvedExprKind::Let {
        binder: outer,
        body,
        ..
    } = &resolved.kind
    else {
        panic!("expected outer let");
    };
    let ResolvedExprKind::Let {
        binder: inner,
        body,
        ..
    } = &body.kind
    else {
        panic!("expected inner let");
    };
    assert_ne!(*outer, *inner);
    assert_eq!(body.kind, ResolvedExprKind::Var(*inner));
}

#[test]
fn resolved_let_value_uses_outer_scope() {
    let program = parse_program("(let ((x 1)) (let ((x x)) x))").unwrap();
    let resolved = resolve(&program).unwrap();
    let ResolvedExprKind::Let {
        binder: outer,
        body,
        ..
    } = &resolved.kind
    else {
        panic!("expected outer let");
    };
    let ResolvedExprKind::Let {
        binder: inner,
        value,
        body,
    } = &body.kind
    else {
        panic!("expected inner let");
    };
    assert_eq!(value.kind, ResolvedExprKind::Var(*outer));
    assert_eq!(body.kind, ResolvedExprKind::Var(*inner));
}

#[test]
fn resolve_rejects_unbound_variable() {
    let program = parse_program("missing").unwrap();
    assert!(resolve(&program).is_err());
}

#[test]
fn alpha_equivalent_programs_have_identical_binding_id_sequences() {
    let left = resolve(
        &parse_program(
            "(let ((x (new-handle))) (with-borrow x b (let ((x (new-handle))) (delete x))))",
        )
        .unwrap(),
    )
    .unwrap();
    let right = resolve(&parse_program(
        "(let ((outer (new-handle))) (with-borrow outer borrow (let ((inner (new-handle))) (delete inner))))",
    )
    .unwrap())
    .unwrap();
    let mut left_ids = Vec::new();
    let mut right_ids = Vec::new();
    collect_binding_ids(&left, &mut left_ids);
    collect_binding_ids(&right, &mut right_ids);
    assert_eq!(left_ids, right_ids);
}

#[test]
fn typed_if_propagates_owned_handle() {
    let program =
        parse_program("(let ((x (if #t (new-handle) (new-handle)))) (delete x))").unwrap();
    let resolved = resolve(&program).unwrap();
    let typed = check_resolved(&resolved).unwrap();
    let tipo_core::TypedExprKind::Let { value, .. } = &typed.kind else {
        panic!("expected let");
    };
    assert_eq!(value.ty, Type::Handle);
    assert_eq!(value.ownership, Ownership::Owned);
}

#[test]
fn typed_begin_propagates_owned_handle() {
    let program = parse_program("(let ((x (begin (new-handle)))) (delete x))").unwrap();
    let resolved = resolve(&program).unwrap();
    let typed = check_resolved(&resolved).unwrap();
    let tipo_core::TypedExprKind::Let { value, .. } = &typed.kind else {
        panic!("expected let");
    };
    assert_eq!(value.ty, Type::Handle);
    assert_eq!(value.ownership, Ownership::Owned);
}

#[test]
fn typed_core_rejects_plain_handle_copy() {
    let program =
        parse_program("(let ((x (new-handle))) (let ((y x)) (begin (delete x) (delete y))))")
            .unwrap();
    let resolved = resolve(&program).unwrap();
    assert!(check_resolved(&resolved).is_err());
}

#[test]
fn typed_move_chain_preserves_owned_handle() {
    let program = parse_program(
        "(let ((x (new-handle))) (let ((y (move x))) (let ((z (move y))) (delete z))))",
    )
    .unwrap();
    let resolved = resolve(&program).unwrap();
    let typed = check_resolved(&resolved).unwrap();
    assert_eq!(typed.ty, Type::Unit);
}

#[test]
fn typed_borrow_copy_is_allowed_inside_region() {
    let program =
        parse_program("(let ((h (new-handle))) (with-borrow h b (let ((c b)) (read c))))").unwrap();
    let resolved = resolve(&program).unwrap();
    assert!(check_resolved(&resolved).is_ok());
}

#[test]
fn typed_with_borrow_can_return_owned_handle() {
    let program = parse_program(
        "(let ((h (new-handle))) (let ((x (with-borrow h b (new-handle)))) (delete x)))",
    )
    .unwrap();
    let resolved = resolve(&program).unwrap();
    let typed = check_resolved(&resolved).unwrap();
    let tipo_core::TypedExprKind::Let { value, .. } = &typed.kind else {
        panic!("expected let");
    };
    assert_eq!(value.ty, Type::Handle);
    assert_eq!(value.ownership, Ownership::Owned);
}
