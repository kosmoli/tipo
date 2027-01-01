#!/usr/bin/env python3
"""Mutation-check M2.47 F* integer subtraction."""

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
        "signed_zero_base",
        "fIntSubNat zero zero = fi-pos zero",
        "fIntSubNat zero zero = fi-negsuc zero",
        "m247SubZeroZero",
    ),
    (
        "signed_zero_suc",
        "fIntSubNat zero (suc second) = fi-negsuc second",
        "fIntSubNat zero (suc second) = fi-pos zero",
        "m247SubZeroLeftPos",
    ),
    (
        "signed_suc_zero",
        "fIntSubNat (suc first) zero = fi-pos (suc first)",
        "fIntSubNat (suc first) zero = fi-pos first",
        "m247IntSubNatZeroRightProbe",
    ),
    (
        "signed_recursive",
        """fIntSubNat (suc first) (suc second) = fIntSubNat first second""",
        """fIntSubNat (suc first) (suc second) = fi-pos zero""",
        "m247SubPosPos",
    ),
    (
        "positive_negative_missing_suc",
        """fIntSub (fi-pos positive) (fi-negsuc negativePayload) =
  fi-pos (suc (fNatAdd positive negativePayload))""",
        """fIntSub (fi-pos positive) (fi-negsuc negativePayload) =
  fi-pos (fNatAdd positive negativePayload)""",
        "m247SubPosNegSigned",
    ),
    (
        "negative_positive_wrong_payload",
        """fIntSub (fi-negsuc negativePayload) (fi-pos positive) =
  fi-negsuc (fNatAdd negativePayload positive)""",
        """fIntSub (fi-negsuc negativePayload) (fi-pos positive) =
  fi-negsuc (suc (fNatAdd negativePayload positive))""",
        "m247SubNegPos",
    ),
    (
        "negative_negative_wrong_order",
        """fIntSub (fi-negsuc first) (fi-negsuc second) = fIntSubNat second first""",
        """fIntSub (fi-negsuc first) (fi-negsuc second) = fIntSubNat first second""",
        "m247SubNegNeg",
    ),
    (
        "sub_inference_bool",
        """fInfer ctx (f-sub left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-int) to-none))
      to-none)""",
        """fInfer ctx (f-sub left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-bool) to-none))
      to-none)""",
        "m247SubInfer",
    ),
    (
        "sub_entry_wrong_frame",
        """fStepF (fc-eval bindings ctx (f-sub left right) state kont) =
  fs-step nil (fc-eval bindings ctx left state (cons (fk-sub-left right) kont))""",
        """fStepF (fc-eval bindings ctx (f-sub left right) state kont) =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-sub-right (fi-pos zero)) kont))""",
        "m247SubComputed",
    ),
    (
        "sub_left_wrong_saved_value",
        """fSubLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-sub-right value) rest))""",
        """fSubLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-sub-right (suc value)) rest))""",
        "fStepFComplete",
    ),
    (
        "sub_right_wrong_result",
        """fSubRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int (fIntSub left right)) state rest)""",
        """fSubRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int left) state rest)""",
        "fStepFComplete",
    ),
    (
        "sub_equality_always_true",
        """fExprEqB (f-sub left1 right1) (f-sub left2 right2) =
  tAndB (fExprEqB left1 left2) (fExprEqB right1 right2)""",
        """fExprEqB (f-sub left1 right1) (f-sub left2 right2) = b-true""",
        "m247SubEqFalseLeft",
    ),
    (
        "left_failure_wrong_side",
        """m247BadLeftFails =
  ff-failure (ffail-sub-left-non-int ff-non-int-unit)""",
        """m247BadLeftFails =
  ff-failure (ffail-sub-right-non-int ff-non-int-unit)""",
        "m247BadLeftFails",
    ),
    (
        "recorder_done_as_limit",
        """m247SubSixDone :
  Id FRunResult (fRunF 6 m247SubInitial) (fr-done m247SubRecord)""",
        """m247SubSixDone :
  Id FRunResult (fRunF 6 m247SubInitial) (fr-limit m247SubRecord)""",
        "m247SubSixDone",
    ),
    (
        "adequacy_wrong_endpoint",
        """m247SubCurrent :
  Id FConfig (fRunCurrent m247SubRecord) m247SubFinal""",
        """m247SubCurrent :
  Id FConfig (fRunCurrent m247SubRecord) m247SubInitial""",
        "m247SubCurrent",
    ),
    (
        "zero_right_refl",
        """fIntSubZeroRight {value = fi-pos value} = fIntSubNatZeroRight value""",
        """fIntSubZeroRight {value = fi-pos value} = Prim.refl""",
        "fIntSubZeroRight",
    ),
    (
        "self_refl",
        """fIntSubNatSelf (suc value) = fIntSubNatSelf value""",
        """fIntSubNatSelf (suc value) = Prim.refl""",
        "fIntSubNatSelf",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m247-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m247-mutation", "src": "."}))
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
                        "ExpectedDataType",
                        "CannotInfer",
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_47_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_47_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
