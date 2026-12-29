use std::process::Command;
use std::sync::OnceLock;

fn tipo_command() -> Command {
    static FAKE_ANTT: OnceLock<std::path::PathBuf> = OnceLock::new();
    let binary = FAKE_ANTT.get_or_init(|| {
        let dir = std::env::temp_dir().join(format!("tipo-cli-default-antt-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let binary = dir.join("fake-antt");
        std::fs::write(
            &binary,
            r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
exit 1
"#,
        )
        .unwrap();
        std::fs::set_permissions(
            &binary,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        binary
    });
    let mut command = Command::new(env!("CARGO_BIN_EXE_tipo"));
    command.env("ANTT_BIN", binary).env_remove("ANTT_SOURCE");
    command
}

fn run(args: &[&str], input: &str) -> std::process::Output {
    tipo_command()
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
fn cli_authority_resolves_real_bundle() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-authority-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let output = tipo_command()
        .arg("authority")
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let json: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        json["kernel"]["kernel_build"],
        "src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"
    );
    assert_eq!(json["dependency_files"].as_array().unwrap().len(), 5);
    assert!(json["semantics_files"].as_array().unwrap().len() >= 10);
    std::fs::remove_dir_all(dir).unwrap();
}

fn authority_commitment() -> serde_json::Value {
    let output = run(&["authority"], "");
    assert!(output.status.success(), "{:?}", output.stderr);
    let bundle: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    bundle["commitment"].clone()
}

#[test]
fn cli_check_antt_emits_receipt() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-antt-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat → Nat"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let proof = dir.join("Toy.antt");
    std::fs::write(&proof, "data Toy : Type 0 where\n  toy : Toy\n").unwrap();
    let output = tipo_command()
        .args(["check-antt", proof.to_str().unwrap(), "toy"])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let json = String::from_utf8_lossy(&output.stdout);
    assert!(json.contains("\"admitted\": 2"));
    assert!(json.contains("\"theorem_name\": \"toy\""));
    assert!(json.contains("Nat → Nat"));
    let empty_source = tipo_command()
        .args(["check-antt", proof.to_str().unwrap(), "toy"])
        .env("ANTT_BIN", &binary)
        .env("ANTT_SOURCE", "")
        .output()
        .unwrap();
    assert!(empty_source.status.success(), "{:?}", empty_source.stderr);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_certify_verify_and_erase_with_antt_binding() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-binding-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 2 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "SemanticSafety"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let source = dir.join("program.scm");
    let contract = dir.join("contract.scm");
    let proof = dir.join("proof.antt");
    let certificate = dir.join("certificate.json");
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();
    std::fs::write(&proof, "data Toy : Type 0 where\n  toy : Toy\n").unwrap();
    let output = tipo_command()
        .args([
            "certify",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--antt-proof",
            proof.to_str().unwrap(),
            "--theorem",
            "toy",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let json = String::from_utf8_lossy(&output.stdout);
    assert!(json.contains("antt_binding"));
    std::fs::write(&certificate, json.as_bytes()).unwrap();

    let verified = tipo_command()
        .args([
            "verify",
            source.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--antt-proof",
            proof.to_str().unwrap(),
            "--theorem",
            "toy",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(verified.status.success(), "{:?}", verified.stderr);

    let erased = tipo_command()
        .args([
            "verify-erasure",
            source.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--antt-proof",
            proof.to_str().unwrap(),
            "--theorem",
            "toy",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(erased.status.success(), "{:?}", erased.stderr);
    assert!(String::from_utf8_lossy(&erased.stdout).contains("specification_satisfied"));

    let without_facade = tipo_command()
        .args([
            "verify",
            source.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(!without_facade.status.success());
    assert!(String::from_utf8_lossy(&without_facade.stderr).contains("requires facade"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_correspondence_certify_verify_and_erase() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-correspondence-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 3 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedSemanticSafety tipoProgramCommitment tipoExpr tipoOps tipoResult tipoFinal"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let source = dir.join("program.scm");
    let contract = dir.join("contract.scm");
    let certificate = dir.join("certificate.json");
    let base =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    std::fs::write(&source, "(let ((h (new-handle))) (unit))").unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();

    let emitted = tipo_command()
        .args([
            "emit-correspondence-proof",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    assert!(String::from_utf8_lossy(&emitted.stdout).contains("tipoSemanticSafety"));

    let output = tipo_command()
        .args([
            "certify",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--correspondence",
            "--base-proof",
            base.to_str().unwrap(),
            "--theorem",
            "tipoSemanticSafety",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();

    for mode in ["verify", "verify-erasure"] {
        let checked = tipo_command()
            .args([
                mode,
                source.to_str().unwrap(),
                certificate.to_str().unwrap(),
                contract.to_str().unwrap(),
                "--correspondence",
                "--base-proof",
                base.to_str().unwrap(),
                "--theorem",
                "tipoSemanticSafety",
            ])
            .env("ANTT_BIN", &binary)
            .env_remove("ANTT_SOURCE")
            .output()
            .unwrap();
        assert!(checked.status.success(), "{mode}: {:?}", checked.stderr);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_borrow_correspondence_certify_verify_and_erase() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!(
        "tipo-cli-borrow-correspondence-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 4 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedBorrowSemanticSafety tipoProgramCommitment tipoBorrowTrace tipoBorrowFinal"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let source = dir.join("program.scm");
    let contract = dir.join("contract.scm");
    let certificate = dir.join("certificate.json");
    let base =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    std::fs::write(
        &source,
        "(let ((h (new-handle))) (with-borrow h b (read b)))",
    )
    .unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();

    let emitted = tipo_command()
        .args([
            "emit-borrow-correspondence-proof",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    assert!(String::from_utf8_lossy(&emitted.stdout).contains("tipoBorrowSemanticSafety"));

    let output = tipo_command()
        .args([
            "certify",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--correspondence",
            "--base-proof",
            base.to_str().unwrap(),
            "--theorem",
            "tipoBorrowSemanticSafety",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();

    for mode in ["verify", "verify-erasure"] {
        let checked = tipo_command()
            .args([
                mode,
                source.to_str().unwrap(),
                certificate.to_str().unwrap(),
                contract.to_str().unwrap(),
                "--correspondence",
                "--base-proof",
                base.to_str().unwrap(),
                "--theorem",
                "tipoBorrowSemanticSafety",
            ])
            .env("ANTT_BIN", &binary)
            .env_remove("ANTT_SOURCE")
            .output()
            .unwrap();
        assert!(checked.status.success(), "{mode}: {:?}", checked.stderr);
    }
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_borrow_lowering_certify_verify_and_erase() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-borrow-lowering-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 5 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedBorrowLowerSemanticSafety tipoProgramCommitment tipoBorrowExpr tipoBorrowTrace tipoBorrowResult tipoBorrowFinal"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();
    let source = dir.join("program.scm");
    let contract = dir.join("contract.scm");
    let certificate = dir.join("certificate.json");
    let base =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    std::fs::write(
        &source,
        "(let ((h (new-handle))) (with-borrow h b (read b)))",
    )
    .unwrap();
    std::fs::write(
        &contract,
        "(contract unit-result (require #t) (ensure (result) (= result (unit))))",
    )
    .unwrap();

    let emitted = tipo_command()
        .args([
            "emit-borrow-lowering-proof",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    assert!(String::from_utf8_lossy(&emitted.stdout).contains("tipoBorrowLowerSemanticSafety"));

    let output = tipo_command()
        .args([
            "certify",
            source.to_str().unwrap(),
            contract.to_str().unwrap(),
            "--correspondence",
            "--base-proof",
            base.to_str().unwrap(),
            "--theorem",
            "tipoBorrowLowerSemanticSafety",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    std::fs::write(&certificate, output.stdout).unwrap();

    for mode in ["verify", "verify-erasure"] {
        let checked = tipo_command()
            .args([
                mode,
                source.to_str().unwrap(),
                certificate.to_str().unwrap(),
                contract.to_str().unwrap(),
                "--correspondence",
                "--base-proof",
                base.to_str().unwrap(),
                "--theorem",
                "tipoBorrowLowerSemanticSafety",
            ])
            .env("ANTT_BIN", &binary)
            .env_remove("ANTT_SOURCE")
            .output()
            .unwrap();
        assert!(checked.status.success(), "{mode}: {:?}", checked.stderr);
    }
    std::fs::remove_dir_all(dir).unwrap();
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
    let cert_json: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(cert_json["env"], authority_commitment());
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

#[test]
fn cli_proof_core_emit_check_and_tamper() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!("tipo-cli-proof-core-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  echo '{"antt":{"version":"0.0.0","kernel_build":"src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c"},"verdict":"accepted","holes":{"declarations":0,"goals":0},"axioms":[],"axioms_reached":[],"axioms_not_accepted":[],"trust":{"clean":true,"assumed":[],"on_trust":[],"on_trust_elsewhere":0,"native_extensions":[]},"modules":[]}'
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 473 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "TConfigHasType × TConfigHasType × TSteps × BorrowTraceSafeFrom × NoActiveLoans"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let request = dir.join("request.json");
    let base = dir.join("Base.antt");
    let proof = dir.join("Proof.antt");
    std::fs::write(
        &request,
        r#"{"expr":{"Let":{"ty":"Handle","value":"NewHandle","body":{"Delete":0}}},"result_type":"Unit"}"#,
    )
    .unwrap();
    std::fs::write(&base, "-- base --\n").unwrap();

    let emitted = tipo_command()
        .args([
            "emit-proof-core-proof",
            request.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    let proof_source = String::from_utf8_lossy(&emitted.stdout);
    assert!(proof_source.contains("tipoProofRunCorrect"));
    assert!(proof_source.contains("committed-proof-core-safe"));
    std::fs::write(&proof, proof_source.as_bytes()).unwrap();

    let checked = tipo_command()
        .args([
            "check-proof-core",
            request.to_str().unwrap(),
            proof.to_str().unwrap(),
            base.to_str().unwrap(),
            "tipoProofRunCorrect",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(checked.status.success(), "{:?}", checked.stderr);
    let receipt = String::from_utf8_lossy(&checked.stdout);
    assert!(receipt.contains("\"admitted\": 473"));
    assert!(receipt.contains("\"theorem_name\": \"tipoProofRunCorrect\""));

    let tampered = proof_source.replace("t-step-delete", "t-step-unit");
    std::fs::write(&proof, tampered.as_bytes()).unwrap();
    let rejected = tipo_command()
        .args([
            "check-proof-core",
            request.to_str().unwrap(),
            proof.to_str().unwrap(),
            base.to_str().unwrap(),
            "tipoProofRunCorrect",
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("canonical regeneration"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_proof_core_certificate_emit_check_and_tamper() {
    use std::os::unix::fs::PermissionsExt;

    let dir = std::env::temp_dir().join(format!(
        "tipo-cli-proof-core-certificate-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1323 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "CommittedProofCoreSafety × ProofCoreCertificateOK"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let request = dir.join("request.json");
    let base = dir.join("Base.antt");
    let proof = dir.join("Proof.antt");
    std::fs::write(
        &request,
        r#"{"expr":{"Let":{"ty":"Handle","value":"NewHandle","body":{"Delete":0}}},"result_type":"Unit"}"#,
    )
    .unwrap();
    std::fs::write(&base, "-- base --\n").unwrap();

    let emitted = tipo_command()
        .args([
            "emit-proof-core-certificate",
            request.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    let proof_source = String::from_utf8_lossy(&emitted.stdout);
    assert!(proof_source.contains("m226GeneratedCertificateChecked"));
    assert!(proof_source.contains("m226CertificateCorrect"));
    assert!(proof_source.contains("rCheckCertificateCommittedSound"));
    std::fs::write(&proof, proof_source.as_bytes()).unwrap();

    let checked = tipo_command()
        .args([
            "check-proof-core-certificate",
            request.to_str().unwrap(),
            proof.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(checked.status.success(), "{:?}", checked.stderr);
    let receipt = String::from_utf8_lossy(&checked.stdout);
    assert!(receipt.contains("\"admitted\": 1323"));
    assert!(receipt.contains("\"theorem_name\": \"m226CertificateCorrect\""));

    let tampered = proof_source.replace("m226GeneratedCertificateChecked", "m226TamperedChecked");
    std::fs::write(&proof, tampered.as_bytes()).unwrap();
    let rejected = tipo_command()
        .args([
            "check-proof-core-certificate",
            request.to_str().unwrap(),
            proof.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("canonical regeneration"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_proof_core_receipt_emit_check_and_tamper() {
    use std::os::unix::fs::PermissionsExt;
    use tipo_core::proof_core::{run, ProofConfig, ProofExpr, ProofState, ProofType};
    use tipo_core::proof_core_certificate::proof_core_certificate_from_run;
    use tipo_core::proof_core_receipt::{
        proof_core_receipt_theorem_type, ProofCoreCertificateReceipt, PROOF_CORE_RECEIPT_THEOREM,
    };

    let dir = std::env::temp_dir().join(format!(
        "tipo-cli-proof-core-receipt-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let binary = dir.join("fake-antt");
    std::fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.bid-f45c14dbed047e1072eb0afd33f69e337334351c)"
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1378 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  printf '%s\n' "$FAKE_ANTT_TYPE"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    std::fs::set_permissions(&binary, std::fs::Permissions::from_mode(0o755)).unwrap();

    let initial = ProofConfig::Eval {
        ctx: Vec::new(),
        expr: ProofExpr::Unit,
        state: ProofState::initial(),
        kont: Vec::new(),
    };
    let executed = run(initial.clone()).unwrap();
    let certificate =
        proof_core_certificate_from_run(&initial, ProofType::Unit, &executed).unwrap();
    let expected_type = proof_core_receipt_theorem_type(&certificate).unwrap();

    let request = dir.join("request.json");
    let base = dir.join("Base.antt");
    let receipt = dir.join("Receipt.json");
    std::fs::write(&request, r#"{"expr":"Unit","result_type":"Unit"}"#).unwrap();
    std::fs::write(&base, "-- base --\n").unwrap();

    let emitted = tipo_command()
        .args([
            "emit-proof-core-receipt",
            request.to_str().unwrap(),
            base.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env("FAKE_ANTT_TYPE", &expected_type)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    let binding: ProofCoreCertificateReceipt = serde_json::from_slice(&emitted.stdout).unwrap();
    assert_eq!(binding.receipt.theorem_name, PROOF_CORE_RECEIPT_THEOREM);
    std::fs::write(&receipt, serde_json::to_vec(&binding).unwrap()).unwrap();

    let checked = tipo_command()
        .args([
            "check-proof-core-receipt",
            request.to_str().unwrap(),
            base.to_str().unwrap(),
            receipt.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env("FAKE_ANTT_TYPE", &expected_type)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(checked.status.success(), "{:?}", checked.stderr);
    assert!(String::from_utf8_lossy(&checked.stdout).contains("m226CertificateCorrect"));

    let mut tampered = binding;
    tampered.receipt.theorem_type = "CommittedProofCoreSafety × ProofCoreCertificateOK".into();
    std::fs::write(&receipt, serde_json::to_vec(&tampered).unwrap()).unwrap();
    let rejected = tipo_command()
        .args([
            "check-proof-core-receipt",
            request.to_str().unwrap(),
            base.to_str().unwrap(),
            receipt.to_str().unwrap(),
        ])
        .env("ANTT_BIN", &binary)
        .env("FAKE_ANTT_TYPE", &expected_type)
        .env_remove("ANTT_SOURCE")
        .output()
        .unwrap();
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("theorem type mismatch"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_quantified_function_contract_certify_verify_and_erase() {
    let dir = std::env::temp_dir().join(format!("tipo-cli-quantified-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let module = dir.join("function.scm");
    let contract = dir.join("contract.scm");
    let certificate = dir.join("certificate.json");
    std::fs::write(
        &module,
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)",
    )
    .unwrap();
    std::fs::write(
        &contract,
        "(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))",
    )
    .unwrap();

    let certified = run(
        &[
            "certify-function",
            module.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(certified.status.success(), "{:?}", certified.stderr);
    std::fs::write(&certificate, certified.stdout).unwrap();

    let verified = run(
        &[
            "verify-function",
            module.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(verified.status.success(), "{:?}", verified.stderr);
    assert!(String::from_utf8_lossy(&verified.stdout).contains("specification_satisfied"));

    let erased = run(
        &[
            "verify-function-erasure",
            module.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(erased.status.success(), "{:?}", erased.stderr);
    assert!(String::from_utf8_lossy(&erased.stdout).contains("trace_equal"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_module_certificate_certify_verify_and_erase() {
    let dir = std::env::temp_dir().join(format!("tipo-cli-module-cert-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let module = dir.join("module.scm");
    let contract = dir.join("module-contract.scm");
    let certificate = dir.join("certificate.json");
    std::fs::write(
        &module,
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) \
         (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) \
         (id #t)",
    )
    .unwrap();
    std::fs::write(
        &contract,
        "(module-contract bool-module \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) \
           (body (contract body-bool (require #t) (ensure (result) (= result #t)))))",
    )
    .unwrap();

    let certified = run(
        &[
            "certify-module",
            module.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(certified.status.success(), "{:?}", certified.stderr);
    let cert_json: serde_json::Value = serde_json::from_slice(&certified.stdout).unwrap();
    assert_eq!(cert_json["env"], authority_commitment());
    std::fs::write(&certificate, certified.stdout).unwrap();

    let verified = run(
        &[
            "verify-module",
            module.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(verified.status.success(), "{:?}", verified.stderr);
    assert!(String::from_utf8_lossy(&verified.stdout).contains("specification_satisfied"));

    let erased = run(
        &[
            "verify-module-erasure",
            module.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(erased.status.success(), "{:?}", erased.stderr);
    assert!(String::from_utf8_lossy(&erased.stdout).contains("module_execution_equal"));

    let mut tampered: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&certificate).unwrap()).unwrap();
    tampered["version"] = serde_json::json!(3);
    std::fs::write(&certificate, serde_json::to_vec(&tampered).unwrap()).unwrap();
    let rejected = run(
        &[
            "verify-module",
            module.to_str().unwrap(),
            certificate.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("version mismatch"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_typed_proof_core_emit_and_check() {
    let dir = std::env::temp_dir().join(format!("tipo-cli-typed-proof-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let program = dir.join("program.scm");
    let proof = dir.join("proof.antt");
    let base =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    std::fs::write(
        &program,
        "(let ((h (new-handle))) (with-borrow h r (read r)))",
    )
    .unwrap();

    let emitted = run(
        &[
            "emit-typed-proof-core-proof",
            program.to_str().unwrap(),
            base.to_str().unwrap(),
        ],
        "",
    );
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    std::fs::write(&proof, emitted.stdout).unwrap();

    let checked = run(
        &[
            "check-typed-proof-core",
            program.to_str().unwrap(),
            base.to_str().unwrap(),
            proof.to_str().unwrap(),
        ],
        "",
    );
    assert!(checked.status.success(), "{:?}", checked.stderr);

    let mut tampered = std::fs::read_to_string(&proof).unwrap();
    tampered.push_str("\n-- tampered\n");
    std::fs::write(&proof, tampered).unwrap();
    let rejected = run(
        &[
            "check-typed-proof-core",
            program.to_str().unwrap(),
            base.to_str().unwrap(),
            proof.to_str().unwrap(),
        ],
        "",
    );
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("canonical proof source mismatch"));
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn cli_module_correspondence_emit_and_check() {
    let dir = std::env::temp_dir().join(format!(
        "tipo-cli-module-correspondence-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let module = dir.join("module.scm");
    let contract = dir.join("contract.scm");
    let certificate = dir.join("certificate.json");
    let proof = dir.join("proof.antt");
    let base =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../proofs/minimal/Lib.antt");
    std::fs::write(
        &module,
        "(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)",
    )
    .unwrap();
    std::fs::write(
        &contract,
        "(module-contract bool-module \
           (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) \
           (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))",
    )
    .unwrap();
    let certified = run(
        &[
            "certify-module",
            module.to_str().unwrap(),
            contract.to_str().unwrap(),
        ],
        "",
    );
    assert!(certified.status.success(), "{:?}", certified.stderr);
    std::fs::write(&certificate, certified.stdout).unwrap();

    let emitted = run(
        &[
            "emit-module-correspondence-proof",
            module.to_str().unwrap(),
            contract.to_str().unwrap(),
            certificate.to_str().unwrap(),
            base.to_str().unwrap(),
        ],
        "",
    );
    assert!(emitted.status.success(), "{:?}", emitted.stderr);
    std::fs::write(&proof, emitted.stdout).unwrap();

    let checked = run(
        &[
            "check-module-correspondence",
            module.to_str().unwrap(),
            contract.to_str().unwrap(),
            certificate.to_str().unwrap(),
            base.to_str().unwrap(),
            proof.to_str().unwrap(),
        ],
        "",
    );
    assert!(checked.status.success(), "{:?}", checked.stderr);
    assert!(String::from_utf8_lossy(&checked.stdout).contains("tipoModuleRunCorrespondenceSafety"));
    std::fs::remove_dir_all(dir).unwrap();
}
