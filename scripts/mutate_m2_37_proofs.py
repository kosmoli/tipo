#!/usr/bin/env python3
"""Mutation-check M2.37 function cleanup readiness."""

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
        "cleanup_head_flag",
        """fConfigCleanupHeadB (fc-done bindings ctx value state
  (cons (fk-let-body outerBindings outerCtx) rest)) = b-true""",
        """fConfigCleanupHeadB (fc-done bindings ctx value state
  (cons (fk-let-body outerBindings outerCtx) rest)) = b-false""",
        "fConfigCleanupReadyLetBodyInv",
    ),
    (
        "let_body_projection",
        """fConfigExecCleanupReady (fcx-done (fke-let-body input live clean tail)) =
  fcr-done-let-body (fcx-done (fke-let-body input live clean tail))""",
        """fConfigExecCleanupReady (fcx-done (fke-let-body input live clean tail)) =
  fcr-done-let""",
        "fConfigExecCleanupReady",
    ),
    (
        "apply_return_projection",
        """fConfigExecCleanupReady (fcx-done (fke-apply-return input live clean tail)) =
  fcr-done-apply-return (fcx-done (fke-apply-return input live clean tail))""",
        """fConfigExecCleanupReady (fcx-done (fke-apply-return input live clean tail)) =
  fcr-done-apply-arg""",
        "fConfigExecCleanupReady",
    ),
    (
        "let_body_inversion",
        "fConfigCleanupReadyExec (fcr-done-let-body exec) cleanupEq = exec",
        "fConfigCleanupReadyExec (fcr-done-let-body exec) cleanupEq =\n  fConfigCleanupReadyExec fcr-done-let cleanupEq",
        "fConfigCleanupReadyExec",
    ),
    (
        "cleanup_step_classifier",
        "fStepCleanupHeadBTrue (f-step-let-body clean) cleanupEq = Prim.refl",
        "fStepCleanupHeadBTrue (f-step-let-body clean) cleanupEq = elim cleanupEq [ ]",
        "fStepCleanupHeadBTrue",
    ),
    (
        "ready_false_dispatch",
        """fStepPreservesConfigHasTypeReadyB b-false step flagEq typed ready =
  fStepPreservesConfigHasType step typed (record { not-cleanup = flagEq })""",
        """fStepPreservesConfigHasTypeReadyB b-false step flagEq typed ready =
  fStepPreservesConfigExecHasType
    (fConfigCleanupReadyExec ready (fStepCleanupHeadBTrue step flagEq)) step""",
        "fStepPreservesConfigHasTypeReadyB",
    ),
    (
        "ready_true_dispatch",
        """fStepPreservesConfigHasTypeReadyB b-true step flagEq typed ready =
  fStepPreservesConfigExecHasType
    (fConfigCleanupReadyExec ready (fStepCleanupHeadBTrue step flagEq)) step""",
        """fStepPreservesConfigHasTypeReadyB b-true step flagEq typed ready =
  fStepPreservesConfigHasType step typed (record { not-cleanup = flagEq })""",
        "fStepPreservesConfigHasTypeReadyB",
    ),
    (
        "ready_run_construction",
        """fStepsCleanupReadyOfExec typed (f-steps-cons step rest) =
  fsteps-ready-cons step (fConfigExecCleanupReady typed)
    (fStepsCleanupReadyOfExec (fStepPreservesConfigExec typed step) rest)""",
        """fStepsCleanupReadyOfExec typed (f-steps-cons step rest) = fsteps-ready-nil""",
        "fStepsCleanupReadyOfExec",
    ),
    (
        "ready_run_induction",
        """fStepsPreserveConfigHasTypeReady typed (fsteps-ready-cons step ready rest) =
  fStepsPreserveConfigHasTypeReady
    (fStepPreservesConfigHasTypeReady step typed ready) rest""",
        """fStepsPreserveConfigHasTypeReady typed (fsteps-ready-cons step ready rest) =
  fStepsPreserveConfigHasTypeReady typed rest""",
        "fStepsPreserveConfigHasTypeReady",
    ),
    (
        "exec_ready_endpoint",
        """fStepsPreserveConfigExecCleanupReady typed steps =
  fConfigExecCleanupReady (fStepsPreserveConfigExec typed steps)""",
        """fStepsPreserveConfigExecCleanupReady typed steps =
  fConfigExecCleanupReady typed""",
        "fStepsPreserveConfigExecCleanupReady",
    ),
    (
        "static_cleanup_saved_context",
        "  fch-done (fcs-let-body (fcm-owned fcm-nil) fvht-unit fcm-nil fcts-nil)",
        "  fch-done (fcs-let-body (fcm-owned fcm-nil) fvht-unit (fcm-owned fcm-nil) fcts-nil)",
        "m237StaticCleanupWithoutReady",
    ),
    (
        "let_body_ready_probe",
        "m237LetBodyReady = fConfigExecCleanupReady m233LetBodyDoneResidual",
        "m237LetBodyReady = fcr-done-let",
        "m237LetBodyReady",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m237-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m237-mutation", "src": "."}))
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
                print(f"M2_37_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_37_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
