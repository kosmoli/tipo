#!/usr/bin/env python3
"""Mutation-check M2.36 function static preservation."""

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
        "cleanup_flag",
        "fStepCleanupB (f-step-let-body clean) = b-true",
        "fStepCleanupB (f-step-let-body clean) = b-false",
        "fStepPreservesConfigHasType",
    ),
    (
        "unit_value",
        """fStepPreservesConfigHasType f-step-unit (fch-eval-nil fth-unit matches) noncleanup =
  fch-done (fcs-nil matches fvht-unit)""",
        """fStepPreservesConfigHasType f-step-unit (fch-eval-nil fth-unit matches) noncleanup =
  fch-done (fcs-nil matches fvht-int)""",
        "fStepPreservesConfigHasType",
    ),
    (
        "var_copy_value",
        """    (fBindingTypeRespect (idSym (fAtUnique at atBinding)))
    (fSlotValueHasType slotValue) in
  fch-done (fcs-nil matches valueTyped)""",
        """    (fBindingTypeRespect (idSym (fAtUnique at atBinding)))
    fvht-unit in
  fch-done (fcs-nil matches valueTyped)""",
        "fStepPreservesConfigHasType",
    ),
    (
        "var_move_context",
        """    (fSlotValueHasType (fsv-handle {id = id})) in
  fch-done (fcs-nil (fCtxMatchesSetMoved matches atSlot) valueTyped)""",
        """    (fSlotValueHasType (fsv-handle {id = id})) in
  fch-done (fcs-nil matches valueTyped)""",
        "fStepPreservesConfigHasType",
    ),
    (
        "let_value_saved_context",
        "  fch-eval-kont bodyTyped' bodyContext (fcts-let-body matches tail)",
        "  fch-eval-kont bodyTyped' bodyContext (fcts-let-body bodyContext tail)",
        "fStepPreservesConfigHasType",
    ),
    (
        "if_true_branch",
        """fStepPreservesConfigHasType f-step-if-true
  (fch-done (fcs-if matches conditionTyped thenTyped elseTyped tail)) noncleanup =
  fch-eval-kont thenTyped matches tail""",
        """fStepPreservesConfigHasType f-step-if-true
  (fch-done (fcs-if matches conditionTyped thenTyped elseTyped tail)) noncleanup =
  fch-eval-kont elseTyped matches tail""",
        "fStepPreservesConfigHasType",
    ),
    (
        "apply_func_body",
        "  let canonical = fch-eval-kont argumentTyped matches (fcts-apply-arg baseArg bodyTyped tail) in",
        "  let canonical = fch-eval-kont argumentTyped matches (fcts-apply-arg baseArg fth-unit tail) in",
        "fStepPreservesConfigHasType",
    ),
    (
        "apply_arg_context",
        "  fch-eval-kont bodyTyped' calleeContext (fcts-apply-return matches tail)",
        "  fch-eval-kont bodyTyped' matches (fcts-apply-return matches tail)",
        "fStepPreservesConfigHasType",
    ),
    (
        "exec_run_projection",
        """fStepsPreserveConfigExecHasType typed steps =
  fConfigExecHasType (fStepsPreserveConfigExec typed steps)""",
        """fStepsPreserveConfigExecHasType typed steps =
  fConfigExecHasType typed""",
        "fStepsPreserveConfigExecHasType",
    ),
    (
        "type_to_value_function_eq",
        """  fcs-apply-func matches argumentTyped argumentUse valueTyped inverted.function-value-eq
    inverted.function-base-arg inverted.function-body-typed tail""",
        """  fcs-apply-func matches argumentTyped argumentUse valueTyped Prim.refl
    inverted.function-base-arg inverted.function-body-typed tail""",
        "fContTypeStackHasValueStack",
    ),
    (
        "eval_kont_matches",
        """    FHasType bindings expr ty → FCtxMatches bindings ctx →
    FContTypeStackHasType bindings kont ty out →""",
        """    FHasType bindings expr ty →
    FContTypeStackHasType bindings kont ty out →""",
        "fKontExecEvalConfigHasType",
    ),
    (
        "function_value_equality",
        """    (functionTyped : FValueHasType functionValue (ft-arrow arg res)) →
    (functionValueEq : Id FValue functionValue (fv-function arg res body)) →
    (baseArg : FBaseType arg) →""",
        """    (functionTyped : FValueHasType functionValue (ft-arrow arg res)) →
    (baseArg : FBaseType arg) →""",
        "fKontExecContStackHasType",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m236-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m236-mutation", "src": "."}))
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
                print(f"M2_36_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_36_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
