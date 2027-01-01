#!/usr/bin/env python3
"""Mutation-check M2.41 function fuel-indexed run recorder."""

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
        "zero_fuel_done",
        "fRunF zero config = fr-limit (fr-init config)",
        "fRunF zero config = fr-done (fr-init config)",
        "fRunFSound",
    ),
    (
        "terminal_limit",
        """fRunF (suc fuel) (fc-done bindings ctx value state nil) =
  fr-done (fr-init (fc-done bindings ctx value state nil))""",
        """fRunF (suc fuel) (fc-done bindings ctx value state nil) =
  fr-limit (fr-init (fc-done bindings ctx value state nil))""",
        "fRunFSound",
    ),
    (
        "stuck_limit",
        "fRunStepCont config fs-stuck nextStep = fr-stuck (fr-init config)",
        "fRunStepCont config fs-stuck nextStep = fr-limit (fr-init config)",
        "fRunFSound",
    ),
    (
        "prepend_drop_prefix",
        "fRunPrepend before events mid (fr-done rest) = fr-done (fr-cons before events mid rest)",
        "fRunPrepend before events mid (fr-done rest) = fr-done rest",
        "fRunPrependRel",
    ),
    (
        "prepend_wrong_constructor",
        "fRunPrepend before events mid (fr-done rest) = fr-done (fr-cons before events mid rest)",
        "fRunPrepend before events mid (fr-done rest) = fr-limit (fr-cons before events mid rest)",
        "fRunPrependRel",
    ),
    (
        "count_off_by_one",
        "fRunCount (fr-cons before events mid rest) = suc (fRunCount rest)",
        "fRunCount (fr-cons before events mid rest) = zero",
        "fRunPrependRel",
    ),
    (
        "events_reverse",
        "fRunEvents (fr-cons before events mid rest) = append BEvent events (fRunEvents rest)",
        "fRunEvents (fr-cons before events mid rest) = append BEvent (fRunEvents rest) events",
        "fComputedRecordedStepsToSteps",
    ),
    (
        "step_events_drop",
        "fRunStepEvents (fr-cons before events mid rest) = cons events (fRunStepEvents rest)",
        "fRunStepEvents (fr-cons before events mid rest) = fRunStepEvents rest",
        "m241LetDropStepEvents",
    ),
    (
        "configs_drop",
        "fRunConfigs (fr-cons before events mid rest) = cons before (fRunConfigs rest)",
        "fRunConfigs (fr-cons before events mid rest) = fRunConfigs rest",
        "m241LetDropConfigs",
    ),
    (
        "current_drop_tail",
        "fRunCurrent (fr-cons before events mid rest) = fRunCurrent rest",
        "fRunCurrent (fr-cons before events mid rest) = mid",
        "fRunCurrentRecorded",
    ),
    (
        "sound_zero_wrong",
        """fRunFSound {fuel = zero} h =
  fRunFRelRespect h (frf-limit fcrs-nil Prim.refl)""",
        """fRunFSound {fuel = zero} h =
  fRunFRelRespect h (frf-done fcrs-nil f-terminal-done below-zero)""",
        "fRunFSound",
    ),
    (
        "sound_terminal_wrong",
        """fRunFSound {fuel = suc fuel} {config = fc-done bindings ctx value state nil} h =
  fRunFRelRespect h (frf-done fcrs-nil f-terminal-done below-zero)""",
        """fRunFSound {fuel = suc fuel} {config = fc-done bindings ctx value state nil} h =
  fRunFRelRespect h (frf-limit fcrs-nil Prim.refl)""",
        "fRunFSound",
    ),
    (
        "stuck_dispatch_limit",
        """fRunFComplete (frf-stuck recorded below notTerminal fails) =
  fRunFComputedStuck recorded below notTerminal fails""",
        """fRunFComplete (frf-stuck recorded below notTerminal fails) =
  fRunFComputedLimit recorded below""",
        "fRunFComplete",
    ),
    (
        "limit_count_refl",
        "fRunFLimitCount limit = fRunFLimitCountEq (fRunFSound limit)",
        "fRunFLimitCount limit = Prim.refl",
        "fRunFLimitCount",
    ),
    (
        "boundary_count_off_by_one",
        "fIfKontRunCount (suc n) = fSucRespect (fSucRespect (fIfKontRunCount n))",
        "fIfKontRunCount (suc n) = fSucRespect (fIfKontRunCount n)",
        "fIfKontRunCount",
    ),
    (
        "boundary_done_wrong_fuel",
        """m241If1024Done :
  Id FRunResult (fRunF m241Fuel1024 (m241IfEval m241N511))
    (fr-done (fIfKontRun m241N511))""",
        """m241If1024Done :
  Id FRunResult (fRunF m241Fuel1023 (m241IfEval m241N511))
    (fr-done (fIfKontRun m241N511))""",
        "m241If1024Done",
    ),
    (
        "limit_terminal_premise",
        """  FComputedRecordedSteps config final run →
  Id Nat (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-limit run)""",
        """  FComputedRecordedSteps config final run →
  (FTerminal final → ⊥) →
  Id Nat (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-limit run)""",
        "fRunFComputedLimit",
    ),
    (
        "done_exact_count",
        """  FComputedRecordedSteps config final run →
  FTerminal final → Below (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-done run)""",
        """  FComputedRecordedSteps config final run →
  FTerminal final → Id Nat (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-done run)""",
        "fRunFCompleteRecorded",
    ),
    (
        "stuck_exact_count",
        """  FComputedRecordedSteps config bad run →
  Below (fRunCount run) fuel →
  (FTerminal bad → ⊥) → FStepFails bad →""",
        """  FComputedRecordedSteps config bad run →
  Id Nat (fRunCount run) fuel →
  (FTerminal bad → ⊥) → FStepFails bad →""",
        "fRunFComputedStuck",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m241-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m241-mutation", "src": "."}))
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
                print(f"M2_41_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_41_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
