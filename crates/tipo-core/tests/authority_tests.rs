use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use tipo_core::authority::{AuthorityBundle, AuthorityError};
use tipo_core::{
    check_certificate_resolved, generate_certificate, generate_certificate_resolved,
    parse_contract, parse_program, resolve, verify_erasure, AnttConfig, CertificateError, Env,
    ResolvedExprKind, TypedExpr,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!(
            "tipo-authority-{label}-{}-{}",
            std::process::id(),
            TEMP_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn accepted_report() -> String {
    r#"{
      "antt": {"version": "0.0.0", "kernel_build": "src-test.bid-test"},
      "verdict": "accepted",
      "holes": {"declarations": 0, "goals": 0},
      "axioms": [],
      "axioms_reached": [],
      "axioms_not_accepted": [],
      "trust": {
        "clean": true,
        "assumed": [],
        "on_trust": [],
        "on_trust_elsewhere": 0,
        "native_extensions": []
      },
      "modules": []
    }"#
    .into()
}

fn fixture_root(label: &str, report: &str) -> (TempDir, AnttConfig) {
    let root = TempDir::new(label);
    fs::create_dir_all(root.0.join("specs")).unwrap();
    fs::create_dir_all(root.0.join("proofs/minimal")).unwrap();
    fs::create_dir_all(root.0.join("crates/tipo-core")).unwrap();
    fs::create_dir_all(root.0.join("protos/tipo")).unwrap();
    fs::write(root.0.join("Cargo.lock"), "lock-v1\n").unwrap();
    fs::write(root.0.join("Cargo.toml"), "[workspace]\n").unwrap();
    fs::write(root.0.join("specs/authority-input.md"), "# Authority\n").unwrap();
    fs::write(
        root.0.join("proofs/minimal/Lib.antt"),
        "data Unit where unit : Unit\n",
    )
    .unwrap();
    fs::write(root.0.join("crates/tipo-core/Cargo.toml"), "[package]\n").unwrap();
    fs::write(root.0.join("protos/tipo/Cargo.toml"), "[package]\n").unwrap();

    let binary = root.0.join("fake-antt");
    fs::write(
        &binary,
        r#"#!/usr/bin/env bash
set -euo pipefail
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-test.bid-test)"
  exit 0
fi
if [[ "$1" == "report" ]]; then
  printf '%s\n' "$REPORT_JSON"
  exit 0
fi
exit 1
"#,
    )
    .unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
    let mut config = AnttConfig::new(&binary);
    config.expected_version = "antt 0.0.0 (build src-test.bid-test)".into();
    config.env.insert("REPORT_JSON".into(), report.to_string());
    (root, config)
}

fn typed(source: &str) -> TypedExpr {
    let program = parse_program(source).unwrap();
    let resolved = resolve(&program).unwrap();
    tipo_core::check_resolved(&resolved).unwrap()
}

fn contract() -> tipo_core::Contract {
    parse_contract("(contract unit-result (require #t) (ensure (result) (= result (unit))))")
        .unwrap()
}

#[test]
fn authority_digest_is_stable_and_file_sensitive() {
    let (root, config) = fixture_root("stable", &accepted_report());
    let first = AuthorityBundle::resolve(&root.0, &config).unwrap();
    let second = AuthorityBundle::resolve(&root.0, &config).unwrap();
    assert_eq!(first.digest(), second.digest());
    assert_eq!(first.dependency_files.len(), 4);
    assert_eq!(first.semantics_files.len(), 1);
    assert_eq!(first.kernel.binary_sha256.len(), 32);
    assert!(first.axioms.declared.is_empty());
    assert!(first.axioms.reached.is_empty());

    fs::write(root.0.join("Cargo.lock"), "lock-v2\n").unwrap();
    let changed_lock = AuthorityBundle::resolve(&root.0, &config).unwrap();
    assert_ne!(
        first.commitment().dependency_digest,
        changed_lock.commitment().dependency_digest
    );
    assert_eq!(
        first.commitment().semantics_version,
        changed_lock.commitment().semantics_version
    );

    fs::write(root.0.join("specs/authority-input.md"), "# Authority v2\n").unwrap();
    let changed_spec = AuthorityBundle::resolve(&root.0, &config).unwrap();
    assert_ne!(
        changed_lock.commitment().semantics_version,
        changed_spec.commitment().semantics_version
    );
}

#[test]
fn authority_kernel_identity_is_binary_sensitive() {
    let (root, config) = fixture_root("kernel-binary", &accepted_report());
    let first = AuthorityBundle::resolve(&root.0, &config).unwrap();
    let mut binary = fs::read(&config.binary).unwrap();
    binary.extend_from_slice(b"\n# changed\n");
    fs::write(&config.binary, binary).unwrap();
    let second = AuthorityBundle::resolve(&root.0, &config).unwrap();
    assert_ne!(first.kernel.binary_sha256, second.kernel.binary_sha256);
    assert_ne!(
        first.commitment().kernel_configuration,
        second.commitment().kernel_configuration
    );
}

#[test]
fn authority_rejects_holes_axioms_and_dirty_trust() {
    let mut report: serde_json::Value = serde_json::from_str(&accepted_report()).unwrap();
    report["holes"]["declarations"] = serde_json::json!(1);
    let (root, config) = fixture_root("holes", &report.to_string());
    assert!(matches!(
        AuthorityBundle::resolve(&root.0, &config),
        Err(AuthorityError::ReportRejected(_))
    ));

    let mut report: serde_json::Value = serde_json::from_str(&accepted_report()).unwrap();
    report["axioms"] = serde_json::json!(["axioms.Given.given"]);
    let (root, config) = fixture_root("axioms", &report.to_string());
    assert!(matches!(
        AuthorityBundle::resolve(&root.0, &config),
        Err(AuthorityError::ReportRejected(_))
    ));

    let mut report: serde_json::Value = serde_json::from_str(&accepted_report()).unwrap();
    report["trust"]["clean"] = serde_json::json!(false);
    let (root, config) = fixture_root("trust", &report.to_string());
    assert!(matches!(
        AuthorityBundle::resolve(&root.0, &config),
        Err(AuthorityError::ReportRejected(_))
    ));
}

#[test]
fn authority_rejects_report_identity_mismatch() {
    let mut report: serde_json::Value = serde_json::from_str(&accepted_report()).unwrap();
    report["antt"]["kernel_build"] = serde_json::json!("src-other.bid-other");
    let (root, config) = fixture_root("identity", &report.to_string());
    assert!(matches!(
        AuthorityBundle::resolve(&root.0, &config),
        Err(AuthorityError::IdentityMismatch)
    ));
}

#[test]
fn authority_verifies_optional_source_commit() {
    let (root, mut config) = fixture_root("source", &accepted_report());
    config.source = Some(root.0.join("antt-source"));
    fs::create_dir_all(config.source.as_ref().unwrap()).unwrap();
    let status = Command::new("git")
        .args(["init", "-q"])
        .current_dir(config.source.as_ref().unwrap())
        .status()
        .unwrap();
    assert!(status.success());
    let status = Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "commit",
            "--allow-empty",
            "-qm",
            "fixture",
        ])
        .current_dir(config.source.as_ref().unwrap())
        .status()
        .unwrap();
    assert!(status.success());
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(config.source.as_ref().unwrap())
        .output()
        .unwrap();
    let commit = String::from_utf8(output.stdout).unwrap().trim().to_string();
    config.expected_commit = Some(commit.clone());
    let bundle = AuthorityBundle::resolve(&root.0, &config).unwrap();
    assert_eq!(
        bundle.kernel.source_commit.as_deref(),
        Some(commit.as_str())
    );

    config.expected_commit = Some("0".repeat(40));
    assert!(matches!(
        AuthorityBundle::resolve(&root.0, &config),
        Err(AuthorityError::CommitMismatch { .. })
    ));
}

#[test]
fn non_default_authority_round_trips_certificate_and_erasure() {
    let typed = typed("(let ((h (new-handle))) (unit))");
    let contract = contract();
    let mut env = Env::fixture();
    env.dependency_digest[0] ^= 0xff;
    let certificate = generate_certificate(&typed, &env, &contract);
    check_certificate_resolved(
        &resolve(&parse_program("(let ((h (new-handle))) (unit))").unwrap()).unwrap(),
        &env,
        &contract,
        &certificate,
    )
    .unwrap();
    let erased = verify_erasure(&typed, &env, &contract, &certificate).unwrap();
    assert_eq!(erased.erased.effect_ir_digest, certificate.effect_ir_digest);
}

#[test]
fn resolved_certificate_rechecks_typing() {
    let mut resolved = resolve(&parse_program("(unit)").unwrap()).unwrap();
    resolved.kind = ResolvedExprKind::Delete(tipo_core::BindingId(0));
    assert!(matches!(
        generate_certificate_resolved(&resolved, &Env::fixture(), &contract()),
        Err(CertificateError::TypeCheck(_))
    ));
}
