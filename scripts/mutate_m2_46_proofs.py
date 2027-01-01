#!/usr/bin/env python3
"""Mutation-check M2.46 F* integer addition."""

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
        "nat_add_zero",
        "fNatAdd zero second = second",
        "fNatAdd zero second = zero",
        "fNatAddSucRight",
    ),
    (
        "nat_add_step",
        "fNatAdd (suc first) second = suc (fNatAdd first second)",
        "fNatAdd (suc first) second = fNatAdd first second",
        "fNatAddZeroRight",
    ),
    (
        "mixed_zero_base",
        "fIntAddPosNeg zero negativePayload = fi-negsuc negativePayload",
        "fIntAddPosNeg zero negativePayload = fi-pos zero",
        "m246AddZeroLeftNeg",
    ),
    (
        "mixed_suc_zero",
        "fIntAddPosNeg (suc positive) zero = fi-pos positive",
        "fIntAddPosNeg (suc positive) zero = fi-pos (suc positive)",
        "m246AddMixedPos",
    ),
    (
        "mixed_recursive",
        """fIntAddPosNeg (suc positive) (suc negativePayload) =
  fIntAddPosNeg positive negativePayload""",
        """fIntAddPosNeg (suc positive) (suc negativePayload) = fi-pos zero""",
        "m246AddMixedNeg",
    ),
    (
        "negative_sum_missing_suc",
        """fIntAdd (fi-negsuc first) (fi-negsuc second) =
  fi-negsuc (suc (fNatAdd first second))""",
        """fIntAdd (fi-negsuc first) (fi-negsuc second) =
  fi-negsuc (fNatAdd first second)""",
        "m246AddNegNeg",
    ),
    (
        "add_inference_bool",
        """fInfer ctx (f-add left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-int) to-none))
      to-none)""",
        """fInfer ctx (f-add left right) =
  tOptionBind (fInfer ctx left)
    (λ leftType. tBBoolElim (fTypeEqB leftType ft-int)
      (tOptionBind (fInfer ctx right)
        (λ rightType. tBBoolElim (fTypeEqB rightType ft-int)
          (to-some ft-bool) to-none))
      to-none)""",
        "m246AddInfer",
    ),
    (
        "add_entry_wrong_frame",
        """fStepF (fc-eval bindings ctx (f-add left right) state kont) =
  fs-step nil (fc-eval bindings ctx left state (cons (fk-add-left right) kont))""",
        """fStepF (fc-eval bindings ctx (f-add left right) state kont) =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-add-right (fi-pos zero)) kont))""",
        "m246AddComputed",
    ),
    (
        "add_left_wrong_saved_value",
        """fAddLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-add-right value) rest))""",
        """fAddLeftF bindings ctx (fv-int value) state right rest =
  fs-step nil (fc-eval bindings ctx right state (cons (fk-add-right (suc value)) rest))""",
        "fStepFComplete",
    ),
    (
        "add_right_wrong_sum",
        """fAddRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int (fIntAdd left right)) state rest)""",
        """fAddRightF bindings ctx (fv-int right) state left rest =
  fs-step nil (fc-done bindings ctx (fv-int left) state rest)""",
        "fStepFComplete",
    ),
    (
        "left_failure_wrong_side",
        "m246BadLeftFails =\n  ff-failure (ffail-add-left-non-int ff-non-int-unit)",
        "m246BadLeftFails =\n  ff-failure (ffail-add-right-non-int ff-non-int-unit)",
        "m246BadLeftFails",
    ),
    (
        "recorder_done_as_limit",
        """m246AddSixDone :
  Id FRunResult (fRunF 6 m246AddInitial) (fr-done m246AddRecord)""",
        """m246AddSixDone :
  Id FRunResult (fRunF 6 m246AddInitial) (fr-limit m246AddRecord)""",
        "m246AddSixDone",
    ),
    (
        "adequacy_wrong_endpoint",
        """m246AddCurrent :
  Id FConfig (fRunCurrent m246AddRecord) m246AddFinal""",
        """m246AddCurrent :
  Id FConfig (fRunCurrent m246AddRecord) m246AddInitial""",
        "m246AddCurrent",
    ),
    (
        "commutativity_refl",
        """fIntAddComm {first = fi-pos first} {second = fi-pos second} =
  fIdCong {f = fi-pos} (fNatAddComm {first = first} {second = second})""",
        """fIntAddComm {first = fi-pos first} {second = fi-pos second} = Prim.refl""",
        "fIntAddComm",
    ),
    (
        "zero_right_refl",
        """fIntAddZeroRight {value = fi-pos value} =
  fIdCong {f = fi-pos} (fNatAddZeroRight value)""",
        """fIntAddZeroRight {value = fi-pos value} = Prim.refl""",
        "fIntAddZeroRight",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m246-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m246-mutation", "src": "."}))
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
                print(f"M2_46_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_46_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
