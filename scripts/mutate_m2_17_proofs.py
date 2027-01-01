#!/usr/bin/env python3
"""Mutation-check the M2.17 AnTT module-certificate theorems."""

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
        "moduleEvidenceSound",
        "moduleEvidenceSound :\n"
        "  {declarations : List ModuleDeclaration} {contracts : ModuleContracts} →\n"
        "  ModuleEvidence declarations contracts →\n"
        "  AllDeclarationsSatisfied declarations contracts",
        "moduleEvidenceSound :\n"
        "  {declarations : List ModuleDeclaration} {contracts : ModuleContracts} →\n"
        "  ModuleEvidence declarations contracts →\n"
        "  ⊥",
    ),
    (
        "committedModuleArtifactSound",
        "committedModuleArtifactSound :\n"
        "  {commitment : ModuleCommitment} {declarations : List ModuleDeclaration}\n"
        "  {contracts : ModuleContracts} {bodyContract : ClosedContract}\n"
        "  {body : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedModuleSafety commitment declarations contracts bodyContract\n"
        "    body result events value final →\n"
        "  ModuleArtifactSafety declarations contracts bodyContract\n"
        "    body result events value final",
        "committedModuleArtifactSound :\n"
        "  {commitment : ModuleCommitment} {declarations : List ModuleDeclaration}\n"
        "  {contracts : ModuleContracts} {bodyContract : ClosedContract}\n"
        "  {body : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedModuleSafety commitment declarations contracts bodyContract\n"
        "    body result events value final →\n"
        "  ⊥",
    ),
    (
        "moduleCommitmentBound",
        "moduleCommitmentBound :\n"
        "  {commitment : ModuleCommitment} {declarations : List ModuleDeclaration}\n"
        "  {contracts : ModuleContracts} {bodyContract : ClosedContract}\n"
        "  {body : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedModuleSafety commitment declarations contracts bodyContract\n"
        "    body result events value final →\n"
        "  Id ModuleCommitment commitment\n"
        "    (mk-module-commitment declarations contracts\n"
        "      (mk-proof-core-commitment body result events value final))",
        "moduleCommitmentBound :\n"
        "  {commitment : ModuleCommitment} {declarations : List ModuleDeclaration}\n"
        "  {contracts : ModuleContracts} {bodyContract : ClosedContract}\n"
        "  {body : TExpr} {result : TType} {events : List BEvent}\n"
        "  {value : TValue} {final : BState} →\n"
        "  CommittedModuleSafety commitment declarations contracts bodyContract\n"
        "    body result events value final →\n"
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

    with tempfile.TemporaryDirectory(prefix="m217-proof-mutation-") as tmp:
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
                print(f"M2_17_PROOF_MUTATION_{name}=EXPECTED_RED")
            finally:
                PROOF.write_bytes(original)
                if hashlib.sha256(PROOF.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof source restoration hash mismatch")

        restored = check(cache_dir)
        if restored.returncode != 0:
            raise RuntimeError(
                f"restored AnTT check failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_17_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
