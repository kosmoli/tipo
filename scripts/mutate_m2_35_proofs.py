#!/usr/bin/env python3
"""Mutation-check M2.35 function static residual typing."""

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
        "nil_value_type",
        """    FCtxMatches bindings ctx → FValueHasType value out →
    FContStackHasType bindings ctx value nil out""",
        """    FCtxMatches bindings ctx →
    FContStackHasType bindings ctx value nil out""",
        "m235WrongDoneTypeNoStatic",
    ),
    (
        "let_body_type",
        """    FCtxMatches bindings ctx → FValueHasType value ty →
    FLetBinding ty binding → FHasType (cons binding bindings) body bodyTy →
    FContTypeStackHasType bindings rest bodyTy out →""",
        """    FCtxMatches bindings ctx → FValueHasType value ty →
    FLetBinding ty binding → FHasType bindings body bodyTy →
    FContTypeStackHasType bindings rest bodyTy out →""",
        "fContStackHasTypeTypeStack",
    ),
    (
        "let_body_restore",
        """    FCtxMatches (cons binding outerBindings) ctx → FValueHasType value input →
    FCtxMatches outerBindings outerCtx →
    FContTypeStackHasType outerBindings rest input out →
    FContStackHasType (cons binding outerBindings) ctx value""",
        """    FCtxMatches (cons binding outerBindings) ctx → FValueHasType value input →
    FCtxMatches (cons binding outerBindings) ctx →
    FContTypeStackHasType (cons binding outerBindings) rest input out →
    FContStackHasType (cons binding outerBindings) ctx value""",
        "m235LetBodyRestoresOuter",
    ),
    (
        "if_unselected_branch",
        """    FCtxMatches bindings ctx → FValueHasType condition ft-bool →
    FHasType bindings thenExpr branchTy → FHasType bindings elseExpr branchTy →
    FContTypeStackHasType bindings rest branchTy out →""",
        """    FCtxMatches bindings ctx → FValueHasType condition ft-bool →
    FHasType bindings thenExpr branchTy →
    FContTypeStackHasType bindings rest branchTy out →""",
        "m235IfUnselectedNoStatic",
    ),
    (
        "apply_arg_body_context",
        """    FCtxMatches bindings ctx → FValueHasType argumentValue arg →
    (baseArg : FBaseType arg) → FHasType (cons (fBaseBinding baseArg) nil) body res →""",
        """    FCtxMatches bindings ctx → FValueHasType argumentValue arg →
    (baseArg : FBaseType arg) → FHasType nil body res →""",
        "m235IllTypedApplyArgNoStatic",
    ),
    (
        "apply_return_restore",
        """    FCtxMatches (cons (fBaseBinding baseArg) nil) ctx → FValueHasType value input →
    FCtxMatches outerBindings caller →
    FContTypeStackHasType outerBindings rest input out →
    FContStackHasType (cons (fBaseBinding baseArg) nil) ctx value""",
        """    FCtxMatches (cons (fBaseBinding baseArg) nil) ctx → FValueHasType value input →
    FCtxMatches (cons (fBaseBinding baseArg) nil) ctx →
    FContTypeStackHasType (cons (fBaseBinding baseArg) nil) rest input out →
    FContStackHasType (cons (fBaseBinding baseArg) nil) ctx value""",
        "m235ApplyReturnRestoresOuter",
    ),
    (
        "eval_expression_type",
        """    FHasType bindings expr ty → FCtxMatches bindings ctx →
    FConfigHasType (fc-eval bindings ctx expr state nil) ty""",
        """    FCtxMatches bindings ctx →
    FConfigHasType (fc-eval bindings ctx expr state nil) ty""",
        "m235WrongEvalTypeNoStatic",
    ),
    (
        "eval_kont_result_context",
        """    FHasType bindings expr ty → FCtxMatches bindings ctx →
    FContTypeStackHasType bindings kont ty out →""",
        """    FHasType bindings expr ty →
    FContTypeStackHasType bindings kont ty out →""",
        "fKontExecEvalConfigHasType",
    ),
    (
        "projection_if_swap",
        """fKontExecContStackHasType (fke-if-true input elseTyped thenTyped tail) =
  fcs-if input.matches fvht-bool (fExecHasTypeHasType thenTyped) elseTyped""",
        """fKontExecContStackHasType (fke-if-true input elseTyped thenTyped tail) =
  fcs-if input.matches fvht-bool elseTyped (fExecHasTypeHasType thenTyped)""",
        "fKontExecContStackHasType",
    ),
    (
        "projection_apply_body",
        """  fcs-apply-func input.matches (fExecHasTypeHasType argumentTyped) argumentUse
    functionTyped Prim.refl baseArg bodyTyped""",
        """  fcs-apply-func input.matches (fExecHasTypeHasType argumentTyped) argumentUse
    functionTyped Prim.refl baseArg fth-unit""",
        "fKontExecContStackHasType",
    ),
    (
        "config_done_dispatch",
        "fConfigExecHasType (fcx-done kont) = fch-done (fKontExecContStackHasType kont)",
        "fConfigExecHasType (fcx-done kont) = fch-done (fcs-nil fcm-nil fvht-unit)",
        "fConfigExecHasType",
    ),
    (
        "moved_static_context",
        "  fch-eval-nil (fth-var t-at-zero f-readable-owned) (fcm-moved fcm-nil)",
        "  fch-eval-nil (fth-var t-at-zero f-readable-owned) (fcm-owned fcm-nil)",
        "m235MovedVarStatic",
    ),
    (
        "dead_static_value",
        "m235DeadHandleStatic = fch-done (fcs-nil fcm-nil fvht-handle)",
        "m235DeadHandleStatic = fch-done (fcs-nil fcm-nil fvht-unit)",
        "m235DeadHandleStatic",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m235-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m235-mutation", "src": "."}))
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
                print(f"M2_35_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_35_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
