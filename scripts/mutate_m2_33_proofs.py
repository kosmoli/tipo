#!/usr/bin/env python3
"""Mutation-check M2.33 function residual typing."""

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
        "nil_live",
        """  fke-nil : {bindings : List FBinding} {ctx : List FSlot}
    {value : FValue} {state : BState} {out : FType} →
    FExecContext bindings ctx state →
    FValueLive value state →
    FValueUnalias ctx value →""",
        """  fke-nil : {bindings : List FBinding} {ctx : List FSlot}
    {value : FValue} {state : BState} {out : FType} →
    FExecContext bindings ctx state →
    FValueUnalias ctx value →""",
        "m233DeadHandleNoConfigExec",
    ),
    (
        "nil_value_type",
        """    FExecContext bindings ctx state →
    FValueLive value state →
    FValueUnalias ctx value →
    FValueHasType value out →
    FKontExec bindings ctx value state nil out""",
        """    FExecContext bindings ctx state →
    FValueLive value state →
    FValueUnalias ctx value →
    FKontExec bindings ctx value state nil out""",
        "m233WrongDoneTypeNoConfigExec",
    ),
    (
        "let_body_execution",
        """    FExecHasType (cons binding bindings) (cons slot ctx) body state
      bodyEvents (cons cleanedSlot ctx) result bodyState bodyTy →""",
        """    FHasType (cons binding bindings) body bodyTy →""",
        "fke-let",
    ),
    (
        "if_unselected_branch",
        """    FExecContext bindings ctx state →
    FHasType bindings elseExpr branchTy →
    FExecHasType bindings ctx thenExpr state events ctx' result final branchTy →""",
        """    FExecContext bindings ctx state →
    FExecHasType bindings ctx thenExpr state events ctx' result final branchTy →""",
        "fke-if-true",
    ),
    (
        "apply_arg_body_type",
        """    (baseArg : FBaseType arg) →
    FHasType (cons (fBaseBinding baseArg) nil) body res →
    FValueHasType argumentValue arg →""",
        """    (baseArg : FBaseType arg) →
    FHasType (cons fbind-unit nil) body res →
    FValueHasType argumentValue arg →""",
        "m233IllTypedApplyArgNoConfigExec",
    ),
    (
        "apply_return_cleanup",
        """    FExecContext (cons (fBaseBinding baseArg) nil) (cons slot nil) state →
    FValueLive value state →
    (clean : FExecClean slot value) →
    FKontExec outerBindings caller value (fExecCleanFinal clean state) rest out →""",
        """    FExecContext (cons (fBaseBinding baseArg) nil) (cons slot nil) state →
    FValueLive value state →
    FKontExec outerBindings caller value state rest out →""",
        "fke-apply-return",
    ),
    (
        "eval_execution_evidence",
        """    FExecContext bindings ctx state →
    FExecHasType bindings ctx expr state events ctx' value final ty →
    FKontExec bindings ctx' value final kont out →""",
        """    FExecContext bindings ctx state →
    FHasType bindings expr ty →
    FKontExec bindings ctx' value final kont out →""",
        "m233MovedVarNoConfigExec",
    ),
    (
        "let_value_context",
        """  fcx-eval input valueTyped
    (fke-let valueContext valueRun.report.live valueRun.report.unalias""",
        """  fcx-eval input valueTyped
    (fke-let input valueRun.report.live valueRun.report.unalias""",
        "fStepPreservesConfigExec",
    ),
    (
        "if_condition_context",
        """    (fke-if-true {branchTy = branchOut} (fExecRunContext condRun)
      elseTyped thenTyped kont)""",
        """    (fke-if-true {branchTy = branchOut} input
      elseTyped thenTyped kont)""",
        "fStepPreservesConfigExec",
    ),
    (
        "apply_function_context",
        """    (fke-apply-func (fExecRunContext funcRun) argumentUse argumentTyped baseArg
      (fExecHasTypeValueTyped funcTyped) bodyTyped letBinding valueSlot bodyExec clean kont)""",
        """    (fke-apply-func input argumentUse argumentTyped baseArg
      (fExecHasTypeValueTyped funcTyped) bodyTyped letBinding valueSlot bodyExec clean kont)""",
        "fStepPreservesConfigExec",
    ),
    (
        "let_body_final_state",
        """  Id FStepResult
    (fStepF (fc-done (cons binding bindings) (cons slot ctx) value state
      (cons (fk-let-body bindings ctx) kont)))
    (fs-step (fCleanEvents slot value)
      (fc-done bindings ctx value (fCleanFinal slot value state) kont))""",
        """  Id FStepResult
    (fStepF (fc-done (cons binding bindings) (cons slot ctx) value state
      (cons (fk-let-body bindings ctx) kont)))
    (fs-step (fCleanEvents slot value)
      (fc-done bindings ctx value state kont))""",
        "fStepFLetBody",
    ),
    (
        "apply_return_caller",
        """    (fs-step (fCleanEvents slot value)
      (fc-done bindings caller value (fCleanFinal slot value state) kont))""",
        """    (fs-step (fCleanEvents slot value)
      (fc-done bindings nil value (fCleanFinal slot value state) kont))""",
        "fStepFApplyReturn",
    ),
    (
        "done_initial_context",
        """fExecHasTypeDoneConfigExec typed input =
  let run = fExecHasTypeRun typed input in
  fcx-done
    (fke-nil (fExecRunContext run) run.report.live run.report.unalias""",
        """fExecHasTypeDoneConfigExec typed input =
  let run = fExecHasTypeRun typed input in
  fcx-done
    (fke-nil input run.report.live run.report.unalias""",
        "fExecHasTypeDoneConfigExec",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m233-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m233-mutation", "src": "."}))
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
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_33_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_33_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
