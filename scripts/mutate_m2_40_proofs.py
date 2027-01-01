#!/usr/bin/env python3
"""Mutation-check M2.40 function structured stuck reflection."""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "proofs/minimal/Lib.antt"
ANTT_BIN = os.environ.get(
    "ANTT_BIN", "/home/komo/works/tipo-tools/rattle/antt/target/release/antt"
)

MUTATIONS = [
    (
        "terminal_wrapper",
        "fStepFStuckComplete ff-already-done = Prim.refl",
        "fStepFStuckComplete ff-already-done = fStepFFailureStuckComplete ffail-let-body-no-bindings",
        "fStepFStuckComplete",
    ),
    (
        "duplicate_allocation_payload",
        """tDuplicateResourceOfAllocBTrue h =
  tDuplicateResourceOfEither (tDuplicateAllocBTrueSound h)""",
        """tDuplicateResourceOfAllocBTrue h =
  t-duplicate-resource-deleted (tMemBTrueSound (tDuplicateAllocBTrueSound h))""",
        "tDuplicateResourceOfAllocBTrue",
    ),
    (
        "var_unbound_payload",
        """    (λ noneEq. ffail-var-unbound (fNoSlotAtOfSlotAtNone noneEq))""",
        """    (λ noneEq. ffail-var-moved t-at-zero)""",
        "fVarFStuckSound",
    ),
    (
        "function_nonbase_payload",
        """fFunctionSlotFailureOfInferNone {arg = ft-arrow _ _} {body = body} inferNone =
  ff-function-nonbase-arg ff-nonbase-arrow""",
        """fFunctionSlotFailureOfInferNone {arg = ft-arrow _ _} {body = body} inferNone =
  ff-function-nonbase-res fb-unit ff-nonbase-arrow""",
        "fFunctionSlotFailureOfInferNone",
    ),
    (
        "delete_active_precedence",
        """        (λ activeEq stuckEq.
          ffail-delete-active-loan at (tLiveBSound liveEq)
            (tNoActiveLoanBFalseSound activeEq)))""",
        """        (λ activeEq stuckEq.
          ffail-delete-dead-resource at (tDeadResourceOfLiveBFalse activeEq)))""",
        "fDeleteSlotFStuckSound",
    ),
    (
        "let_body_shape_precedence",
        """        (λ bindingsFalse.
          ffail-let-body-tails-mismatch
            (ff-let-body-bindings-mismatch (fBindingsEqBFalseSound bindingsFalse)))""",
        """        (λ bindingsFalse.
          ffail-let-body-cleanup-failure Prim.refl Prim.refl
            (ff-clean-dead f-different-unit (t-dead-unallocated notMemZeroNil)))""",
        "fLetBodyCtxFStuckSound",
    ),
    (
        "apply_return_shape_payload",
        """fApplyReturnCtxFStuckSound {bindings = nil} stuck =
  ffail-apply-return-invalid-context ff-return-ctx-no-bindings""",
        """fApplyReturnCtxFStuckSound {bindings = nil} stuck =
  ffail-apply-return-invalid-context (ff-return-ctx-valid-shape ff-return-binding-unit)""",
        "fApplyReturnCtxFStuckSound",
    ),
    (
        "done_terminal_payload",
        """fStepFStuckSound {config = fc-done bindings ctx value state nil} stuck = ff-already-done""",
        """fStepFStuckSound {config = fc-done bindings ctx value state nil} stuck =
  ff-failure ffail-let-body-no-bindings""",
        "fStepFStuckSound",
    ),
    (
        "var_function_completion",
        """fVarFailureStuckComplete (ffail-var-function-invalid at failure) =
  fStepOptionBindSomeRespect (fSlotAtComplete at)
    (fStepOptionBindNoneRespect (fFunctionSlotFStuckComplete failure))""",
        """fVarFailureStuckComplete (ffail-var-function-invalid at failure) =
  fStepOptionBindSomeRespect (fSlotAtComplete at) Prim.refl""",
        "fVarFailureStuckComplete",
    ),
    (
        "let_body_cleanup_completion",
        """    (fStepBoolCaseRespectTo (fCleanLegalBFalseOfCleanupFailure clean)
      Prim.refl Prim.refl) Prim.refl""",
        """    Prim.refl""",
        "fLetBodyFailureStuckComplete",
    ),
    (
        "failure_step_exclusion",
        """fStepFFailureNotStep failure step =
  elim (fStepFStuckOfStep step (fStepFFailureStuckComplete failure)) [ ]""",
        """fStepFFailureNotStep failure step =
  elim (fStepFStuckOfStep step (fStepFStuckComplete ff-already-done)) [ ]""",
        "fStepFFailureNotStep",
    ),
    (
        "progress_not_stuck",
        """fStepFNotStuckOfProgress progress notTerminal stuck =
  let terminal = fStepFStuckTerminalOfProgress progress stuck in
  elim (notTerminal terminal) [ ]""",
        """fStepFNotStuckOfProgress progress notTerminal stuck = stuck""",
        "fStepFNotStuckOfProgress",
    ),
    (
        "active_loan_probe",
        """m240DeleteActiveFails =
  ff-failure (ffail-delete-active-loan t-at-zero
    (mem-head, notMemZeroNil) mem-loan-resource-head)""",
        """m240DeleteActiveFails =
  ff-failure (ffail-delete-dead-resource t-at-zero
    (t-dead-unallocated notMemZeroNil))""",
        "m240DeleteActiveFails",
    ),
    (
        "terminal_probe",
        "m240TerminalFails = ff-already-done",
        "m240TerminalFails = ff-failure ffail-let-body-no-bindings",
        "m240TerminalFails",
    ),
    (
        "option_stuck_evidence",
        """fStepOptionBindStuckInvElim {option = to-none} h onNone onSome = onNone Prim.refl""",
        """fStepOptionBindStuckInvElim {option = to-none} h onNone onSome = onNone h""",
        "fStepOptionBindStuckInvElim",
    ),
    (
        "cleanup_active_payload",
        """        (λ liveEq noLoanEq.
          ff-clean-active-loan (fDifferentOfNotSame notSameEq)
            (tLiveBSound liveEq) (tNoActiveLoanBFalseSound noLoanEq)))""",
        """        (λ liveEq noLoanEq.
          ff-clean-dead (fDifferentOfNotSame notSameEq)
            (tDeadResourceOfLiveBFalse noLoanEq)))""",
        "fCleanLegalBFalseSound",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m240-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m240-mutation", "src": "."}))
        proof = scratch / "Lib.antt"
        env = os.environ.copy()
        env["ANTT_CACHE_DIR"] = str(scratch / "cache")

        def check() -> subprocess.CompletedProcess[str]:
            proof.write_bytes(original)
            return run([ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"], scratch, env)

        baseline = check()
        output = baseline.stdout + baseline.stderr
        if baseline.returncode != 0 or "2815 declaration(s) admitted" not in output:
            raise RuntimeError(f"baseline failed:\n{output}")

        for name, old, new, theorem in MUTATIONS:
            count = source.count(old)
            if count != 1:
                raise RuntimeError(f"{name}: mutation anchor count is {count}, expected one")
            mutated = source.replace(old, new, 1).encode()
            if mutated == original:
                raise RuntimeError(f"{name}: mutation did not change the source")
            try:
                proof.write_bytes(mutated)
                result = run([ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"], scratch, env)
                output = result.stdout + result.stderr
                if result.returncode == 0:
                    raise RuntimeError(f"{name}: mutation was accepted")
                if theorem not in output or not any(
                    marker in output
                    for marker in (
                        "TypeMismatch",
                        "ConstructorOfWrongType",
                        "IndexEquationNotSolved",
                        "MissingCases",
                        "ConstructorArity",
                        "ExpectedFunctionType",
                        "CannotInfer",
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_40_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_40_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
