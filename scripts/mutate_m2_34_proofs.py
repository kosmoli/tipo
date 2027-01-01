#!/usr/bin/env python3
"""Mutation-check M2.34 function typed reverse reflection."""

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
        "ignore_supplied_run",
        """fConfigExecStepsEval (fcx-eval input evaluated remaining) steps =
  let canonical = fExecHasTypeExecutes evaluated input in
  let aligned = fStepsTerminalDeterministic
    (fEvalSteps canonical) steps f-terminal-done f-terminal-done in
  let doneEq = fDoneConfigInj aligned.1 in
  fEvalOutputRespect aligned.0 doneEq.0 doneEq.1 doneEq.2 canonical""",
        """fConfigExecStepsEval (fcx-eval input evaluated remaining) steps =
  fExecHasTypeExecutes evaluated input""",
        "fConfigExecStepsEval",
    ),
    (
        "event_transport_direction",
        "  fEvalOutputRespect aligned.0 doneEq.0 doneEq.1 doneEq.2 canonical",
        "  fEvalOutputRespect (idSym aligned.0) doneEq.0 doneEq.1 doneEq.2 canonical",
        "fConfigExecStepsEval",
    ),
    (
        "context_projection_swap",
        "  fEvalOutputRespect aligned.0 doneEq.0 doneEq.1 doneEq.2 canonical",
        "  fEvalOutputRespect aligned.0 doneEq.1 doneEq.0 doneEq.2 canonical",
        "fConfigExecStepsEval",
    ),
    (
        "final_projection_swap",
        "  fEvalOutputRespect aligned.0 doneEq.0 doneEq.1 doneEq.2 canonical",
        "  fEvalOutputRespect aligned.0 doneEq.0 doneEq.2 doneEq.1 canonical",
        "fConfigExecStepsEval",
    ),
    (
        "output_respect_motive",
        """  fIdSubst {P = λ current. FEval bindings inputCtx expr state current secondCtx value' final'}
    eventsEq""",
        """  fIdSubst {P = λ current. FEval bindings inputCtx expr state current firstCtx value final}
    eventsEq""",
        "fEvalOutputRespect",
    ),
    (
        "let_drop_events",
        """m234LetDropReverse :
  FEval nil nil m230LetDrop bInitial
    (cons (resource-event (ev-allocate zero))
      (cons (resource-event (ev-drop zero)) nil)) nil fv-unit btState2""",
        """m234LetDropReverse :
  FEval nil nil m230LetDrop bInitial
    (cons (resource-event (ev-drop zero))
      (cons (resource-event (ev-allocate zero)) nil)) nil fv-unit btState2""",
        "m234LetDropReverse",
    ),
    (
        "handle_caller_context",
        """m234HandleVarApplyReverse :
  FEval (cons fbind-owned nil) (cons (fs-owned zero) nil) m229HandleVarApply btState1
    (cons (resource-event (ev-drop zero)) nil)
    (cons (fs-moved zero) nil) fv-unit btState2""",
        """m234HandleVarApplyReverse :
  FEval (cons fbind-owned nil) (cons (fs-owned zero) nil) m229HandleVarApply btState1
    (cons (resource-event (ev-drop zero)) nil)
    nil fv-unit btState2""",
        "m234HandleVarApplyReverse",
    ),
    (
        "if_false_value",
        """m234IfFalseReverse :
  FEval nil nil (f-if (f-bool b-false) (f-int (fi-pos 1)) (f-int (fi-pos 2))) bInitial
    nil nil (fv-int (fi-pos 2)) bInitial""",
        """m234IfFalseReverse :
  FEval nil nil (f-if (f-bool b-false) (f-int (fi-pos 1)) (f-int (fi-pos 2))) bInitial
    nil nil (fv-int (fi-pos 1)) bInitial""",
        "m234IfFalseReverse",
    ),
    (
        "ill_typed_rejection_witness",
        """m234IllTypedBodyNoConfigExec (fcx-eval input typed kont) =
  m231IllTypedBodyRejected (fExecHasTypeHasType typed)""",
        """m234IllTypedBodyNoConfigExec (fcx-eval input typed kont) =
  m231IllTypedBodyRejected (fExecHasTypeValueTyped typed)""",
        "m234IllTypedBodyNoConfigExec",
    ),
    (
        "dead_branch_infer",
        """m234IllTypedDeadBranchInferRefl :
  Id (TOption FType) (fInfer nil m234IllTypedDeadBranch) to-none""",
        """m234IllTypedDeadBranchInferRefl :
  Id (TOption FType) (fInfer nil m234IllTypedDeadBranch) (to-some ft-int)""",
        "m234IllTypedDeadBranchInferRefl",
    ),
    (
        "dead_branch_rejection_witness",
        """m234IllTypedDeadBranchNoConfigExec (fcx-eval input typed kont) =
  m234IllTypedDeadBranchRejected (fExecHasTypeHasType typed)""",
        """m234IllTypedDeadBranchNoConfigExec (fcx-eval input typed kont) =
  m234IllTypedDeadBranchRejected (fExecHasTypeValueTyped typed)""",
        "m234IllTypedDeadBranchNoConfigExec",
    ),
    (
        "terminal_determinism_shortcut",
        """  let aligned = fStepsTerminalDeterministic
    (fEvalSteps canonical) steps f-terminal-done f-terminal-done in""",
        """  let aligned = (Prim.refl, Prim.refl) in""",
        "fConfigExecStepsEval",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m234-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m234-mutation", "src": "."}))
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
                print(f"M2_34_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_34_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
