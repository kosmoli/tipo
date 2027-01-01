#!/usr/bin/env python3
"""Mutation-check M2.48 F* integer multiplication."""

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
        "nat_zero_base",
        "fNatMul zero second = zero",
        "fNatMul zero second = second",
        "m248NatMulZeroLeftProbe",
    ),
    (
        "nat_recursive",
        "fNatMul (suc first) second = fNatAdd second (fNatMul first second)",
        "fNatMul (suc first) second = fNatMul first second",
        "m248MulPosPos",
    ),
    (
        "positive_negative_missing_suc",
        "fIntSubNat zero (fNatMul positive (suc negativePayload))",
        "fIntSubNat zero (fNatMul positive negativePayload)",
        "m248MulPosNeg",
    ),
    (
        "negative_positive_missing_suc",
        "fIntSubNat zero (fNatMul (suc negativePayload) positive)",
        "fIntSubNat zero (fNatMul negativePayload positive)",
        "m248MulNegPos",
    ),
    (
        "negative_negative_missing_suc",
        "fi-pos (fNatMul (suc first) (suc second))",
        "fi-pos (fNatMul first second)",
        "m248MulNegNeg",
    ),
    (
        "nat_zero_right_refl",
        "fNatMulZeroRight (suc first) = fNatMulZeroRight first",
        "fNatMulZeroRight (suc first) = Prim.refl",
        "fNatMulZeroRight",
    ),
    (
        "nat_one_left_refl",
        "fNatMulOneLeft second = fNatAddZeroRight second",
        "fNatMulOneLeft second = Prim.refl",
        "fNatMulOneLeft",
    ),
    (
        "nat_one_right_refl",
        """fNatMulOneRight (suc first) =
  fIdCong {f = suc} (fNatMulOneRight first)""",
        "fNatMulOneRight (suc first) = Prim.refl",
        "fNatMulOneRight",
    ),
    (
        "int_zero_left_refl",
        "fIntMulZeroLeft {value = fi-pos second} = Prim.refl",
        "fIntMulZeroLeft {value = fi-pos second} = fNatMulZeroLeft second",
        "fIntMulZeroLeft",
    ),
    (
        "int_zero_right_wrong_helper",
        "(fNatMulZeroRight (suc first))",
        "(fNatMulZeroRight first)",
        "fIntMulZeroRight",
    ),
    (
        "int_one_left_wrong_helper",
        "(fNatMulOneLeft (suc second))",
        "(fNatMulOneLeft second)",
        "fIntMulOneLeft",
    ),
    (
        "int_one_right_wrong_helper",
        "(fNatMulOneRight (suc first))",
        "(fNatMulOneRight first)",
        "fIntMulOneRight",
    ),
    (
        "mul_inference_bool",
        """fInfer ctx (f-mul left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-int) to-none))
      to-none)""",
        """fInfer ctx (f-mul left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-bool) to-none))
      to-none)""",
        "m248MulInfer",
    ),
    (
        "mul_entry_wrong_frame",
        """fStepF (fc-eval bindings ctx (f-mul left right) state kont) =
  fs-step nil (fc-eval bindings ctx left state (cons (fk-mul-left right) kont))""",
        """fStepF (fc-eval bindings ctx (f-mul left right) state kont) =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-mul-right (fi-pos zero)) kont))""",
        "m248MulComputed",
    ),
    (
        "mul_left_wrong_saved_value",
        """fMulLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-mul-right value) rest))""",
        """fMulLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-mul-right (suc value)) rest))""",
        "fStepFComplete",
    ),
    (
        "mul_right_wrong_result",
        """fMulRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int (fIntMul left right)) state rest)""",
        """fMulRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int left) state rest)""",
        "fStepFComplete",
    ),
    (
        "mul_equality_always_true",
        """fExprEqB (f-mul left1 right1) (f-mul left2 right2) =
  tAndB (fExprEqB left1 left2) (fExprEqB right1 right2)""",
        """fExprEqB (f-mul left1 right1) (f-mul left2 right2) = b-true""",
        "m248MulEqFalseLeft",
    ),
    (
        "left_failure_wrong_side",
        """m248BadLeftFails =
  ff-failure (ffail-mul-left-non-int ff-non-int-unit)""",
        """m248BadLeftFails =
  ff-failure (ffail-mul-right-non-int ff-non-int-unit)""",
        "m248BadLeftFails",
    ),
    (
        "recorder_done_as_limit",
        """m248MulSixDone :
  Id FRunResult (fRunF 6 m248MulInitial) (fr-done m248MulRecord)""",
        """m248MulSixDone :
  Id FRunResult (fRunF 6 m248MulInitial) (fr-limit m248MulRecord)""",
        "m248MulSixDone",
    ),
    (
        "adequacy_wrong_endpoint",
        """m248MulCurrent :
  Id FConfig (fRunCurrent m248MulRecord) m248MulFinal""",
        """m248MulCurrent :
  Id FConfig (fRunCurrent m248MulRecord) m248MulInitial""",
        "m248MulCurrent",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m248-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m248-mutation", "src": "."}))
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
                print(f"M2_48_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_48_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
