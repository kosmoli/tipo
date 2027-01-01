#!/usr/bin/env python3
"""Mutation-check M2.26 Rust-shaped certificate reflection proofs."""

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
        "inference_gate",
        "(tInferCertB (rExpr commitment) (rResult commitment))",
        "b-true",
        "m226WrongResultRefl",
    ),
    (
        "step_gate",
        "tAndB (tStepMatchesB before events after)",
        "tAndB b-true",
        "m226ForgedStepRefl",
    ),
    (
        "tail_transition_gate",
        "(rCheckTransitionsB (cons after rest) restEvents)",
        "b-true",
        "m226ExtraTerminalRefl",
    ),
    (
        "soundness_dispatch",
        "(tInferCertBSound two.0)",
        "th-unit",
        "rCheckCertificateSoundRel",
    ),
    (
        "completeness_dispatch",
        "rCheckGateBComplete\n    (tAndBRespect (tNatEqBTrueIdOfEq {first = version} {second = suc zero} versionEq)\n      (tAndBRespect (tInferCertBComplete typed)",
        "rCheckGateBComplete\n    (tAndBRespect (tNatEqBTrueIdOfEq {first = version} {second = suc zero} versionEq)\n      (tAndBRespect Prim.refl",
        "rCheckCertificateCompleteRel",
    ),
    (
        "bridge_dispatch",
        "rCheckCertificateCommittedSound h =\n  tCheckCertificateCommittedSoundFromOK\n    (rRelToAnTTOK (rCheckCertificateSoundRel h))",
        "rCheckCertificateCommittedSound h =\n  tCheckCertificateCommittedSoundFromOK\n    (rRelToAnTTOK\n      (r-proof-core-certificate-ok Prim.refl th-unit Prim.refl Prim.refl\n        Prim.refl r-transitions-one Prim.refl))",
        "rCheckCertificateCommittedSound",
    ),
    (
        "roundtrip_dispatch",
        "tOptionBindRespect (rRecordToRunOfRun canonical) (λ run. Prim.refl)",
        "Prim.refl",
        "rCertificateRoundTrip",
    ),
    (
        "canonical_completeness_dispatch",
        "rCheckCertificateCompleteRel\n    (rCertificateOfOK",
        "rCheckCertificateCompleteRel\n    (r-proof-core-certificate-ok Prim.refl th-unit Prim.refl Prim.refl\n      Prim.refl r-transitions-one Prim.refl",
        "rCheckCertificateCompleteCanonical",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m226-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m226-mutation", "src": "."}))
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
                    for marker in (
                        "TypeMismatch",
                        "ConstructorOfWrongType",
                        "IndexEquationNotSolved",
                        "MissingCases",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_26_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_26_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
