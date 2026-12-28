#!/usr/bin/env python3
"""Mutation-check the M2.19 Rust correctness oracle."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
ORACLE = ROOT / "crates/tipo-core/tests/support/proof_core_oracle.rs"

MUTATIONS = [
    {
        "name": "binding_lookup",
        "test": "oracle_infer_matches_literals_variables_and_control_flow",
        "old": "        .get(index)\n        .copied()",
        "new": "        .get(index.saturating_add(1))\n        .copied()",
    },
    {
        "name": "let_annotation_check",
        "test": "oracle_infer_preserves_exact_errors",
        "old": "            if found != *ty {",
        "new": "            if false && found != *ty {",
    },
    {
        "name": "delete_event",
        "test": "oracle_step_matches_move_delete_and_guard_order",
        "old": "                    vec![TraceEvent::Delete(*resource)],",
        "new": "                    vec![TraceEvent::Drop(*resource)],",
    },
    {
        "name": "run_history",
        "test": "oracle_run_matches_complete_history_and_step_limit",
        "old": "        steps.push(config.clone());",
        "new": "        let _ = config.clone();",
    },
    {
        "name": "step_limit",
        "test": "oracle_run_pins_the_1024_step_boundary",
        "old": "    for _ in 0..1024 {",
        "new": "    for _ in 0..1025 {",
    },
]


def run_test(name: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            "proof_core_oracle_tests",
            name,
            "--",
            "--exact",
        ],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    original = ORACLE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    for mutation in MUTATIONS:
        baseline = run_test(mutation["test"])
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )
        if source.count(mutation["old"]) != 1:
            raise RuntimeError(f"{mutation['name']}: mutation anchor count is not one")
        mutated = source.replace(mutation["old"], mutation["new"], 1).encode()
        if mutated == original:
            raise RuntimeError(f"{mutation['name']}: mutation did not change the source")
        try:
            ORACLE.write_bytes(mutated)
            result = run_test(mutation["test"])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']}: mutation was accepted")
            if "panicked" not in output or "assertion" not in output:
                raise RuntimeError(f"{mutation['name']}: unexpected failure:\n{output}")
            print(f"M2_19_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            ORACLE.write_bytes(original)
            if hashlib.sha256(ORACLE.read_bytes()).hexdigest() != original_hash:
                raise RuntimeError("oracle restoration hash mismatch")

    restored = subprocess.run(
        ["cargo", "test", "-p", "tipo-core", "--test", "proof_core_oracle_tests"],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )
    if restored.returncode != 0 or "11 passed" not in restored.stdout:
        raise RuntimeError(
            f"restored oracle failed:\n{restored.stdout}\n{restored.stderr}"
        )
    print("M2_19_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
