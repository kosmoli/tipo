use tipo_core::{check, eval, parse_program, resource_safe, LoanId, ResourceId, Trace, TraceEvent};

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

fn generated_programs(depth: usize, has_handle: bool) -> Vec<String> {
    let mut out = vec![
        "0".to_string(),
        "#t".to_string(),
        "#f".to_string(),
        "(unit)".to_string(),
        "(new-handle)".to_string(),
    ];
    if depth == 0 {
        return out;
    }

    let bodies = generated_programs(depth - 1, true);
    for body in &bodies {
        out.push(format!("(let ((h (new-handle))) {body})"));
    }

    if has_handle {
        out.extend([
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
        ]);
        for body in &bodies {
            out.push(format!("(begin (delete h) {body})"));
            out.push(format!("(begin (move h) {body})"));
            out.push(format!("(begin (with-borrow h b (read b)) {body})"));
            out.push(format!("(if #t (delete h) {body})"));
            out.push(format!("(if #t {body} (delete h))"));
            out.push(format!("(if #f (delete h) {body})"));
            out.push(format!("(if #f {body} (delete h))"));
            out.push(format!("(if #t (with-borrow h b (read b)) {body})"));
            out.push(format!("(if #f {body} (with-borrow h b (read b)))"));
            out.push(format!(
                "(let ((h2 (new-handle))) (with-borrow h b {body}))"
            ));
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
        if check(&program).is_ok() {
            accepted += 1;
            let outcome = eval(&program);
            assert!(
                outcome.result.is_ok(),
                "checker accepted but evaluator failed: {source}\n{outcome:#?}"
            );
            assert!(
                resource_safe(&outcome.trace),
                "checker accepted unsafe trace: {source}\n{outcome:#?}"
            );
        } else {
            rejected += 1;
        }
    }
    assert!(accepted > 0);
    assert!(rejected > 0);
}
