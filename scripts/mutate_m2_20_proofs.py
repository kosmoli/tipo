#!/usr/bin/env python3
"""Mutation-check M2.20 step and run reflection proofs."""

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
        "let_body_cleanup_guard",
        "tLetCleanSlotF (ts-borrowed-owner id) value state next = ts-stuck te-invalid-context",
        "tLetCleanSlotF (ts-borrowed-owner id) value state next = next nil state",
        "tStepFSound",
    ),
    (
        "let_body_completeness",
        "tStepFComplete (t-step-let-body clean) wellFormed =\n"
        "  tLetBodyCtxFComplete clean",
        "tStepFComplete (t-step-let-body clean) wellFormed = Prim.refl",
        "tStepFComplete",
    ),
    (
        "let_body_context_relation",
        "    TStep (tc-done (cons slot ctx) value s (cons (k-let-body outer ty body) kont))\n"
        "      events (tc-done ctx value mid kont)",
        "    TStep (tc-done (cons slot ctx) value s (cons (k-let-body outer ty body) kont))\n"
        "      events (tc-done outer value mid kont)",
        "tLetBodyConsSound",
    ),
    (
        "run_terminal_check",
        "tRunF (suc fuel) (tc-done ctx value state nil) =\n"
        "  tr-done (tr-init (tc-done ctx value state nil))",
        "tRunF (suc fuel) (tc-done ctx value state nil) =\n"
        "  tr-limit (tr-init (tc-done ctx value state nil))",
        "tRunFSound",
    ),
    (
        "run_recorded_completeness",
        "  let recursive = tRunFCompleteRecorded rest terminal below in\n"
        "  idTrans unfolded (tRunPrependRespect recursive)",
        "  let recursive = tRunFCompleteRecorded rest terminal below in\n"
        "  unfolded",
        "tRunFCompleteRecorded",
    ),
    (
        "recorded_steps_conversion",
        "tRecordedStepsToSteps (trs-cons step rest) =\n"
        "  t-steps-cons step (tRecordedStepsToSteps rest)",
        "tRecordedStepsToSteps (trs-cons step rest) = t-steps-nil",
        "tRecordedStepsToSteps",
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
    with tempfile.TemporaryDirectory(prefix="m220-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(
            json.dumps({"name": "m220-mutation", "src": "."})
        )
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
                    for marker in (
                        "TypeMismatch",
                        "ConstructorOfWrongType",
                        "IndexEquationNotSolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_20_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_20_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
