#!/usr/bin/env python3
"""Mutation-check M2.29 function resource safety."""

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
        "FEval bindings ctx (f-var index) state nil\n      (fSetAt FSlot index (fs-moved id) ctx) (fv-handle id) state",
        "FEval bindings ctx (f-var index) state nil\n      ctx (fv-handle id) state",
        "m229OwnedVarMove",
    ),
    (
        "handle_var_argument",
        "fArgumentUseB ft-handle (f-var index) = b-true",
        "fArgumentUseB ft-handle (f-var index) = b-false",
        "m228HandleVarArgumentInferRefl",
    ),
    (
        "duplicate_owner_linearity",
        "fDuplicateOwnedNotLinear (fcl-owned (fno-owned neq rest) linearTail) =\n  neq eq-refl",
        "fDuplicateOwnedNotLinear (fcl-owned (fno-owned neq rest) linearTail) =\n  λ (eq : NatEq zero zero). elim eq [ ]",
        "fDuplicateOwnedNotLinear",
    ),
    (
        "delete_context_consistency",
        "fcc-deleted mem-head (fCtxConsistentDeleteNotOwned rest noOwned)",
        "fcc-owned (mem-head, notMemZeroNil) no-active-loan-nil\n    (fCtxConsistentDeleteNotOwned rest noOwned)",
        "fCtxConsistentSetDeleted",
    ),
    (
        "cleanup_trace",
        "fLetCleanTraceSafe (flc-drop different live noLoan) =\n  bts-drop live.0 live.1 noLoan bts-nil",
        "fLetCleanTraceSafe (flc-drop different live noLoan) = bts-nil",
        "fLetCleanTraceSafe",
    ),
    (
        "let_trace_association",
        "trace = borrowTraceSafeAppend valueSafe.trace\n      (borrowTraceSafeAppend bodySafe.trace cleanTrace);",
        "trace = borrowTraceSafeAppend\n      (borrowTraceSafeAppend valueSafe.trace bodySafe.trace) cleanTrace;",
        "fEvalSafeFrame",
    ),
    (
        "caller_context_restore",
        "consistent = fLetCleanOuterConsistent bodySafeCaller.outerConsistent\n      bodySafeCaller.disjoint clean;",
        "consistent = bodySafeCaller.consistent;",
        "fEvalSafeFrame",
    ),
    (
        "result_unalias",
        "unalias = bodySafeCaller.outerUnalias;",
        "unalias = fvu-unit;",
        "fEvalSafeFrame",
    ),
    (
        "typed_safety_dispatch",
        "fEvalTypeSound typed matches evaluated)",
        "fvht-unit)",
        "fEvalSafe",
    ),
    (
        "copy_value_unalias",
        "fCopyableValueUnalias fcopy-function (fsv-function baseArg baseRes bodyTyped) =\n  fvu-function",
        "fCopyableValueUnalias fcopy-function (fsv-function baseArg baseRes bodyTyped) =\n  fvu-handle fno-nil",
        "fCopyableValueUnalias",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m229-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m229-mutation", "src": "."}))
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
            if source.count(old) != 1:
                raise RuntimeError(f"{name}: mutation anchor count is not one")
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
                print(f"M2_29_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_29_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
