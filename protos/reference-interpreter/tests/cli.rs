use std::process::Command;

fn run(args: &[&str], input: &str) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_tipo"))
        .args(args)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            child.stdin.take().unwrap().write_all(input.as_bytes())?;
            child.wait_with_output()
        })
        .unwrap()
}

#[test]
fn cli_checks_valid_program() {
    let output = run(&["check"], "(let ((h (new-handle))) (delete h))");
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("ok"));
}

#[test]
fn cli_rejects_double_delete() {
    let output = run(
        &["check"],
        "(let ((h (new-handle))) (begin (delete h) (delete h)))",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("use after delete"));
}

#[test]
fn cli_raw_run_reports_double_delete_trace() {
    let output = run(
        &["run-raw"],
        "(let ((h (new-handle))) (begin (delete h) (delete h)))",
    );
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("DoubleDelete"));
    assert!(stdout.contains("no_double_delete=false"));
}

#[test]
fn cli_checked_run_rejects_static_error() {
    let output = run(
        &["run"],
        "(let ((h (new-handle))) (begin (delete h) (delete h)))",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("use after delete"));
}

#[test]
fn cli_checked_run_reports_terminal_resources() {
    let output = run(&["run"], "(let ((h (new-handle))) (unit))");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Drop(ResourceId(0))"));
    assert!(stdout.contains("trace_replay_consistent=true"));
    assert!(stdout.contains("terminal_resources_match=true"));
}

#[test]
fn cli_raw_module_allows_expired_borrow() {
    let output = run(
        &["run-raw-module"],
        "(let ((h (new-handle))) (with-borrow h b b))",
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("Borrow"));
}

#[test]
fn cli_checked_module_rejects_expired_borrow() {
    let output = run(
        &["run-module"],
        "(let ((h (new-handle))) (with-borrow h b b))",
    );
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("borrow escapes"));
}

#[test]
fn cli_checks_module_with_signature() {
    let output = run(
        &["check-module"],
        "(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)",
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("ok"));
}

#[test]
fn cli_verify_erasure_round_trip() {
    let source = format!(
        "{}/tipo-m24-erasure-source-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let certificate = format!(
        "{}/tipo-m24-erasure-cert-{}.json",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let contract = format!(
        "{}/tipo-m24-erasure-contract-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();
    let output = run(&["certify", &source, &contract], "");
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();
    let verified = run(&["verify-erasure", &source, &certificate, &contract], "");
    assert!(verified.status.success(), "{:?}", verified.stderr);
    let json = String::from_utf8_lossy(&verified.stdout);
    assert!(json.contains("\"trace_equal\": true"));
    assert!(json.contains("\"specification_satisfied\": true"));
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(certificate).unwrap();
    std::fs::remove_file(contract).unwrap();
}

#[test]
fn cli_verify_erasure_rejects_forged_certificate() {
    let source = format!(
        "{}/tipo-m24-erasure-forged-source-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let certificate = format!(
        "{}/tipo-m24-erasure-forged-cert-{}.json",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let contract = format!(
        "{}/tipo-m24-erasure-forged-contract-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();
    let output = run(&["forge", &source, &contract, "--kind", "omit-drop"], "");
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();
    let verified = run(&["verify-erasure", &source, &certificate, &contract], "");
    assert!(!verified.status.success());
    assert!(String::from_utf8_lossy(&verified.stderr).contains("ownership IR digest mismatch"));
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(certificate).unwrap();
    std::fs::remove_file(contract).unwrap();
}

#[test]
fn cli_runs_module_function() {
    let output = run(
        &["run-module"],
        "(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)",
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("result=Ok(Int(42))"));
}

#[test]
fn cli_certify_and_verify_round_trip() {
    let source = format!(
        "{}/tipo-m22-source-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let certificate = format!(
        "{}/tipo-m23-cert-{}.json",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let contract = format!(
        "{}/tipo-m23-contract-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();
    let output = run(&["certify", &source, &contract], "");
    assert!(output.status.success(), "{:?}", output.stderr);
    let json = String::from_utf8_lossy(&output.stdout);
    assert!(json.contains("ownership_ir_digest"));
    assert!(json.contains("Satisfies"));
    std::fs::write(&certificate, json.as_bytes()).unwrap();
    let verified = run(&["verify", &source, &certificate, &contract], "");
    assert!(verified.status.success(), "{:?}", verified.stderr);
    assert!(String::from_utf8_lossy(&verified.stdout).contains("specification_satisfied"));
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(certificate).unwrap();
    std::fs::remove_file(contract).unwrap();
}

#[test]
fn cli_forged_certificate_is_rejected() {
    let source = format!(
        "{}/tipo-m22-forged-source-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let certificate = format!(
        "{}/tipo-m23-forged-cert-{}.json",
        std::env::temp_dir().display(),
        std::process::id()
    );
    let contract = format!(
        "{}/tipo-m23-forged-contract-{}.scm",
        std::env::temp_dir().display(),
        std::process::id()
    );
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();
    let output = run(&["forge", &source, &contract, "--kind", "omit-drop"], "");
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();
    let verified = run(&["verify", &source, &certificate, &contract], "");
    assert!(!verified.status.success());
    assert!(String::from_utf8_lossy(&verified.stderr).contains("ownership IR digest mismatch"));
    std::fs::remove_file(source).unwrap();
    std::fs::remove_file(certificate).unwrap();
    std::fs::remove_file(contract).unwrap();
}
