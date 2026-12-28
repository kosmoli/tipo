#!/usr/bin/env python3
"""Mutation-check the M2.15 Rust proof-core certificate guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CORE = ROOT / "crates/tipo-core/src/proof_core.rs"
CORRESPONDENCE = ROOT / "crates/tipo-core/src/proof_core_correspondence.rs"

MUTATIONS = [
    {
        "name": "typing_validation",
        "path": CORRESPONDENCE,
        "target": "proof_core_correspondence_tests",
        "test": "rejects_ill_typed_initial_expression",
        "old": "    if !crate::proof_core::config_has_type(initial, result) {",
        "new": "    if false && !crate::proof_core::config_has_type(initial, result) {",
        "expected": "rejects_ill_typed_initial_expression",
    },
    {
        "name": "step_recording",
        "path": CORE,
        "target": "proof_core_tests",
        "test": "run_records_complete_trace",
        "old": "        steps.push(config.clone());",
        "new": "        let _ = config.clone();",
        "expected": "run_records_complete_trace",
    },
    {
        "name": "canonical_regeneration",
        "path": CORRESPONDENCE,
        "target": "proof_core_correspondence_tests",
        "test": "canonical_source_round_trip_and_tamper_rejection",
        "old": "    if proof != expected {",
        "new": "    if false && proof != expected {",
        "expected": "canonical_source_round_trip_and_tamper_rejection",
    },
]


def replace_once(text: str, old: str, new: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"expected one mutation anchor, found {count}")
    return text.replace(old, new, 1)


def run_test(target: str, name: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            target,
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
    originals = {path: path.read_bytes() for path in (CORE, CORRESPONDENCE)}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}
    texts = {path: data.decode() for path, data in originals.items()}

    for mutation in MUTATIONS:
        path = mutation["path"]
        baseline = run_test(mutation["target"], mutation["test"])
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline test {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )

        mutated = replace_once(texts[path], mutation["old"], mutation["new"]).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{mutation['name']} mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run_test(mutation["target"], mutation["test"])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']} mutation was accepted")
            if mutation["expected"] not in output or not any(
                marker in output for marker in ("assertion", "panicked")
            ):
                raise RuntimeError(
                    f"{mutation['name']} mutation failed for an unexpected reason:\n{output}"
                )
            print(f"M2_15_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError("Rust source restoration hash mismatch")

    for target, expected in (
        ("proof_core_tests", "16 passed"),
        ("proof_core_correspondence_tests", "15 passed"),
    ):
        restored = subprocess.run(
            ["cargo", "test", "-p", "tipo-core", "--test", target],
            cwd=ROOT,
            text=True,
            capture_output=True,
            check=False,
        )
        if restored.returncode != 0 or expected not in restored.stdout:
            raise RuntimeError(
                f"restored {target} failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_15_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
