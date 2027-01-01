#!/usr/bin/env python3
"""Mutation-check M2.42 function run-recorder adequacy."""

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
        "endpoint_reverse",
        "fIdSubst {P = λ final. FSteps config events final} endpointEq steps",
        "fIdSubst {P = λ final. FSteps config events final} (idSym endpointEq) steps",
        "fStepsEndRespect",
    ),
    (
        "endpoint_respect_wrong_events",
        "fIdSubst {P = λ final. FSteps config events final} endpointEq steps",
        "fIdSubst {P = λ final. FSteps config nil final} endpointEq steps",
        "fStepsEndRespect",
    ),
    (
        "done_steps_nil",
        "(fStepsEndRespect currentEq (fRunFDoneSteps done))",
        "(fStepsEndRespect currentEq f-steps-nil)",
        "fConfigExecRunFDoneEval",
    ),
    (
        "limit_steps_as_done",
        "(fStepsEndRespect currentEq (fRunFDoneSteps done))",
        "(fStepsEndRespect currentEq (fRunFLimitSteps done))",
        "fConfigExecRunFDoneEval",
    ),
    (
        "endpoint_direction_reversed",
        "(fStepsEndRespect currentEq (fRunFDoneSteps done))",
        "(fStepsEndRespect (idSym currentEq) (fRunFDoneSteps done))",
        "fConfigExecRunFDoneEval",
    ),
    (
        "typing_premise_removed",
        """  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  Id FRunResult (fRunF fuel (fc-eval bindings ctx expr state nil))
    (fr-done run) →""",
        """  Id FRunResult (fRunF fuel (fc-eval bindings ctx expr state nil))
    (fr-done run) →""",
        "fConfigExecRunFDoneEval",
    ),
    (
        "relational_wrapper_uses_sound",
        "fConfigExecRunFDoneEval typed (fRunFComplete rel) currentEq",
        "fConfigExecRunFDoneEval typed (fRunFSound rel) currentEq",
        "fConfigExecRunFDoneRelEval",
    ),
    (
        "unit_wrong_fuel",
        "fConfigExecRunFDoneEval m233UnitConfigExec m241UnitTwoDone m242UnitCurrent",
        "fConfigExecRunFDoneEval m233UnitConfigExec m241UnitOneLimit m242UnitCurrent",
        "m242UnitDoneEval",
    ),
    (
        "let_drop_wrong_fuel",
        "fConfigExecRunFDoneEval m233LetDropConfigExec m241LetDropSixDone m242LetDropCurrent",
        "fConfigExecRunFDoneEval m233LetDropConfigExec m241LetDropFiveLimit m242LetDropCurrent",
        "m242LetDropDoneEval",
    ),
    (
        "unit_current_wrong_value",
        """m242UnitCurrent :
  Id FConfig (fRunCurrent m241UnitRecord) m241UnitFinal""",
        """m242UnitCurrent :
  Id FConfig (fRunCurrent m241UnitRecord) (fc-done nil nil (fv-int (fi-pos 42)) bInitial nil)""",
        "m242UnitCurrent",
    ),
    (
        "wrong_endpoint_negative_refl",
        """m242UnitWrongEndpoint endpointEq =
  elim (fIdCong {f = fConfigValue} endpointEq) [ ]""",
        """m242UnitWrongEndpoint endpointEq = Prim.refl""",
        "m242UnitWrongEndpoint",
    ),
    (
        "limit_negative_refl",
        "m242UnitLimitNotDone doneEq = elim doneEq [ ]",
        "m242UnitLimitNotDone doneEq = Prim.refl",
        "m242UnitLimitNotDone",
    ),
    (
        "ill_typed_done_record_break",
        "m242IllTypedBody7 = fc-done nil nil fv-unit bInitial nil",
        "m242IllTypedBody7 = fc-done nil nil (fv-int (fi-pos 42)) bInitial nil",
        "m242IllTypedBodyDone",
    ),
    (
        "ill_typed_no_config_refl",
        "m242IllTypedBodyRawDoneNoConfigExec = m234IllTypedBodyNoConfigExec",
        "m242IllTypedBodyRawDoneNoConfigExec = Prim.refl",
        "m242IllTypedBodyRawDoneNoConfigExec",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m242-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m242-mutation", "src": "."}))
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
                print(f"M2_42_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_42_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
