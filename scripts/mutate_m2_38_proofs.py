#!/usr/bin/env python3
"""Mutation-check M2.38 function computed-step soundness."""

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
        "step_event_transport",
        """fStepRespect {config = config} {firstEvents = firstEvents} {secondEvents = secondEvents}
  {firstNext = firstNext} {secondNext = secondNext} eventsEq nextEq step =
  fIdSubst {P = λ events. FStep config events secondNext} eventsEq""",
        """fStepRespect {config = config} {firstEvents = firstEvents} {secondEvents = secondEvents}
  {firstNext = firstNext} {secondNext = secondNext} eventsEq nextEq step =
  fIdSubst {P = λ events. FStep config events secondNext} Prim.refl""",
        "fStepRespect",
    ),
    (
        "canonical_output_transport",
        """  let parts = fStepPairInj aligned in
  fStepRespect parts.0 parts.1 canonical""",
        """  let parts = fStepPairInj aligned in
  canonical""",
        "fStepFCanonicalSound",
    ),
    (
        "terminal_result",
        "fStepFTerminal f-terminal-done = Prim.refl",
        "fStepFTerminal f-terminal-done = fStepFComplete f-step-unit",
        "fStepFTerminal",
    ),
    (
        "stuck_step_contradiction",
        """  elim (fIdSubst {P = λ result. Id FStepResult result fs-stuck}
    (fStepFComplete step) stuck) [ ]""",
        """  elim stuck [ ]""",
        "fStepFStuckOfStep",
    ),
    (
        "unit_canonical_step",
        """fStepFSoundExec computed (fcx-eval input fex-unit kont) =
  fStepFCanonicalSound f-step-unit computed""",
        """fStepFSoundExec computed (fcx-eval input fex-unit kont) =
  fStepFCanonicalSound f-step-bool computed""",
        "fStepFSoundExec",
    ),
    (
        "cleanup_canonical_plan",
        """  fStepFCanonicalSound (f-step-let-body cleanResult.clean) computed""",
        """  fStepFCanonicalSound (f-step-let-body clean) computed""",
        "fStepFSoundExec",
    ),
    (
        "computed_step_preservation",
        """fStepFConfigExecPreserve typed computed =
  fStepPreservesConfigExec typed (fStepFSoundExec computed typed)""",
        """fStepFConfigExecPreserve typed computed = typed""",
        "fStepFConfigExecPreserve",
    ),
    (
        "relational_to_computed_run",
        """fStepsComputed (f-steps-cons step rest) =
  fcsteps-cons (fStepFComplete step) (fStepsComputed rest)""",
        """fStepsComputed (f-steps-cons step rest) = fcsteps-nil""",
        "fStepsComputed",
    ),
    (
        "computed_to_relational_run",
        """  f-steps-cons (fStepFSoundExec computed typed)
    (fComputedStepsToStepsExec (fStepFConfigExecPreserve typed computed) rest)""",
        """  f-steps-cons (fStepFSoundExec computed typed)
    (fComputedStepsToStepsExec typed rest)""",
        "fComputedStepsToStepsExec",
    ),
    (
        "computed_run_preservation",
        """fComputedStepsPreserveConfigExec typed (fcsteps-cons computed rest) =
  fComputedStepsPreserveConfigExec (fStepFConfigExecPreserve typed computed) rest""",
        """fComputedStepsPreserveConfigExec typed (fcsteps-cons computed rest) = typed""",
        "fComputedStepsPreserveConfigExec",
    ),
    (
        "stuck_terminal_dispatch",
        """fStepFConfigExecStuckTerminal typed stuck =
  fStepFStuckTerminalOfProgress (fConfigExecProgress typed) stuck""",
        """fStepFConfigExecStuckTerminal typed stuck = f-terminal-done""",
        "fStepFConfigExecStuckTerminal",
    ),
    (
        "computed_eval_adequacy",
        """fConfigExecComputedStepsEval typed computed =
  fConfigExecStepsEval typed (fComputedStepsToStepsExec typed computed)""",
        """fConfigExecComputedStepsEval typed computed =
  fConfigExecStepsEval typed f-steps-nil""",
        "fConfigExecComputedStepsEval",
    ),
    (
        "raw_counterexample_stuck",
        """m239BadFunctionCopyStuck :
  Id FStepResult (fStepF m238BadFunctionCopyConfig) fs-stuck""",
        """m239BadFunctionCopyStuck :
  Id FStepResult (fStepF m238BadFunctionCopyConfig)
    (fs-step nil (fc-done nil (cons (fs-function ft-int ft-int f-unit) nil)
      (fv-function ft-int ft-int f-unit) bInitial nil))""",
        "m239BadFunctionCopyStuck",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m238-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m238-mutation", "src": "."}))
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
                        "CannotInfer",
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_38_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_38_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
