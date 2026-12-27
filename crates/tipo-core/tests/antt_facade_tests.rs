use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use tipo_core::{check_antt_proof, verify_antt_receipt, AnttConfig, AnttError};

const VERSION: &str =
    "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52.";

fn temp_dir(label: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("tipo-antt-test-{label}-{}", std::process::id()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn fake_checker(dir: &Path, script: &str) -> PathBuf {
    let path = dir.join("fake-antt");
    fs::write(
        &path,
        format!("#!/usr/bin/env bash\nset -euo pipefail\n{script}"),
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn config(binary: PathBuf) -> AnttConfig {
    AnttConfig {
        binary,
        expected_version: VERSION.into(),
        source: None,
        expected_commit: None,
        env: Default::default(),
    }
}

#[test]
fn facade_returns_receipt_and_verifies() {
    let dir = temp_dir("receipt");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 3 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat → Nat"
  exit 0
fi
exit 1
"#,
    );
    let cfg = config(binary.clone());
    let receipt = check_antt_proof(&cfg, "data Toy", "identity").unwrap();
    assert_eq!(receipt.admitted, 3);
    assert_eq!(receipt.rejected, 0);
    assert_eq!(receipt.holes, 0);
    assert_eq!(receipt.theorem_name, "identity");
    assert_eq!(receipt.theorem_type, "Nat → Nat");
    verify_antt_receipt(&config(binary), "data Toy", "identity", &receipt).unwrap();
}

#[test]
fn facade_rejects_version_mismatch() {
    let dir = temp_dir("version");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 9.9.9"
  exit 0
fi
exit 1
"#,
    );
    assert!(matches!(
        check_antt_proof(&config(binary), "data Toy", "identity"),
        Err(AnttError::VersionMismatch { .. })
    ));
}

#[test]
fn facade_rejects_rejected_declarations() {
    let dir = temp_dir("rejected");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 2 declaration(s) admitted, 1 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat"
  exit 0
fi
exit 1
"#,
    );
    assert!(matches!(
        check_antt_proof(&config(binary), "data Toy", "identity"),
        Err(AnttError::CheckFailed(_))
    ));
}

#[test]
fn facade_rejects_holes() {
    let dir = temp_dir("holes");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1 declaration(s) admitted, 0 rejected, 1 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat"
  exit 0
fi
exit 1
"#,
    );
    assert!(matches!(
        check_antt_proof(&config(binary), "data Toy", "identity"),
        Err(AnttError::CheckFailed(_))
    ));
}

#[test]
fn facade_rejects_empty_theorem_type() {
    let dir = temp_dir("empty-type");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  exit 0
fi
exit 1
"#,
    );
    assert!(matches!(
        check_antt_proof(&config(binary), "data Toy", "identity"),
        Err(AnttError::TheoremCheckFailed(_))
    ));
}

#[test]
fn facade_rejects_missing_theorem() {
    let dir = temp_dir("theorem");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "theorem not found" >&2
  exit 1
fi
exit 1
"#,
    );
    assert!(matches!(
        check_antt_proof(&config(binary), "data Toy", "missing"),
        Err(AnttError::TheoremCheckFailed(_))
    ));
}

#[test]
fn facade_uses_fresh_cache_for_each_run() {
    let dir = temp_dir("cache");
    let log = dir.join("cache-paths.log");
    let binary = fake_checker(
        &dir,
        &format!(
            r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  printf '%s\n' "$ANTT_CACHE_DIR" >> '{}'
  echo "Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat"
  exit 0
fi
exit 1
"#,
            log.display()
        ),
    );
    let cfg = config(binary);
    check_antt_proof(&cfg, "data Toy", "identity").unwrap();
    check_antt_proof(&cfg, "data Toy", "identity").unwrap();
    let paths: Vec<String> = fs::read_to_string(log)
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(paths.len(), 2);
    assert_ne!(paths[0], paths[1]);
    assert!(paths.iter().all(|path| path.contains("tipo-antt-")));
}

#[test]
fn receipt_verification_detects_tampering() {
    let dir = temp_dir("tamper");
    let binary = fake_checker(
        &dir,
        r#"
if [[ "$1" == "--version" ]]; then
  echo "antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
  exit 0
fi
if [[ "$1" == "check" ]]; then
  echo "Lib.antt: 1 declaration(s) admitted, 0 rejected, 0 with holes"
  exit 0
fi
if [[ "$1" == "type" ]]; then
  echo "Nat"
  exit 0
fi
exit 1
"#,
    );
    let cfg = config(binary);
    let mut receipt = check_antt_proof(&cfg, "data Toy", "identity").unwrap();
    receipt.theorem_type = "Bool".into();
    assert!(matches!(
        verify_antt_receipt(&cfg, "data Toy", "identity", &receipt),
        Err(AnttError::ReceiptMismatch(_))
    ));
}
