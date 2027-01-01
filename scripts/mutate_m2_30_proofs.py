#!/usr/bin/env python3
"""Mutation-check M2.30 function executability."""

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
        "owned_var_move_restore",
        "FExecHasType bindings ctx (f-var index) state nil\n      (fSetAt FSlot index (fs-moved id) ctx) (fv-handle id) state ft-handle",
        "FExecHasType bindings ctx (f-var index) state nil\n      ctx (fv-handle id) state ft-handle",
        "m230OwnedVarMoveExec",
    ),
    (
        "delete_slot_restore",
        "FExecHasType bindings ctx (f-delete index) state\n      (cons (resource-event (ev-delete id)) nil)\n      (fSetAt FSlot index (fs-deleted id) ctx) fv-unit",
        "FExecHasType bindings ctx (f-delete index) state\n      (cons (resource-event (ev-delete id)) nil)\n      ctx fv-unit",
        "m230LetDeleteExec",
    ),
    (
        "let_body_context",
        "FExecHasType (cons binding bindings) (cons slot ctx1) body mid second",
        "FExecHasType (cons binding bindings) ctx1 body mid second",
        "fex-let",
    ),
    (
        "let_cleanup_events",
        "(append BEvent first (append BEvent second (fExecCleanEvents clean)))",
        "(append BEvent first second)",
        "m230LetDropExec",
    ),
    (
        "if_branch_context",
        "FExecHasType bindings ctx1 thenExpr mid second ctx2 result final out",
        "FExecHasType bindings ctx thenExpr mid second ctx2 result final out",
        "m230EffectfulConditionExec",
    ),
    (
        "apply_argument_context",
        "FExecHasType bindings ctx1 argument mid second ctx2 argumentValue argState arg",
        "FExecHasType bindings ctx argument mid second ctx2 argumentValue argState arg",
        "fExecHasTypeRun",
    ),
    (
        "apply_body_context",
        "FExecHasType (cons (fBaseBinding baseArg) nil) (cons slot nil) body argState",
        "FExecHasType (cons (fBaseBinding baseArg) nil) ctx2 body argState",
        "m230IdentityExec",
    ),
    (
        "apply_caller_restore",
        "      ctx2 result (fExecCleanFinal clean bodyState) res",
        "      ctx result (fExecCleanFinal clean bodyState) res",
        "m230HandleVarApplyExec",
    ),
    (
        "cleanup_drop_state",
        "fExecCleanFinal (fec-drop {id = id} different) state =\n  record state { deleted = cons id state.deleted }",
        "fExecCleanFinal (fec-drop {id = id} different) state = state",
        "m230LetDropExec",
    ),
    (
        "executes_projection",
        "fExecHasTypeExecutes typed input = (fExecHasTypeRun typed input).evaluated",
        "fExecHasTypeExecutes typed input = fe-unit",
        "fExecHasTypeExecutes",
    ),
    (
        "static_apply_argument_use",
        "  fth-apply (fExecHasTypeHasType funcTyped) (fExecHasTypeHasType argumentTyped)\n    argumentUse",
        "  fth-apply (fExecHasTypeHasType funcTyped) (fExecHasTypeHasType argumentTyped)\n    f-argument-int",
        "fExecHasTypeHasType",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m230-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m230-mutation", "src": "."}))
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
            if source.count(old) != 1:
                raise RuntimeError(f"{name}: mutation anchor count is {source.count(old)}, expected one")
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
                print(f"M2_30_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_30_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
