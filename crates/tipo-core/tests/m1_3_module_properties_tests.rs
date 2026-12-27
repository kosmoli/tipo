mod support;

use std::collections::{HashMap, HashSet};

use tipo_core::{
    check_coverage_module, check_module, eval_module, eval_owned_program, eval_typed_module,
    lower_resolved_module, lower_typed_module, parse_module, resolve_module,
    terminal_resources_match, validate_execution, validate_runtime_value, Expr, ExprKind, Module,
    ModuleDecl, RegionId, ResourceId, State, Type, Value,
};

fn fresh_alpha_name(base: &str, next: &mut usize) -> String {
    let name = format!("{base}__alpha_{}", *next);
    *next += 1;
    name
}

fn alpha_rename_expr(expr: &Expr, names: &mut HashMap<String, String>, next: &mut usize) -> Expr {
    let kind = match &expr.kind {
        ExprKind::Int(value) => ExprKind::Int(*value),
        ExprKind::Bool(value) => ExprKind::Bool(*value),
        ExprKind::Unit => ExprKind::Unit,
        ExprKind::NewHandle => ExprKind::NewHandle,
        ExprKind::Var(name) => {
            ExprKind::Var(names.get(name).cloned().unwrap_or_else(|| name.clone()))
        }
        ExprKind::Lambda { param, body } => {
            let renamed = fresh_alpha_name(param, next);
            let previous = names.insert(param.clone(), renamed.clone());
            let body = alpha_rename_expr(body, names, next);
            restore_name(names, param, previous);
            ExprKind::Lambda {
                param: renamed,
                body: Box::new(body),
            }
        }
        ExprKind::Apply { func, arg } => ExprKind::Apply {
            func: Box::new(alpha_rename_expr(func, names, next)),
            arg: Box::new(alpha_rename_expr(arg, names, next)),
        },
        ExprKind::Let { name, value, body } => {
            let value = alpha_rename_expr(value, names, next);
            let renamed = fresh_alpha_name(name, next);
            let previous = names.insert(name.clone(), renamed.clone());
            let body = alpha_rename_expr(body, names, next);
            restore_name(names, name, previous);
            ExprKind::Let {
                name: renamed,
                value: Box::new(value),
                body: Box::new(body),
            }
        }
        ExprKind::If {
            cond,
            then_expr,
            else_expr,
        } => ExprKind::If {
            cond: Box::new(alpha_rename_expr(cond, names, next)),
            then_expr: Box::new(alpha_rename_expr(then_expr, names, next)),
            else_expr: Box::new(alpha_rename_expr(else_expr, names, next)),
        },
        ExprKind::Begin(exprs) => ExprKind::Begin(
            exprs
                .iter()
                .map(|expr| alpha_rename_expr(expr, names, next))
                .collect(),
        ),
        ExprKind::Move(name) => {
            ExprKind::Move(names.get(name).cloned().unwrap_or_else(|| name.clone()))
        }
        ExprKind::Delete(name) => {
            ExprKind::Delete(names.get(name).cloned().unwrap_or_else(|| name.clone()))
        }
        ExprKind::WithBorrow {
            owner,
            borrower,
            body,
        } => {
            let owner = names.get(owner).cloned().unwrap_or_else(|| owner.clone());
            let renamed = fresh_alpha_name(borrower, next);
            let previous = names.insert(borrower.clone(), renamed.clone());
            let body = alpha_rename_expr(body, names, next);
            restore_name(names, borrower, previous);
            ExprKind::WithBorrow {
                owner,
                borrower: renamed,
                body: Box::new(body),
            }
        }
        ExprKind::Read(name) => {
            ExprKind::Read(names.get(name).cloned().unwrap_or_else(|| name.clone()))
        }
    };
    Expr {
        kind,
        span: expr.span,
    }
}

fn restore_name(names: &mut HashMap<String, String>, name: &str, previous: Option<String>) {
    match previous {
        Some(previous) => {
            names.insert(name.to_string(), previous);
        }
        None => {
            names.remove(name);
        }
    }
}

fn alpha_rename_module(
    module: &Module,
    names: &mut HashMap<String, String>,
    next: &mut usize,
) -> Module {
    let mut declarations = Vec::with_capacity(module.declarations.len());
    for decl in &module.declarations {
        let value = alpha_rename_expr(&decl.value, names, next);
        let renamed = fresh_alpha_name(&decl.name, next);
        names.insert(decl.name.clone(), renamed.clone());
        declarations.push(ModuleDecl {
            name: renamed,
            ty: decl.ty.clone(),
            value,
            span: decl.span,
        });
    }
    let body = alpha_rename_expr(&module.body, names, next);
    Module { declarations, body }
}

fn generated_modules() -> Vec<Module> {
    let prelude = "(declare id (-> Int Int))\n\
                   (define id (lambda (x) x))\n\
                   (declare zero (-> Int Int))\n\
                   (define zero (lambda (x) 0))\n\
                   (declare make (-> Unit Handle))\n\
                   (define make (lambda (u) (new-handle)))\n\
                   (declare pass (-> Handle Handle))\n\
                   (define pass (lambda (x) (move x)))\n\
                   (declare consume (-> Handle Unit))\n\
                   (define consume (lambda (x) (delete x)))\n\
                   (declare fetch (-> Unit (-> Int Int)))\n\
                   (define fetch (lambda (u) id))\n\
                   (declare shadow (-> (-> Int Int) Int))\n\
                   (define shadow (lambda (id) (id 1)))\n";

    let mut bodies = Vec::new();
    for n in 0..20 {
        for body in [
            format!("(id {n})"),
            format!("(zero {n})"),
            format!("(let ((id zero)) (id {n}))"),
            format!("(if #t (id {n}) (zero {n}))"),
            format!("(begin (id {n}) (zero {n}))"),
        ] {
            bodies.push(body);
        }
    }
    bodies.extend([
        "(let ((h (make (unit)))) (consume (move h)))".to_string(),
        "(let ((h (make (unit)))) (let ((h2 (pass (move h)))) (consume (move h2))))".to_string(),
        "(let ((h (make (unit)))) (with-borrow h b (read b)))".to_string(),
        "(let ((h (make (unit)))) (with-borrow h id (fetch (unit))))".to_string(),
        "(fetch (unit))".to_string(),
        "(let ((f (fetch (unit)))) (f 42))".to_string(),
        "(shadow zero)".to_string(),
        "(id (zero 42))".to_string(),
        "(consume (make (unit)))".to_string(),
        "(let ((h (make (unit)))) (begin (delete h) (delete h)))".to_string(),
        "(let ((h (make (unit)))) (pass h))".to_string(),
        "(let ((h (make (unit)))) (with-borrow h b (delete h)))".to_string(),
        "(let ((h (make (unit)))) (let ((escaped (with-borrow h b b))) (read escaped)))"
            .to_string(),
    ]);

    let contexts = [
        "{body}".to_string(),
        "(begin (unit) {body})".to_string(),
        "(if #t {body} {body})".to_string(),
        "(if #f {body} {body})".to_string(),
        "(let ((local id)) {body})".to_string(),
        "(let ((local zero)) {body})".to_string(),
        "(let ((h (make (unit)))) (with-borrow h borrow {body}))".to_string(),
        "(let ((h (make (unit)))) (begin (with-borrow h borrow (read borrow)) {body}))".to_string(),
    ];

    let mut sources = Vec::new();
    let mut seen = HashSet::new();
    for body in bodies {
        for context in &contexts {
            let source = format!("{prelude}\n{}", context.replace("{body}", &body));
            if seen.insert(source.clone()) {
                sources.push(source);
            }
        }
    }
    assert_eq!(sources.len(), 904);
    sources
        .into_iter()
        .map(|source| parse_module(&source).unwrap())
        .collect()
}

#[test]
fn generated_modules_satisfy_checker_evaluator_consistency() {
    let modules = generated_modules();
    let mut accepted = 0;
    let mut rejected = 0;
    for module in modules {
        let resolved = resolve_module(&module).unwrap();
        let legacy = eval_module(&module);
        let owned = eval_owned_program(&lower_resolved_module(&resolved));
        support::assert_same_outcome(&legacy, &owned, &format!("{module:#?}"));
        match check_module(&module) {
            Ok(typed) => {
                accepted += 1;
                let ir = lower_typed_module(&typed);
                check_coverage_module(&typed, &ir).unwrap();
                let outcome = eval_typed_module(&typed);
                support::assert_same_outcome(&legacy, &outcome, &format!("{module:#?}"));
                assert!(
                    outcome.result.is_ok(),
                    "checker accepted but evaluator failed: {module:#?}\n{outcome:#?}"
                );
                validate_execution(&outcome, &typed.body.ty).unwrap_or_else(|error| {
                    panic!("invalid module execution: {module:#?}\n{error}\n{outcome:#?}")
                });
            }
            Err(_) => rejected += 1,
        }
    }
    assert!(accepted > 0);
    assert!(rejected > 0);
}

#[test]
fn generated_modules_are_execution_alpha_invariant() {
    for module in generated_modules() {
        let renamed = alpha_rename_module(&module, &mut HashMap::new(), &mut 0);
        let left_check = check_module(&module);
        let right_check = check_module(&renamed);
        assert_eq!(
            left_check.is_ok(),
            right_check.is_ok(),
            "alpha check mismatch"
        );
        if let (Ok(left_typed), Ok(right_typed)) = (left_check, right_check) {
            assert_eq!(left_typed.body.ty, right_typed.body.ty);
            let left = eval_module(&module);
            let right = eval_module(&renamed);
            support::assert_same_outcome(&left, &right, &format!("{module:#?}"));
        }
    }
}

#[test]
fn runtime_type_validation_rejects_unknown_handle() {
    assert!(validate_runtime_value(
        &Value::Handle(ResourceId(9)),
        &Type::Handle,
        &State::default(),
    )
    .is_err());
}

#[test]
fn runtime_type_validation_rejects_expired_borrow() {
    let module = parse_module("(let ((h (new-handle))) (with-borrow h b b))").unwrap();
    let outcome = eval_module(&module);
    let value = outcome.result.as_ref().unwrap();
    assert!(matches!(value, tipo_core::Value::Borrow { .. }));
    assert!(
        validate_runtime_value(value, &Type::Ref(RegionId(0)), &outcome.terminal_state).is_err()
    );
}

#[test]
fn generated_handle_return_modules_validate_terminal_state() {
    for value in 0..128 {
        let source = format!(
            "(declare make (-> Unit Handle))\n\
             (define make (lambda (u) (new-handle)))\n\
             (let ((unused {value})) (make (unit)))"
        );
        let module = parse_module(&source).unwrap();
        let typed = check_module(&module).unwrap();
        let ir = lower_typed_module(&typed);
        check_coverage_module(&typed, &ir).unwrap();
        let outcome = eval_typed_module(&typed);
        assert!(matches!(outcome.result, Ok(Value::Handle(_))), "{source}");
        validate_execution(&outcome, &typed.body.ty)
            .unwrap_or_else(|error| panic!("invalid handle-return module: {source}\n{error}"));
    }
}

#[test]
fn terminal_resources_match_requires_exact_reachable_set() {
    let mut state = State::default();
    state
        .ownership
        .insert(ResourceId(0), tipo_core::ResourceState::Owned);
    state
        .ownership
        .insert(ResourceId(1), tipo_core::ResourceState::Owned);
    assert!(!terminal_resources_match(&state, &Value::Unit));
    assert!(!terminal_resources_match(
        &state,
        &Value::Handle(ResourceId(0))
    ));
    state
        .ownership
        .insert(ResourceId(1), tipo_core::ResourceState::Deleted);
    assert!(terminal_resources_match(
        &state,
        &Value::Handle(ResourceId(0))
    ));
}
