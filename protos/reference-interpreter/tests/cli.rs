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
fn cli_run_reports_double_delete_trace() {
    let output = run(
        &["run"],
        "(let ((h (new-handle))) (begin (delete h) (delete h)))",
    );
    assert!(!output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("DoubleDelete"));
    assert!(stdout.contains("no_double_delete=false"));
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
fn cli_runs_module_function() {
    let output = run(
        &["run-module"],
        "(declare id (-> Int Int))\n(define id (lambda (x) x))\n(id 42)",
    );
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("result=Ok(Int(42))"));
}
