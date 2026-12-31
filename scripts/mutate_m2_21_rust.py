#!/usr/bin/env python3
"""Mutation-check M2.21 Rust run boundary behavior."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PRODUCTION = ROOT / "crates/tipo-core/src/proof_core.rs"
ORACLE = ROOT / "crates/tipo-core/tests/support/proof_core_oracle.rs"
BOUNDARY_TEST = "oracle_run_pins_the_1024_step_boundary"
PRECEDENCE_TEST = "oracle_run_pins_terminal_and_stuck_precedence"

MUTATIONS = [
    {
        "name": "production_step_limit",
        "file": PRODUCTION,
        "test": BOUNDARY_TEST,
        "old": "    match record_run(PROOF_CORE_RUN_FUEL, config) {",
        "new": "    match record_run(PROOF_CORE_RUN_FUEL + 1, config) {",
    },
    {
        "name": "oracle_step_limit",
        "file": ORACLE,
        "test": BOUNDARY_TEST,
        "old": "    for _ in 0..1024 {",
        "new": "    for _ in 0..1025 {",
    },
    {
        "name": "production_terminal_check",
        "file": PRODUCTION,
        "test": PRECEDENCE_TEST,
        "old": "        if config.is_terminal() {",
        "new": "        if false {",
    },
    {
        "name": "oracle_terminal_check",
        "file": ORACLE,
        "test": PRECEDENCE_TEST,
        "old": """pub fn oracle_run(config: ProofConfig) -> Result<ProofRun, ProofStepError> {
    let mut config = config;
    let mut events = Vec::new();
    let mut step_events = Vec::new();
    let mut steps = vec![config.clone()];
    for _ in 0..1024 {
        if matches!(&config, ProofConfig::Done { kont, .. } if kont.is_empty()) {""",
        "new": """pub fn oracle_run(config: ProofConfig) -> Result<ProofRun, ProofStepError> {
    let mut config = config;
    let mut events = Vec::new();
    let mut step_events = Vec::new();
    let mut steps = vec![config.clone()];
    for _ in 0..1024 {
        if false {""",
    },
    {
        "name": "production_stuck_as_limit",
        "file": PRODUCTION,
        "test": PRECEDENCE_TEST,
        "old": """        let (events, next) = match step(&config) {
            Ok(step) => step,
            Err(error) => {
                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record,
                };
            }
        };""",
        "new": """        let (events, next) = match step(&config) {
            Ok(step) => step,
            Err(error) => {
                let _ = classify_step_failure(&config, &error);
                return RecordedRunExit::Limit(record);
            }
        };""",
    },
    {
        "name": "oracle_stuck_as_limit",
        "file": ORACLE,
        "test": PRECEDENCE_TEST,
        "old": "        let (events_for_step, next) = oracle_step(&config)?;",
        "new": "        let (events_for_step, next) = oracle_step(&config)\n"
        "            .map_err(|_| ProofStepError::StepLimit)?;",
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
    originals = {path: path.read_bytes() for path in (PRODUCTION, ORACLE)}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}
    for mutation in MUTATIONS:
        path = mutation["file"]
        source = originals[path].decode()
        baseline = run_test(mutation["test"])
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
            result = run_test(mutation["test"])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']}: mutation was accepted")
            if "panicked" not in output or not any(
                marker in output
                for marker in ("assertion", "must succeed", "left:", "right:")
            ):
                raise RuntimeError(f"{mutation['name']}: unexpected failure:\n{output}")
            print(f"M2_21_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError(f"{path.name} restoration hash mismatch")

    for path in (PRODUCTION, ORACLE):
        restored = run_test(BOUNDARY_TEST)
        if restored.returncode != 0 or "1 passed" not in restored.stdout:
            raise RuntimeError(f"restored {path.name} failed:\n{restored.stdout}\n{restored.stderr}")
    print("M2_21_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
