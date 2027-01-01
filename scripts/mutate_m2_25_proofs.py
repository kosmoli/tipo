#!/usr/bin/env python3
"""Mutation-check M2.25 proof-core certificate checker soundness."""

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
        "inference_guard",
        "tInferCertB expr result = tOptionTypeEqB (tInfer nil expr) (to-some result)",
        "tInferCertB expr result = b-true",
        "tCheckCertificateWrongResultRefl",
    ),
    (
        "current_config_guard",
        "(tConfigEqB (tRunCurrent run) (pcTerminal commitment))",
        "b-true",
        "tCheckCertificateWrongValueRefl",
    ),
    (
        "flattened_events_guard",
        "(tEventsEqB (tRunEvents run) (pcEvents commitment))",
        "b-true",
        "tCheckCertificateWrongEventsRefl",
    ),
    (
        "step_guard",
        "tStepResultMatchesB (ts-step actualEvents actualNext) events next =\n"
        "  tAndB (tEventsEqB actualEvents events) (tConfigEqB actualNext next)",
        "tStepResultMatchesB (ts-step actualEvents actualNext) events next = b-true",
        "tCheckCertificateForgedStepRefl",
    ),
    (
        "tail_link_guard",
        "tCheckRunB (tr-cons before events mid rest) =\n"
        "  tAndB (tStepMatchesB before events mid)\n"
        "    (tAndB (tConfigEqB (tRunInitial rest) mid) (tCheckRunB rest))",
        "tCheckRunB (tr-cons before events mid rest) =\n"
        "  tAndB (tStepMatchesB before events mid) (tCheckRunB rest)",
        "tCheckCertificateDisjointTailRefl",
    ),
    (
        "soundness_dispatch",
        "(tInferCertBSound one.0)",
        "th-unit",
        "tCheckCertificateSound",
    ),
    (
        "completeness_dispatch",
        "tCheckCertificateComplete\n  (proof-core-certificate-ok typed initialEq currentEq eventsEq computed) =\n  tAndBRespect (tInferCertBComplete typed)",
        "tCheckCertificateComplete\n  (proof-core-certificate-ok typed initialEq currentEq eventsEq computed) =\n  tAndBRespect Prim.refl",
        "tCheckCertificateComplete",
    ),
    (
        "bridge_sound_dispatch",
        "tCheckCertificateCommittedSoundFromOK (tCheckCertificateSound h)",
        "tCheckCertificateCommittedSoundFromOK\n"
        "    (proof-core-certificate-ok th-unit Prim.refl Prim.refl Prim.refl tcrs-nil)",
        "tCheckCertificateCommittedSound",
    ),
    (
        "bridge_complete_dispatch",
        "let computed = tStepsRecordComputed steps (tsafe-eval tInitialWellFormed) in",
        "let computed = tcrs-nil in",
        "tCheckCertificateCommittedComplete",
    ),
    (
        "record_step_dispatch",
        "tStepsRecordComputed (t-steps-cons step rest) safe =\n  tcrs-cons (tStepFComplete step (tSafeConfigWellFormed safe))",
        "tStepsRecordComputed (t-steps-cons step rest) safe =\n  tcrs-cons Prim.refl",
        "tStepsRecordComputed",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m225-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m225-mutation", "src": "."}))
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
                        "MissingCases",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_25_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_25_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
