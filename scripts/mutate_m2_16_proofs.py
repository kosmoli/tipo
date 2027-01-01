#!/usr/bin/env python3
"""Mutation-check the M2.16 AnTT quantified-contract theorems."""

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
        "finiteComplete",
        "finiteComplete :\n"
        "  {ty : TType} {predicate : TValue → Type 0} →\n"
        "  AllFinite ty predicate →\n"
        "  {value : TValue} → FiniteValueOf ty value → predicate value",
        "finiteComplete :\n"
        "  {ty : TType} {predicate : TValue → Type 0} →\n"
        "  AllFinite ty predicate →\n"
        "  {value : TValue} → FiniteValueOf ty value → ⊥",
    ),
    (
        "functionRunSafety",
        "functionRunSafety :\n"
        "  {body : TExpr} {argumentType resultType : TType} {binding : TBinding}\n"
        "  {argument : TValue} {s sf : BState} {events : List BEvent}\n"
        "  {value : TValue} {ctx : List TSlot} →\n"
        "  FunctionRun body argumentType resultType binding argument s events value sf ctx →\n"
        "  TStateWellFormed s →\n"
        "  NoActiveLoans s.active →\n"
        "  FunctionRunSafe body argumentType resultType binding argument s events value sf",
        "functionRunSafety :\n"
        "  {body : TExpr} {argumentType resultType : TType} {binding : TBinding}\n"
        "  {argument : TValue} {s sf : BState} {events : List BEvent}\n"
        "  {value : TValue} {ctx : List TSlot} →\n"
        "  FunctionRun body argumentType resultType binding argument s events value sf ctx →\n"
        "  TStateWellFormed s →\n"
        "  NoActiveLoans s.active →\n"
        "  ⊥",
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

    with tempfile.TemporaryDirectory(prefix="m216-proof-mutation-") as tmp:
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
                print(f"M2_16_PROOF_MUTATION_{name}=EXPECTED_RED")
            finally:
                PROOF.write_bytes(original)
                if hashlib.sha256(PROOF.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof source restoration hash mismatch")

        restored = check(cache_dir)
        if restored.returncode != 0:
            raise RuntimeError(
                f"restored AnTT check failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_16_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
