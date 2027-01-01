#!/usr/bin/env python3
"""Mutation-check M2.45 F* signed integer literals."""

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
        "negative_zero_alias",
        "m245NegOne = fi-negsuc zero",
        "m245NegOne = fi-pos zero",
        "m245ExprCrossSign",
    ),
    (
        "cross_sign_equality_true",
        "fIntEqB first second = b-false",
        "fIntEqB first second = b-true",
        "fIntEqBTrueId",
    ),
    (
        "negative_equality_always_true",
        "fIntEqB (fi-negsuc first) (fi-negsuc second) = tNatEqB first second",
        "fIntEqB (fi-negsuc first) (fi-negsuc second) = b-true",
        "fIntEqBTrueId",
    ),
    (
        "negative_inference_bool",
        "fInfer ctx (f-int value) = to-some ft-int",
        "fInfer ctx (f-int value) = to-some ft-bool",
        "m245NegInfer",
    ),
    (
        "negative_step_stuck",
        """fStepF (fc-eval bindings ctx (f-int value) state kont) =
  fs-step nil (fc-done bindings ctx (fv-int value) state kont)""",
        """fStepF (fc-eval bindings ctx (f-int value) state kont) = fs-stuck""",
        "m245NegComputed",
    ),
    (
        "negative_eval_unit",
        "FEval bindings ctx (f-int value) state nil ctx (fv-int value) state",
        "FEval bindings ctx (f-int value) state nil ctx fv-unit state",
        "FEval",
    ),
    (
        "if_failure_wrong_variant",
        "m245NegIfFails = ff-failure (ffail-if-non-bool ff-non-bool-int)",
        "m245NegIfFails = ff-failure (ffail-if-non-bool ff-non-function-int)",
        "m245NegIfFails",
    ),
    (
        "move_failure_wrong_variant",
        "m245NegMoveFails = ff-failure (ffail-move-not-owned f-at-zero ff-not-owned-int)",
        "m245NegMoveFails = ff-failure (ffail-move-not-owned f-at-zero ff-not-owned-unit)",
        "m245NegMoveFails",
    ),
    (
        "recorder_done_as_limit",
        """m245NegTwoDone :
  Id FRunResult (fRunF (suc (suc zero)) m245NegInitial) (fr-done m245NegRecord)""",
        """m245NegTwoDone :
  Id FRunResult (fRunF (suc (suc zero)) m245NegInitial) (fr-limit m245NegRecord)""",
        "m245NegTwoDone",
    ),
    (
        "stuck_prefix_truncated",
        """m245StuckFourStuck :
  Id FRunResult (fRunF (suc (suc (suc (suc zero)))) m245StuckInitial)
    (fr-stuck m245StuckRecord)""",
        """m245StuckFourStuck :
  Id FRunResult (fRunF (suc (suc (suc (suc zero)))) m245StuckInitial)
    (fr-stuck (fr-init m245StuckBody))""",
        "m245StuckFourStuck",
    ),
    (
        "adequacy_wrong_endpoint",
        """m245NegCurrent :
  Id FConfig (fRunCurrent m245NegRecord) m245NegFinal""",
        """m245NegCurrent :
  Id FConfig (fRunCurrent m245NegRecord) m245NegInitial""",
        "m245NegCurrent",
    ),
    (
        "negative_no_failure_refl",
        """m245NegNoFailure failure =
  m245NegNotStuck (fStepFStuckComplete (ff-failure failure))""",
        """m245NegNoFailure failure = Prim.refl""",
        "m245NegNoFailure",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m245-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m245-mutation", "src": "."}))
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
                        "ExpectedDataType",
                        "CannotInfer",
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_45_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_45_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
