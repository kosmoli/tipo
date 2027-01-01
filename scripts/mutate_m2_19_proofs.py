#!/usr/bin/env python3
"""Mutation-check M2.19 checker/evaluator reflection proofs."""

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
        "infer_soundness",
        "tInferSound {ctx} {expr = t-unit} {ty} h =\n"
        "  tHasTypeRespect (toSomeInj h) th-unit",
        "tInferSound {ctx} {expr = t-unit} {ty} h =\n"
        "  tHasTypeRespect (toSomeInj h) th-bool",
        "tInferSound",
    ),
    (
        "step_soundness",
        "tStepFSound {config = tc-eval ctx t-unit state kont} h =\n"
        "  let parts = tsStepInj h in\n"
        "  tStepRespect parts.0 parts.1 t-step-unit",
        "tStepFSound {config = tc-eval ctx t-unit state kont} h =\n"
        "  let parts = tsStepInj h in\n"
        "  tStepRespect parts.0 parts.1 t-step-bool",
        "tStepFSound",
    ),
    (
        "checker_evaluator_package",
        "tipoProofCoreCheckerEvaluatorSound inferEq stepEq =\n"
        "  (tInferSound inferEq, tStepFSound stepEq)",
        "tipoProofCoreCheckerEvaluatorSound inferEq stepEq =\n"
        "  (tInferSound inferEq, t-step-unit)",
        "tipoProofCoreCheckerEvaluatorSound",
    ),
    (
        "delete_event_reflection",
        "tStepFDeleteRefl :\n"
        "  Id TStepResult\n"
        "    (tStepF (tc-eval (cons (ts-owned zero) nil) (t-delete zero) m219LiveState nil))\n"
        "    (ts-step (cons (resource-event (ev-delete zero)) nil)",
        "tStepFDeleteRefl :\n"
        "  Id TStepResult\n"
        "    (tStepF (tc-eval (cons (ts-owned zero) nil) (t-delete zero) m219LiveState nil))\n"
        "    (ts-step (cons (resource-event (ev-drop zero)) nil)",
        "tStepFDeleteRefl",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=cwd,
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m219-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(
            json.dumps({"name": "m219-mutation", "src": "."})
        )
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
                    for marker in ("TypeMismatch", "ConstructorOfWrongType")
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_19_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_19_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
