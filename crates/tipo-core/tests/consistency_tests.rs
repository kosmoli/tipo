mod support;

use std::collections::{HashMap, HashSet};

use tipo_core::{
    check, check_coverage_expr, check_resolved, eval, eval_owned, eval_typed, lower_resolved,
    lower_typed, parse_program, resolve, resource_safe, validate_execution, Expr, ExprKind, LoanId,
    ResourceId, Trace, TraceEvent,
};

#[test]
fn resource_safe_accepts_clean_trace() {
    let mut trace = Trace::default();
    trace.push(TraceEvent::Allocate(ResourceId(0)));
    trace.push(tipo_core::TraceEvent::BorrowStart {
        resource: ResourceId(0),
        loan: LoanId(0),
    });
    trace.push(tipo_core::TraceEvent::ReadBorrow {
        resource: ResourceId(0),
        loan: LoanId(0),
    });
    trace.push(tipo_core::TraceEvent::BorrowEnd {
        resource: ResourceId(0),
        loan: LoanId(0),
    });
    trace.push(TraceEvent::Delete(ResourceId(0)));
    assert!(resource_safe(&trace));
}

#[test]
fn resource_safe_rejects_each_error_event() {
    let bad = [
        TraceEvent::DoubleDelete(ResourceId(0)),
        TraceEvent::UseAfterFree(ResourceId(0)),
        TraceEvent::DeleteWhileBorrowed(ResourceId(0)),
        TraceEvent::UseAfterMove(ResourceId(0)),
        TraceEvent::InvalidDelete(ResourceId(0)),
        TraceEvent::MoveWhileBorrowed(ResourceId(0)),
        TraceEvent::InvalidRead(ResourceId(0)),
        TraceEvent::UseAfterBorrowEnd {
            resource: ResourceId(0),
            loan: LoanId(0),
        },
    ];
    for event in bad {
        let mut trace = Trace::default();
        trace.push(event.clone());
        assert!(!resource_safe(&trace), "accepted {event:?}");
    }
}

fn push_unique(out: &mut Vec<String>, seen: &mut HashSet<String>, program: String) {
    if seen.insert(program.clone()) {
        out.push(program);
    }
}

fn generated_programs(depth: usize, has_handle: bool) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for program in [
        "0".to_string(),
        "#t".to_string(),
        "#f".to_string(),
        "(unit)".to_string(),
        "(new-handle)".to_string(),
    ] {
        push_unique(&mut out, &mut seen, program);
    }
    if depth == 0 {
        return out;
    }

    let bodies = generated_programs(depth - 1, true);
    for body in &bodies {
        push_unique(
            &mut out,
            &mut seen,
            format!("(let ((h (new-handle))) {body})"),
        );
    }

    if has_handle {
        for program in [
            "(delete h)".to_string(),
            "(move h)".to_string(),
            "(with-borrow h b (read b))".to_string(),
            "(with-borrow h b b)".to_string(),
            "(with-borrow h b (delete h))".to_string(),
            "(with-borrow h b (move h))".to_string(),
            "(with-borrow h outer (with-borrow h inner (read inner)))".to_string(),
            "(begin (with-borrow h b (read b)) (with-borrow h b (read b)))".to_string(),
            "(let ((h2 (new-handle))) (delete h2))".to_string(),
            "(let ((h2 (new-handle))) (with-borrow h b (delete h2)))".to_string(),
            "(let ((h2 (new-handle))) (begin (delete h2) (delete h)))".to_string(),
        ] {
            push_unique(&mut out, &mut seen, program);
        }
        for body in &bodies {
            for program in [
                format!("(begin (delete h) {body})"),
                format!("(begin (move h) {body})"),
                format!("(begin (with-borrow h b (read b)) {body})"),
                format!("(if #t (delete h) {body})"),
                format!("(if #t {body} (delete h))"),
                format!("(if #f (delete h) {body})"),
                format!("(if #f {body} (delete h))"),
                format!("(if #t (with-borrow h b (read b)) {body})"),
                format!("(if #f {body} (with-borrow h b (read b)))"),
                format!("(let ((h2 (new-handle))) (with-borrow h b {body}))"),
            ] {
                push_unique(&mut out, &mut seen, program);
            }
        }
    }

    out.truncate(4000);
    out
}

#[test]
fn bounded_programs_satisfy_checker_evaluator_consistency() {
    let programs = generated_programs(4, false);
    assert_eq!(programs.len(), 4000);
    let mut accepted = 0;
    let mut rejected = 0;
    for source in programs {
        let program = parse_program(&source)
            .unwrap_or_else(|error| panic!("generator produced invalid syntax: {source}: {error}"));
        let resolved = resolve(&program).unwrap();
        let legacy = eval(&program);
        let owned = eval_owned(&lower_resolved(&resolved));
        support::assert_same_outcome(&legacy, &owned, &source);
        if check(&program).is_ok() {
            accepted += 1;
            let typed = check_resolved(&resolved).unwrap();
            let ir = lower_typed(&typed);
            check_coverage_expr(&typed, &ir).unwrap();
            let typed_outcome = eval_typed(&typed);
            support::assert_same_outcome(&legacy, &typed_outcome, &source);
            assert!(
                typed_outcome.result.is_ok(),
                "checker accepted but evaluator failed: {source}\n{typed_outcome:#?}"
            );
            validate_execution(&typed_outcome, &typed.ty).unwrap_or_else(|error| {
                panic!("invalid execution: {source}\n{error}\n{typed_outcome:#?}")
            });
        } else {
            rejected += 1;
        }
    }
    assert!(accepted > 0);
    assert!(rejected > 0);
}

#[test]
fn generated_programs_are_unique() {
    let programs = generated_programs(4, false);
    let unique: HashSet<_> = programs.iter().cloned().collect();
    assert_eq!(
        unique.len(),
        programs.len(),
        "generator contains duplicates"
    );
}

fn fresh_alpha_name(base: &str, next: &mut usize) -> String {
    let name = format!("{base}__alpha_{}", *next);
    *next += 1;
    name
}

fn alpha_rename(expr: &Expr, names: &mut HashMap<String, String>, next: &mut usize) -> Expr {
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
            let body = alpha_rename(body, names, next);
            restore_name(names, param, previous);
            ExprKind::Lambda {
                param: renamed,
                body: Box::new(body),
            }
        }
        ExprKind::Apply { func, arg } => ExprKind::Apply {
            func: Box::new(alpha_rename(func, names, next)),
            arg: Box::new(alpha_rename(arg, names, next)),
        },
        ExprKind::Let { name, value, body } => {
            let value = alpha_rename(value, names, next);
            let renamed = fresh_alpha_name(name, next);
            let previous = names.insert(name.clone(), renamed.clone());
            let body = alpha_rename(body, names, next);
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
            cond: Box::new(alpha_rename(cond, names, next)),
            then_expr: Box::new(alpha_rename(then_expr, names, next)),
            else_expr: Box::new(alpha_rename(else_expr, names, next)),
        },
        ExprKind::Begin(exprs) => ExprKind::Begin(
            exprs
                .iter()
                .map(|expr| alpha_rename(expr, names, next))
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
            let body = alpha_rename(body, names, next);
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

#[test]
fn alpha_renamer_uses_unique_names_for_shadowed_binders() {
    let program = parse_program("(let ((x 1)) (let ((x 2)) x))").unwrap();
    let renamed = alpha_rename(&program, &mut HashMap::new(), &mut 0);
    let ExprKind::Let {
        name: outer, body, ..
    } = &renamed.kind
    else {
        panic!("expected outer let");
    };
    let ExprKind::Let { name: inner, .. } = &body.kind else {
        panic!("expected inner let");
    };
    assert_ne!(outer, inner);
}

#[test]
fn generated_programs_are_alpha_invariant() {
    for source in generated_programs(4, false) {
        let program = parse_program(&source).unwrap();
        let resolved = resolve(&program).unwrap();
        let renamed = alpha_rename(&program, &mut HashMap::new(), &mut 0);
        let renamed_resolved = resolve(&renamed).unwrap();
        assert_eq!(
            resolved.kind, renamed_resolved.kind,
            "alpha mismatch: {source}"
        );
    }
}
