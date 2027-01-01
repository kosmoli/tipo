#!/usr/bin/env python3
"""Mutation-check M2.32 function determinism."""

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
        "var_owned_dispatch",
        """fVarSlotF bindings index (fs-owned id) ctx state kont =
  fStepBoolCase (tLiveB id state)
    (fs-step nil
      (fc-done bindings (fSetAt FSlot index (fs-moved id) ctx) (fv-handle id) state kont))
    fs-stuck""",
        """fVarSlotF bindings index (fs-owned id) ctx state kont = fs-stuck""",
        "fStepFComplete",
    ),
    (
        "new_guard_order",
        """fStepF (fc-eval bindings ctx f-new state kont) =
  fStepBoolCase (tDuplicateAllocB state.nextId state)
    fs-stuck
    (fs-step (cons (resource-event (ev-allocate state.nextId)) nil)""",
        """fStepF (fc-eval bindings ctx f-new state kont) =
  fStepBoolCase (tDuplicateAllocB state.nextId state)
    (fs-step (cons (resource-event (ev-allocate state.nextId)) nil)""",
        "fStepFComplete",
    ),
    (
        "let_cleanup_events",
        """fLetBodyCtxF (cons binding currentOuterBindings) (cons slot currentOuterCtx)
  value state outerBindings outerCtx rest =
  fStepBoolCase
    (tAndB (fBindingsEqB currentOuterBindings outerBindings)
      (fSlotsEqB currentOuterCtx outerCtx))
    (fStepBoolCase (fCleanLegalB slot value state)
      (fs-step (fCleanEvents slot value)""",
        """fLetBodyCtxF (cons binding currentOuterBindings) (cons slot currentOuterCtx)
  value state outerBindings outerCtx rest =
  fStepBoolCase
    (tAndB (fBindingsEqB currentOuterBindings outerBindings)
      (fSlotsEqB currentOuterCtx outerCtx))
    (fStepBoolCase (fCleanLegalB slot value state)
      (fs-step nil""",
        "fStepFComplete",
    ),
    (
        "apply_callee_context",
        """        (fc-eval (cons baseBinding nil) (cons slot nil) body state
          (cons (fk-apply-return bindings ctx) rest))))""",
        """        (fc-eval (cons baseBinding bindings) (cons slot ctx) body state
          (cons (fk-apply-return bindings ctx) rest))))""",
        "fStepFComplete",
    ),
    (
        "apply_caller_restore",
        """    (fs-step (fCleanEvents slot value)
      (fc-done outerBindings caller value (fCleanFinal slot value state) rest))""",
        """    (fs-step (fCleanEvents slot value)
      (fc-done outerBindings nil value (fCleanFinal slot value state) rest))""",
        "fStepFComplete",
    ),
    (
        "if_branch_dispatch",
        """fReturnIfF bindings ctx (fv-bool b-true) state thenExpr elseExpr rest =
  fs-step nil (fc-eval bindings ctx thenExpr state rest)""",
        """fReturnIfF bindings ctx (fv-bool b-true) state thenExpr elseExpr rest =
  fs-step nil (fc-eval bindings ctx elseExpr state rest)""",
        "fStepFComplete",
    ),
    (
        "delete_state_update",
        """        (fc-done bindings (fSetAt FSlot index (fs-deleted id) ctx) fv-unit
          (record state { deleted = cons id state.deleted }) kont))""",
        """        (fc-done bindings (fSetAt FSlot index (fs-deleted id) ctx) fv-unit
          state kont))""",
        "fStepFComplete",
    ),
    (
        "step_complete_var_copy_wiring",
        """fStepFComplete (f-step-var-copy at slotValue copyable) =
  fVarCopyFComplete at copyable slotValue""",
        """fStepFComplete (f-step-var-copy at slotValue copyable) =
  fVarCopyFComplete at slotValue copyable""",
        "fStepFComplete",
    ),
    (
        "terminal_nil_cons",
        """fStepsTerminalDeterministic (f-steps-nil {config = config})
  (f-steps-cons step rest) terminal terminal' =
  elim (fStepNotTerminal step terminal) [ ]""",
        """fStepsTerminalDeterministic (f-steps-nil {config = config})
  (f-steps-cons step rest) terminal terminal' =
  (Prim.refl, Prim.refl)""",
        "fStepsTerminalDeterministic",
    ),
    (
        "eval_projection",
        "  (runEq.0, doneEq.0, doneEq.1, doneEq.2)",
        "  (runEq.0, doneEq.0, doneEq.0, doneEq.2)",
        "fEvalDeterministic",
    ),
    (
        "step_deterministic_orientation",
        "  fStepPairInj (idTrans (idSym (fStepFComplete first)) (fStepFComplete second))",
        "  fStepPairInj (idTrans (fStepFComplete first) (idSym (fStepFComplete second)))",
        "fStepDeterministic",
    ),
    (
        "cleanup_keep_output",
        """fLetCleanOutputSpec {slot = fs-owned id} flc-keep =
  (fCleanEventsKeep {id = id}, fCleanFinalKeep {id = id})""",
        """fLetCleanOutputSpec {slot = fs-owned id} flc-keep =
  (fCleanEventsDrop f-different-unit, fCleanFinalDrop f-different-unit)""",
        "fLetCleanOutputSpec",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m232-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m232-mutation", "src": "."}))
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
                print(f"M2_32_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_32_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
