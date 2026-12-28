#!/usr/bin/env python3
"""Mutation-check the M2.14 Rust proof-core guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "crates/tipo-core/src/proof_core.rs"

MUTATIONS = [
    {
        "name": "typing_guard",
        "test": "plain_borrow_variable_is_rejected",
        "old": "                ProofBinding::Borrowed => Err(ProofTypeError::ExpectedBorrow(*index)),",
        "new": "                ProofBinding::Borrowed => Ok(ProofType::Ref),",
        "expected": "plain_borrow_variable_is_rejected",
    },
    {
        "name": "progress_guard",
        "test": "delete_with_active_loan_is_rejected",
        "old": "                if !state.no_active_loan(*resource) {\n"
        "                    return Err(ProofStepError::ActiveLoan(*resource));\n"
        "                }",
        "new": "                if false && !state.no_active_loan(*resource) {\n"
        "                    return Err(ProofStepError::ActiveLoan(*resource));\n"
        "                }",
        "expected": "delete_with_active_loan_is_rejected",
    },
    {
        "name": "trace_safety_guard",
        "test": "bad_borrow_read_is_not_resource_safe",
        "old": "pub fn resource_safe(events: &[TraceEvent]) -> bool {\n"
        "    validate_trace_safe(&Trace {\n"
        "        events: events.to_vec(),\n"
        "    })\n"
        "}",
        "new": "pub fn resource_safe(_events: &[TraceEvent]) -> bool {\n"
        "    true\n"
        "}",
        "expected": "bad_borrow_read_is_not_resource_safe",
    },
]


def replace_once(text: str, old: str, new: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"expected one mutation anchor, found {count}")
    return text.replace(old, new, 1)


def run_test(name: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            "proof_core_tests",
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
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    text = original.decode()

    for mutation in MUTATIONS:
        baseline = run_test(mutation["test"])
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline test {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )

        mutated = replace_once(text, mutation["old"], mutation["new"]).encode()
        if mutated == original:
            raise RuntimeError(f"{mutation['name']} mutation did not change the source")
        try:
            SOURCE.write_bytes(mutated)
            result = run_test(mutation["test"])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']} mutation was accepted")
            if mutation["expected"] not in output or not any(
                marker in output for marker in ("assertion", "panicked")
            ):
                raise RuntimeError(
                    f"{mutation['name']} mutation failed for an unexpected reason:\n{output}"
                )
            print(f"M2_14_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            SOURCE.write_bytes(original)
            if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != original_hash:
                raise RuntimeError("Rust source restoration hash mismatch")

    restored = subprocess.run(
        ["cargo", "test", "-p", "tipo-core", "--test", "proof_core_tests"],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )
    if restored.returncode != 0 or "16 passed" not in restored.stdout:
        raise RuntimeError(
            f"restored proof-core tests failed:\n{restored.stdout}\n{restored.stderr}"
        )

    print("M2_14_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
