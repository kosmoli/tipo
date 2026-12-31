#!/usr/bin/env python3
"""Mutation-check the M2.44 Rust structured failure mirror."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "crates/tipo-core/src/proof_core.rs"
TARGET = "proof_core_function_failure_tests"

MUTATIONS = [
    (
        "var_unbound_index_zero",
        "ProofExpr::Var(index) => ProofStepFailure::VarUnbound { index: *index },",
        "ProofExpr::Var(index) => ProofStepFailure::VarUnbound { index: 0 },",
        "unbound_variable_preserves_the_requested_index",
    ),
    (
        "var_borrowed_as_moved",
        """        ProofSlot::Borrowed { resource, loan } => Some(ProofStepFailure::VarBorrowed {
            index,
            resource: *resource,
            loan: *loan,
        }),""",
        """        ProofSlot::Borrowed { resource, .. } => Some(ProofStepFailure::VarMoved {
            index,
            resource: *resource,
        }),""",
        "variable_slot_shapes_remain_distinct_and_keep_legacy_zero_index",
    ),
    (
        "duplicate_reason_always_allocated",
        """    if state.allocated.contains(&resource) {
        DuplicateResourceReason::Allocated
    } else {
        DuplicateResourceReason::Deleted
    }""",
        """    let _ = (state, resource);
    DuplicateResourceReason::Allocated""",
        "duplicate_resource_preserves_history_reason_and_allocated_precedence",
    ),
    (
        "dead_reason_always_unallocated",
        """    if state.deleted.contains(&resource) {
        DeadResourceReason::Deleted
    } else {
        DeadResourceReason::Unallocated
    }""",
        """    let _ = (state, resource);
    DeadResourceReason::Unallocated""",
        "delete_checks_liveness_before_active_loans",
    ),
    (
        "delete_active_as_dead",
        """        ) => ProofStepFailure::DeleteActiveLoan {
            resource: *resource,
        },""",
        """        ) => ProofStepFailure::DeleteDeadResource {
            resource: *resource,
            reason: DeadResourceReason::Unallocated,
        },""",
        "delete_checks_liveness_before_active_loans",
    ),
    (
        "let_body_empty_as_invalid_slot",
        """                if ctx.is_empty() {
                    ProofStepFailure::LetBodyNoContext
                } else {""",
        """                if ctx.is_empty() {
                    ProofStepFailure::LetBodyCleanupInvalidSlot {
                        slot: ProofSlot::Unit,
                        value: ProofValue::Unit,
                    }
                } else {""",
        "let_body_distinguishes_empty_context_from_cleanup_failure",
    ),
    (
        "if_found_type_unit",
        "Some(ProofCont::If { .. }) => ProofStepFailure::IfNonBool { found: *found },",
        "Some(ProofCont::If { .. }) => ProofStepFailure::IfNonBool { found: ProofType::Unit },",
        "if_non_bool_preserves_the_found_type",
    ),
    (
        "borrow_return_wrong_loan_as_resource",
        """            } else if actual_loan != loan {
                Some(ProofStepFailure::BorrowReturnWrongLoan {
                    expected: *loan,
                    actual: *actual_loan,
                })""",
        """            } else if actual_loan != loan {
                Some(ProofStepFailure::BorrowReturnWrongResource {
                    expected: *resource,
                    actual: *actual_resource,
                })""",
        "borrow_return_all_shape_failures_precede_unknown_loan",
    ),
    (
        "borrow_start_index_zero",
        "ProofStepFailure::BorrowStartUnbound { index: *owner }",
        "ProofStepFailure::BorrowStartUnbound { index: 0 }",
        "borrow_start_lookup_shape_and_duplicate_loan_are_distinct",
    ),
    (
        "read_unknown_as_duplicate",
        """        ) => ProofStepFailure::ReadUnknownLoan { loan: *loan },""",
        """        ) => ProofStepFailure::BorrowStartDuplicateLoan { loan: *loan },""",
        "read_lookup_shape_and_unknown_loan_are_distinct",
    ),
    (
        "terminal_as_legacy_failure",
        "        return ProofStepFails::AlreadyDone;",
        "        return ProofStepFails::Failure(ProofStepFailure::Legacy(ProofStepError::AlreadyDone));",
        "terminal_already_done_is_separate_from_nonterminal_failure",
    ),
    (
        "all_failures_already_done",
        "    ProofStepFails::Failure(failure)",
        "    let _ = failure;\n    ProofStepFails::AlreadyDone",
        "unbound_variable_preserves_the_requested_index",
    ),
    (
        "legacy_display_changed",
        """            Self::ExpectedMove(index) => write!(f, "handle at {index} requires move"),
            Self::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            Self::DeadResource(resource) => write!(f, "dead resource {resource:?}"),""",
        """            Self::ExpectedMove(index) => write!(f, "moved handle at {index}"),
            Self::TypeMismatch { expected, found } => {
                write!(f, "type mismatch: expected {expected:?}, found {found:?}")
            }
            Self::DeadResource(resource) => write!(f, "dead resource {resource:?}"),""",
        "legacy_zero_index_and_display_quirks_are_preserved",
    ),
    (
        "step_f_stuck_as_step",
        "        Err(_) => ProofStepResult::Stuck,",
        "        Err(_) => ProofStepResult::Step { events: Vec::new(), next: Box::new(config.clone()) },",
        "unbound_variable_preserves_the_requested_index",
    ),
    (
        "step_fails_ignores_errors",
        "        Err(error) => Some(classify_step_failure(config, &error)),",
        "        Err(_) => None,",
        "unbound_variable_preserves_the_requested_index",
    ),
]


def run_test(test: str | None) -> subprocess.CompletedProcess[str]:
    command = ["cargo", "test", "-p", "tipo-core", "--test", TARGET]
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
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()

    baseline = run_test(None)
    baseline_output = baseline.stdout + baseline.stderr
    if baseline.returncode != 0 or "22 passed" not in baseline_output:
        raise RuntimeError(f"baseline failed:\n{baseline_output}")

    for name, old, new, test in MUTATIONS:
        count = source.count(old)
        if count != 1:
            raise RuntimeError(f"{name}: anchor count is {count}, expected one")
        mutated = source.replace(old, new, 1).encode()
        if mutated == original:
            raise RuntimeError(f"{name}: mutation did not change the source")
        try:
            SOURCE.write_bytes(mutated)
            result = run_test(test)
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{name}: mutation was accepted")
            if "test result: FAILED" not in output or "panicked at" not in output:
                raise RuntimeError(f"{name}: expected runtime assertion failure:\n{output}")
            print(f"M2_44_RUST_MUTATION_{name.upper()}=EXPECTED_RED")
        finally:
            SOURCE.write_bytes(original)
            if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != original_hash:
                raise RuntimeError(f"{name}: restoration hash mismatch")

    restored = run_test(None)
    restored_output = restored.stdout + restored.stderr
    if restored.returncode != 0 or "22 passed" not in restored_output:
        raise RuntimeError(f"restored tests failed:\n{restored_output}")

    print("M2_44_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
