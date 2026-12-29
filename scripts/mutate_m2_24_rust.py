#!/usr/bin/env python3
"""Mutation-check M2.24 authority and resolved-input closure."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
AUTHORITY = ROOT / "crates/tipo-core/src/authority.rs"
SAFETY = ROOT / "crates/tipo-core/src/safety.rs"
MAIN = ROOT / "protos/reference-interpreter/src/main.rs"

MUTATIONS = [
    {
        "name": "dependency_lock_omitted",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_digest_is_stable_and_file_sensitive",
        "old": 'let mut paths = vec![root.join("Cargo.lock"), root.join("Cargo.toml")];',
        "new": 'let mut paths = vec![root.join("Cargo.toml")];',
    },
    {
        "name": "semantics_files_ignored",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_digest_is_stable_and_file_sensitive",
        "old": 'if path.is_file() && path.extension().is_some_and(|extension| extension == "md") {',
        "new": 'if false && path.is_file() && path.extension().is_some_and(|extension| extension == "md") {',
    },
    {
        "name": "kernel_binary_zero",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_kernel_identity_is_binary_sensitive",
        "old": "let binary_sha256 = sha256_file(&config.binary)?;",
        "new": "let binary_sha256 = [0u8; 32];",
    },
    {
        "name": "report_identity_guard",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_rejects_report_identity_mismatch",
        "old": "if report.antt.version != version_number || report.antt.kernel_build != kernel_build {",
        "new": "if false && (report.antt.version != version_number || report.antt.kernel_build != kernel_build) {",
    },
    {
        "name": "report_holes_guard",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_rejects_holes_axioms_and_dirty_trust",
        "old": "            || report.holes.declarations != 0\n            || report.holes.goals != 0\n",
        "new": "",
    },
    {
        "name": "report_axioms_guard",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_rejects_holes_axioms_and_dirty_trust",
        "old": "            || !report.axioms.is_empty()\n            || !report.axioms_not_accepted.is_empty()\n",
        "new": "",
    },
    {
        "name": "report_trust_guard",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_rejects_holes_axioms_and_dirty_trust",
        "old": "            || !report.trust.clean\n            || !report.trust.assumed.is_empty()\n            || !report.trust.on_trust.is_empty()\n            || !report.trust.native_extensions.is_empty()\n",
        "new": "",
    },
    {
        "name": "source_commit_guard",
        "file": AUTHORITY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "authority_verifies_optional_source_commit",
        "old": "if expected != &commit {",
        "new": "if expected != &commit && false {",
    },
    {
        "name": "erasure_environment",
        "file": SAFETY,
        "package": "tipo-core",
        "target": "authority_tests",
        "test": "non_default_authority_round_trips_certificate_and_erasure",
        "old": "let correct = check_program_correct(typed, env, contract, certificate)?;",
        "new": "let correct = check_program_correct(typed, &Env::fixture(), contract, certificate)?;",
    },
    {
        "name": "cli_authority_fallback",
        "file": MAIN,
        "package": "tipo-reference-interpreter",
        "target": "cli",
        "test": "cli_certify_and_verify_round_trip",
        "old": "Ok(authority_from_env()?.commitment())",
        "new": "Ok(Env::fixture())",
    },
    {
        "name": "module_cli_authority",
        "file": MAIN,
        "package": "tipo-reference-interpreter",
        "target": "cli",
        "test": "cli_module_certificate_certify_verify_and_erase",
        "old": "generate_module_certificate(&module, &authority_env_from_env()?, &contract)",
        "new": "generate_module_certificate(&module, &Env::fixture(), &contract)",
    },
]


def run_test(mutation: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            mutation["package"],
            "--test",
            mutation["target"],
            mutation["test"],
            "--",
            "--exact",
        ],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    paths = sorted({mutation["file"] for mutation in MUTATIONS})
    originals = {path: path.read_bytes() for path in paths}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}
    for mutation in MUTATIONS:
        path = mutation["file"]
        source = originals[path].decode()
        baseline = run_test(mutation)
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )
        if source.count(mutation["old"]) != 1:
            raise RuntimeError(f"{mutation['name']}: mutation anchor count is not one")
        mutated = source.replace(mutation["old"], mutation["new"], 1).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{mutation['name']}: mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run_test(mutation)
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']}: mutation was accepted")
            if "panicked" not in output or mutation["test"] not in output:
                raise RuntimeError(f"{mutation['name']}: unexpected failure:\n{output}")
            print(f"M2_24_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError(f"{path.name} restoration hash mismatch")

    for mutation in MUTATIONS:
        restored = run_test(mutation)
        if restored.returncode != 0 or "1 passed" not in restored.stdout:
            raise RuntimeError(
                f"restored {mutation['test']} failed:\n"
                f"{restored.stdout}\n{restored.stderr}"
            )
    print("M2_24_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
