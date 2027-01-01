#!/usr/bin/env python3
"""Mutation-check the M2.15 proof-core certificate schema."""

from __future__ import annotations

import hashlib
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
PROOF = ROOT / "proofs/minimal/Lib.antt"
ANTT_BIN = os.environ.get(
    "ANTT_BIN", "/home/komo/works/tipo-tools/rattle/antt/target/release/antt"
)

MUTATIONS = [
    (
        "proofCoreRunSafe",
        "proofCoreRunSafe :\n"
        "  {expr : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedProofCoreSafety\n"
        "    (mk-proof-core-commitment expr result events value final)\n"
        "    expr result events value final →\n"
        "  BorrowTraceSafeFrom bInitial events final × NoActiveLoans final.active",
        "proofCoreRunSafe :\n"
        "  {expr : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedProofCoreSafety\n"
        "    (mk-proof-core-commitment expr result events value final)\n"
        "    expr result events value final →\n"
        "  ⊥",
    ),
    (
        "tipoDeleteProofCoreSafety",
        "tipoDeleteProofCoreSafety =\n"
        "  committed-proof-core-safe Prim.refl tDeleteConfigTyping tDeleteSteps\n"
        "    (tClosedRunSafe tDeleteConfigTyping tDeleteSteps)",
        "tipoDeleteProofCoreSafety =\n"
        "  committed-proof-core-safe Prim.refl tDeleteConfigTyping tDeleteSteps\n"
        "    (bts-nil, no-active-loans-nil)",
    ),
]


def replace_once(text: str, old: str, new: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"expected one mutation anchor, found {count}")
    return text.replace(old, new, 1)


def check(cache_dir: Path) -> subprocess.CompletedProcess[str]:
    env = os.environ.copy()
    env["ANTT_CACHE_DIR"] = str(cache_dir)
    return subprocess.run(
        [ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"],
        cwd=ROOT / "proofs/minimal",
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    original = PROOF.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    text = original.decode()

    with tempfile.TemporaryDirectory(prefix="m215-proof-mutation-") as tmp:
        cache_dir = Path(tmp)
        baseline = check(cache_dir)
        if baseline.returncode != 0:
            raise RuntimeError(f"baseline AnTT check failed:\n{baseline.stdout}\n{baseline.stderr}")

        for name, old, new in MUTATIONS:
            mutated = replace_once(text, old, new).encode()
            if mutated == original:
                raise RuntimeError(f"{name} mutation did not change the proof source")
            try:
                PROOF.write_bytes(mutated)
                result = check(cache_dir)
                output = result.stdout + result.stderr
                if result.returncode == 0:
                    raise RuntimeError(f"{name} mutation was accepted")
                if name not in output or not any(
                    marker in output
                    for marker in ("TypeMismatch", "ConstructorOfWrongType")
                ):
                    raise RuntimeError(
                        f"{name} mutation failed for an unexpected reason:\n{output}"
                    )
                print(f"M2_15_PROOF_MUTATION_{name}=EXPECTED_RED")
            finally:
                PROOF.write_bytes(original)
                if hashlib.sha256(PROOF.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof source restoration hash mismatch")

        restored = check(cache_dir)
        if restored.returncode != 0:
            raise RuntimeError(
                f"restored AnTT check failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_15_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
