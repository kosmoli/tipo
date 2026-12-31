#!/usr/bin/env python3
"""Mutation-check the M2.43 Rust function run recorder."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PROOF_CORE = ROOT / "crates/tipo-core/src/proof_core.rs"
ORACLE = ROOT / "crates/tipo-core/tests/support/proof_core_oracle.rs"
TARGET = "proof_core_run_recorder_tests"

MUTATIONS = [
    (
        "zero_fuel_terminal_precheck",
        PROOF_CORE,
        """    for _ in 0..fuel {
        if config.is_terminal() {""",
        """    if config.is_terminal() {
        return RecordedRunExit::Done(record);
    }
    for _ in 0..fuel {
        if config.is_terminal() {""",
        "zero_fuel_always_limits_without_terminal_or_step_checks",
    ),
    (
        "terminal_guard_disabled",
        PROOF_CORE,
        """        if config.is_terminal() {
            return RecordedRunExit::Done(record);
        }""",
        """        if config.is_terminal() && false {
            return RecordedRunExit::Done(record);
        }""",
        "positive_fuel_checks_terminal_before_stepping",
    ),
    (
        "inclusive_fuel",
        PROOF_CORE,
        "    for _ in 0..fuel {",
        "    for _ in 0..=fuel {",
        "unit_and_new_handle_pin_one_step_limit_and_two_step_done",
    ),
    (
        "any_done_is_terminal",
        PROOF_CORE,
        "        matches!(self, Self::Done { kont, .. } if kont.is_empty())",
        "        matches!(self, Self::Done { .. })",
        "exact_1024_transitions_limit_without_post_exhaustion_terminal_check",
    ),
    (
        "stuck_as_limit",
        PROOF_CORE,
        """                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record,
                };""",
        """                let failure = classify_step_failure(&config, &error);
                let _ = failure;
                return RecordedRunExit::Limit(record);""",
        "immediate_stuck_preserves_the_empty_successful_prefix",
    ),
    (
        "stuck_as_done",
        PROOF_CORE,
        """                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record,
                };""",
        """                let failure = classify_step_failure(&config, &error);
                let _ = failure;
                return RecordedRunExit::Done(record);""",
        "immediate_stuck_preserves_the_empty_successful_prefix",
    ),
    (
        "drop_prefix_on_stuck",
        PROOF_CORE,
        """                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record,
                };""",
        """                let failure = classify_step_failure(&config, &error);
                return RecordedRunExit::Stuck {
                    failure,
                    error,
                    record: ProofRunRecord {
                        steps: vec![config.clone()],
                        step_events: Vec::new(),
                    },
                };""",
        "prefixed_stuck_preserves_three_successful_transitions",
    ),
    (
        "drop_prefix_on_limit",
        PROOF_CORE,
        """    RecordedRunExit::Limit(record)
}

pub fn run_f""",
        """    RecordedRunExit::Limit(ProofRunRecord {
        steps: vec![config.clone()],
        step_events: Vec::new(),
    })
}

pub fn run_f""",
        "let_drop_preserves_exact_step_events_and_terminal_state",
    ),
    (
        "skip_empty_event_groups",
        PROOF_CORE,
        "        record.step_events.push(events);",
        """        if !events.is_empty() {
            record.step_events.push(events);
        }""",
        "let_drop_preserves_exact_step_events_and_terminal_state",
    ),
    (
        "overwrite_event_groups",
        PROOF_CORE,
        "        record.step_events.push(events);",
        "        record.step_events = vec![events];",
        "let_drop_preserves_exact_step_events_and_terminal_state",
    ),
    (
        "omit_final_config",
        PROOF_CORE,
        "        record.steps.push(config.clone());",
        "        let _ = config.clone();",
        "unit_and_new_handle_pin_one_step_limit_and_two_step_done",
    ),
    (
        "initial_empty_event_group",
        PROOF_CORE,
        """        steps: vec![config.clone()],
        step_events: Vec::new(),""",
        """        steps: vec![config.clone()],
        step_events: vec![Vec::new()],""",
        "zero_fuel_always_limits_without_terminal_or_step_checks",
    ),
    (
        "default_fuel_1023",
        PROOF_CORE,
        "pub const PROOF_CORE_RUN_FUEL: usize = 1024;",
        "pub const PROOF_CORE_RUN_FUEL: usize = 1023;",
        "legacy_run_keeps_exact_success_and_error_mapping",
    ),
    (
        "default_fuel_1025",
        PROOF_CORE,
        "pub const PROOF_CORE_RUN_FUEL: usize = 1024;",
        "pub const PROOF_CORE_RUN_FUEL: usize = 1025;",
        "exact_1024_transitions_limit_without_post_exhaustion_terminal_check",
    ),
    (
        "wrapper_stuck_error",
        PROOF_CORE,
        "        RecordedRunExit::Stuck { error, .. } => Err(error),",
        "        RecordedRunExit::Stuck { .. } => Err(ProofStepError::AlreadyDone),",
        "legacy_run_keeps_exact_success_and_error_mapping",
    ),
    (
        "wrapper_limit_error",
        PROOF_CORE,
        "        RecordedRunExit::Limit(_) => Err(ProofStepError::StepLimit),",
        "        RecordedRunExit::Limit(_) => Err(ProofStepError::AlreadyDone),",
        "exact_1024_transitions_limit_without_post_exhaustion_terminal_check",
    ),
    (
        "oracle_inclusive_fuel",
        ORACLE,
        "    for _ in 0..fuel {",
        "    for _ in 0..=fuel {",
        "fueled_differential_matrix_matches_independent_oracle",
    ),
]


def run_test(test: str | None) -> subprocess.CompletedProcess[str]:
    command = [
        "cargo",
        "test",
        "-p",
        "tipo-core",
        "--test",
        TARGET,
    ]
    if test:
        command.extend([test, "--", "--exact", "--nocapture"])
    else:
        command.extend(["--", "--nocapture"])
    return subprocess.run(
        command,
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    originals = {path: path.read_bytes() for path in (PROOF_CORE, ORACLE)}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}

    baseline = run_test(None)
    baseline_output = baseline.stdout + baseline.stderr
    if baseline.returncode != 0 or "14 passed" not in baseline_output:
        raise RuntimeError(f"baseline failed:\n{baseline_output}")

    for name, path, old, new, test in MUTATIONS:
        source = originals[path].decode()
        count = source.count(old)
        if count != 1:
            raise RuntimeError(f"{name}: anchor count is {count}, expected one")
        mutated = source.replace(old, new, 1).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{name}: mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run_test(test)
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{name}: mutation was accepted")
            if "test result: FAILED" not in output or "panicked at" not in output:
                raise RuntimeError(f"{name}: expected runtime assertion failure:\n{output}")
            print(f"M2_43_RUST_MUTATION_{name.upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError(f"{name}: restoration hash mismatch")

    restored = run_test(None)
    restored_output = restored.stdout + restored.stderr
    if restored.returncode != 0 or "14 passed" not in restored_output:
        raise RuntimeError(f"restored tests failed:\n{restored_output}")

    print("M2_43_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
