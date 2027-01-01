#!/usr/bin/env python3
"""Mutation-check M2.31 function small-step semantics."""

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
        "let_body_restore",
        "(fc-done bindings ctx value final kont)\n  f-step-if-true",
        "(fc-done bindings (cons slot ctx) value final kont)\n  f-step-if-true",
        "fEvalStepsKont",
    ),
    (
        "let_cleanup_dispatch",
        "let cleanSteps = fStepsSingle (f-step-let-body clean) in",
        "let cleanSteps = fStepsSingle (f-step-let-body flc-unit) in",
        "fEvalStepsKont",
    ),
    (
        "if_branch_dispatch",
        "(fStepsPrepend f-step-if-true thenSteps)",
        "(fStepsPrepend f-step-if-false thenSteps)",
        "fEvalStepsKont",
    ),
    (
        "apply_callee_context",
        "(fc-eval (cons (fBaseBinding baseArg) nil) (cons slot nil) body state\n        (cons (fk-apply-return bindings ctx) kont))\n  f-step-apply-return",
        "(fc-eval (cons (fBaseBinding baseArg) nil) ctx body state\n        (cons (fk-apply-return bindings ctx) kont))\n  f-step-apply-return",
        "fEvalStepsKont",
    ),
    (
        "apply_caller_restore",
        "(fc-done bindings caller value final kont)\n\ndata FSteps",
        "(fc-done bindings nil value final kont)\n\ndata FSteps",
        "fEvalStepsKont",
    ),
    (
        "owned_var_move_restore",
        "FStep (fc-eval bindings ctx (f-var index) state kont) nil\n      (fc-done bindings (fSetAt FSlot index (fs-moved id) ctx)\n        (fv-handle id) state kont)",
        "FStep (fc-eval bindings ctx (f-var index) state kont) nil\n      (fc-done bindings ctx (fv-handle id) state kont)",
        "fEvalStepsKont",
    ),
    (
        "delete_slot_restore",
        "FStep (fc-eval bindings ctx (f-delete index) state kont)\n      (cons (resource-event (ev-delete id)) nil)\n      (fc-done bindings (fSetAt FSlot index (fs-deleted id) ctx) fv-unit",
        "FStep (fc-eval bindings ctx (f-delete index) state kont)\n      (cons (resource-event (ev-delete id)) nil)\n      (fc-done bindings ctx fv-unit",
        "fEvalStepsKont",
    ),
    (
        "steps_append_association",
        "(idSym (fAppendAssoc {first = stepEvents} {second = restEvents} {third = secondEvents}))",
        "(fAppendAssoc {first = stepEvents} {second = restEvents} {third = secondEvents})",
        "fStepsAppend",
    ),
    (
        "progress_cons_dispatch",
        "fProgressOfSteps (f-steps-cons step rest) terminal = f-progress-step step",
        "fProgressOfSteps (f-steps-cons step rest) terminal = f-progress-terminal terminal",
        "fProgressOfSteps",
    ),
    (
        "typed_progress_projection",
        "fProgressOfSteps (fEvalSteps evaluated) f-terminal-done",
        "f-progress-terminal f-terminal-done",
        "fExecHasTypeProgress",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m231-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m231-mutation", "src": "."}))
        proof = scratch / "Lib.antt"
        env = os.environ.copy()
        env["ANTT_CACHE_DIR"] = str(scratch / "cache")

        def check() -> subprocess.CompletedProcess[str]:
            proof.write_bytes(original)
            return run([ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"], scratch, env)

        baseline = check()
        output = baseline.stdout + baseline.stderr
        if baseline.returncode != 0 or "2702 declaration(s) admitted" not in output:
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
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_31_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_31_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
