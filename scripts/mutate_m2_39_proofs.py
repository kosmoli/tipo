#!/usr/bin/env python3
"""Mutation-check M2.39 function raw-step soundness."""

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
        "function_slot_guard",
        """fFunctionSlotF arg res body =
  tOptionBind (fInfer nil (f-lambda arg res body))
    (λ found. tBBoolElim (fTypeEqB found (ft-arrow arg res))
      (to-some (fs-function arg res body)) to-none)""",
        """fFunctionSlotF arg res body = to-some (fs-function arg res body)""",
        "fFunctionSlotFComplete",
    ),
    (
        "function_let_arrow_guard",
        """    (tAndB (fTypeEqB arg arg2) (fTypeEqB res res2))""",
        """    (tAndB b-true (fTypeEqB res res2))""",
        "fValueSlotFComplete",
    ),
    (
        "function_let_body_guard",
        """    (tOptionBind (fFunctionSlotF arg res body) (λ slot. to-some slot))""",
        """    (to-some (fs-function arg res body))""",
        "fValueSlotFComplete",
    ),
    (
        "let_body_tail_guard",
        """    (tAndB (fBindingsEqB currentOuterBindings outerBindings)
      (fSlotsEqB currentOuterCtx outerCtx))""",
        """    b-true""",
        "fLetBodyCtxFComplete",
    ),
    (
        "apply_return_context_guard",
        """fApplyReturnCtxF (cons fbind-unit nil) (cons slot nil)
  value state outerBindings caller rest =
  fApplyReturnSlotF slot value state outerBindings caller rest""",
        """fApplyReturnCtxF (cons fbind-unit nil) ctx
  value state outerBindings caller rest =
  fApplyReturnSlotF fs-unit value state outerBindings caller rest""",
        "fApplyReturnCtxFStepSound",
    ),
    (
        "raw_function_copy_branch",
        """      (fsv-function functionParts.0 functionParts.1 functionParts.2.0)
      fcopy-function) aligned computed""",
        """      (fsv-function functionParts.0 functionParts.1 functionParts.2.0)
      fcopy-int) aligned computed""",
        "fVarSlotFStepSound",
    ),
    (
        "raw_let_body_source_transport",
        """          fStepRespect output.0 (idTrans outerNextEq output.1)
            (fStepInputRespect sourceEq (f-step-let-body clean)))""",
        """          fStepRespect output.0 (idTrans outerNextEq output.1)
            (f-step-let-body clean))""",
        "fLetBodyCtxFStepSound",
    ),
    (
        "raw_apply_return_base",
        """        (f-step-apply-return {arg = ft-int} {res = ft-int} {body = f-unit} {binding = fbind-unit}
          {baseArg = fb-int} clean))""",
        """        (f-step-apply-return {arg = ft-int} {res = ft-int} {body = f-unit} {binding = fbind-unit}
          {baseArg = fb-bool} clean))""",
        "fApplyReturnCtxFStepSound",
    ),
    (
        "computed_run_induction",
        """fComputedStepsToSteps (fcsteps-cons computed rest) =
  f-steps-cons (fStepFSound computed) (fComputedStepsToSteps rest)""",
        """fComputedStepsToSteps (fcsteps-cons computed rest) = f-steps-nil""",
        "fComputedStepsToSteps",
    ),
    (
        "typed_compatibility",
        """fStepFSoundExec computed (fcx-eval input fex-unit kont) =
  fStepFCanonicalSound f-step-unit computed""",
        """fStepFSoundExec computed (fcx-eval input fex-unit kont) =
  fStepFCanonicalSound f-step-bool computed""",
        "fStepFSoundExec",
    ),
    (
        "raw_counterexample_stuck",
        """m239BadFunctionCopyStuck :
  Id FStepResult (fStepF m238BadFunctionCopyConfig) fs-stuck""",
        """m239BadFunctionCopyStuck :
  Id FStepResult (fStepF m238BadFunctionCopyConfig)
    (fs-step nil (fc-done nil (cons (fs-function ft-int ft-int f-unit) nil)
      (fv-function ft-int ft-int f-unit) bInitial nil))""",
        "m239BadFunctionCopyStuck",
    ),
    (
        "lambda_over_repair",
        """fStepF (fc-eval bindings ctx (f-lambda arg res body) state kont) =
  fs-step nil (fc-done bindings ctx (fv-function arg res body) state kont)""",
        """fStepF (fc-eval bindings ctx (f-lambda arg res body) state kont) = fs-stuck""",
        "fStepFComplete",
    ),
    (
        "function_value_soundness",
        """          let slotEq = idTrans (idSym functionParts.2.1) (toSomeInj nextEq) in""",
        """          let slotEq = idSym functionParts.2.1 in""",
        "fValueSlotFSound",
    ),
    (
        "cleanup_keep_soundness",
        """fCleanLegalBSound {slot = fs-owned id} {value = fv-handle other} {state = state} h =
  fBoolCaseTrueInvElim h
    (λ sameEq sameValueEq.
      fCleanKeepRespect (tNatEqBTrueId sameEq))""",
        """fCleanLegalBSound {slot = fs-owned id} {value = fv-handle other} {state = state} h =
  fBoolCaseTrueInvElim h
    (λ sameEq sameValueEq.
      fCleanKeepRespect Prim.refl)""",
        "fCleanLegalBSound",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m239-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m239-mutation", "src": "."}))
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
                print(f"M2_39_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_39_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
