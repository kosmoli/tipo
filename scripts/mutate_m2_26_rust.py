#!/usr/bin/env python3
"""Mutation-check M2.26 Rust proof-core certificate gates and wiring."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CORE = ROOT / "crates/tipo-core/src/proof_core_certificate.rs"
CLI = ROOT / "protos/reference-interpreter/tests/cli.rs"

CORE_TEST = "proof_core_certificate_tests"
CLI_TEST = "cli_proof_core_certificate_emit_check_and_tamper"

MUTATIONS = [
    (
        "version_guard",
        CORE,
        "if certificate.version != PROOF_CORE_CERTIFICATE_VERSION {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_wrong_version_and_malformed_record_shapes",
            "--",
            "--exact",
        ],
        "certificate_rejects_wrong_version_and_malformed_record_shapes",
    ),
    (
        "shape_guard",
        CORE,
        "if certificate.run.steps.len() != certificate.run.step_events.len() + 1 {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_wrong_version_and_malformed_record_shapes",
            "--",
            "--exact",
        ],
        "certificate_rejects_wrong_version_and_malformed_record_shapes",
    ),
    (
        "typing_guard",
        CORE,
        ".map_err(ProofCoreCertificateError::Typing)?;",
        ".ok();",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_ill_typed_input_and_unsupported_events",
            "--",
            "--exact",
        ],
        "certificate_rejects_ill_typed_input_and_unsupported_events",
    ),
    (
        "initial_config_guard",
        CORE,
        "if certificate.run.steps[0] != initial {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_wrong_endpoints_and_flattened_events",
            "--",
            "--exact",
        ],
        "certificate_rejects_wrong_endpoints_and_flattened_events",
    ),
    (
        "terminal_config_guard",
        CORE,
        "if certificate.run.steps.last().unwrap() != &terminal {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_wrong_endpoints_and_flattened_events",
            "--",
            "--exact",
        ],
        "certificate_rejects_wrong_endpoints_and_flattened_events",
    ),
    (
        "unsupported_event_guard",
        CORE,
        "if !supported_event(events) {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_ill_typed_input_and_unsupported_events",
            "--",
            "--exact",
        ],
        "certificate_rejects_ill_typed_input_and_unsupported_events",
    ),
    (
        "flattened_events_guard",
        CORE,
        "if flattened != certificate.commitment.events {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_wrong_endpoints_and_flattened_events",
            "--",
            "--exact",
        ],
        "certificate_rejects_wrong_endpoints_and_flattened_events",
    ),
    (
        "step_guard",
        CORE,
        "if computed != (events.clone(), next.clone()) {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "certificate_rejects_forged_steps_and_extra_terminal_steps",
            "--",
            "--exact",
        ],
        "certificate_rejects_forged_steps_and_extra_terminal_steps",
    ),
    (
        "emitter_theorem_wiring",
        CORE,
        "m226CertificateCorrect = rCheckCertificateCommittedSound m226GeneratedCertificateChecked",
        "m226CertificateCorrect = rCheckCertificateCommittedSound m226CertificateChecked",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "canonical_certificate_is_accepted_by_real_antt",
            "--",
            "--exact",
        ],
        "canonical_certificate_is_accepted_by_real_antt",
    ),
    (
        "emitter_checked_proof",
        CORE,
        "m226GeneratedCertificateChecked = Prim.refl",
        "m226GeneratedCertificateChecked = m226CertificateChecked",
        "cargo",
        [
            "test",
            "-p",
            "tipo-core",
            "--test",
            CORE_TEST,
            "canonical_certificate_is_accepted_by_real_antt",
            "--",
            "--exact",
        ],
        "canonical_certificate_is_accepted_by_real_antt",
    ),
    (
        "canonical_source_guard",
        CORE,
        "if proof != expected {",
        "if false {",
        "cargo",
        [
            "test",
            "-p",
            "tipo-reference-interpreter",
            "--test",
            "cli",
            CLI_TEST,
            "--",
            "--exact",
        ],
        CLI_TEST,
    ),
]


def run(command: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=ROOT, text=True, capture_output=True, check=False)


def main() -> int:
    originals = {path: path.read_bytes() for path in (CORE, CLI)}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}

    baseline = run(["cargo", "test", "-p", "tipo-core", "--test", CORE_TEST])
    if baseline.returncode != 0 or "8 passed" not in baseline.stdout:
        raise RuntimeError(f"core baseline failed:\n{baseline.stdout}\n{baseline.stderr}")
    baseline_cli = run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-reference-interpreter",
            "--test",
            "cli",
            CLI_TEST,
            "--",
            "--exact",
        ]
    )
    if baseline_cli.returncode != 0 or "1 passed" not in baseline_cli.stdout:
        raise RuntimeError(f"CLI baseline failed:\n{baseline_cli.stdout}\n{baseline_cli.stderr}")

    for name, path, old, new, program, arguments, test_name in MUTATIONS:
        source = originals[path].decode()
        if source.count(old) != 1:
            raise RuntimeError(f"{name}: mutation anchor count is not one")
        mutated = source.replace(old, new, 1).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{name}: mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run([program, *arguments])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{name}: mutation was accepted")
            if test_name not in output or "FAILED" not in output:
                raise RuntimeError(f"{name}: unexpected failure:\n{output}")
            print(f"M2_26_RUST_MUTATION_{name.upper()}=EXPECTED_RED")
        finally:
            for original_path, data in originals.items():
                original_path.write_bytes(data)
                if hashlib.sha256(original_path.read_bytes()).hexdigest() != hashes[original_path]:
                    raise RuntimeError("restoration hash mismatch")

    restored = run(["cargo", "test", "-p", "tipo-core", "--test", CORE_TEST])
    if restored.returncode != 0 or "8 passed" not in restored.stdout:
        raise RuntimeError(f"restored core tests failed:\n{restored.stdout}\n{restored.stderr}")
    print("M2_26_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
