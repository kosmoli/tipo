#!/usr/bin/env python3
"""Mutation-check M2.27 proof-core receipt claim proofs."""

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
        "claim_gate",
        "(rClaimEqB (rReceiptClaim receipt) (rCanonicalClaim receipt))",
        "b-true",
        "m227WrongResultRefl",
    ),
    (
        "expression_comparison",
        "tExprEqB (rClaimExpr first) (rClaimExpr second)",
        "b-true",
        "m227WrongExprRefl",
    ),
    (
        "result_comparison",
        "tTypeEqB (rClaimResult first) (rClaimResult second)",
        "b-true",
        "m227WrongResultRefl",
    ),
    (
        "events_comparison",
        "tEventsEqB (rClaimEvents first) (rClaimEvents second)",
        "b-true",
        "m227WrongEventsRefl",
    ),
    (
        "value_comparison",
        "tValueEqB (rClaimValue first) (rClaimValue second)",
        "b-true",
        "m227WrongValueRefl",
    ),
    (
        "final_state_comparison",
        "tStateEqB (rClaimFinal first) (rClaimFinal second)",
        "b-true",
        "m227WrongFinalRefl",
    ),
    (
        "soundness_dispatch",
        "mk-r-proof-core-receipt-ok (rClaimEqBSound parts.0)",
        "mk-r-proof-core-receipt-ok Prim.refl",
        "rCheckReceiptSound",
    ),
    (
        "completeness_dispatch",
        "rClaimGateBComplete (rClaimEqBTrueOfEq claimEq)",
        "rClaimGateBComplete Prim.refl",
        "rCheckReceiptComplete",
    ),
    (
        "safety_claim_dispatch",
        "(rReceiptOKClaim accepted,",
        "(Prim.refl,",
        "rCheckReceiptCommittedSound",
    ),
    (
        "canonical_completeness_dispatch",
        "rCheckReceiptComplete (mk-r-proof-core-receipt-ok claimEq certificateOK)",
        "rCheckReceiptComplete (mk-r-proof-core-receipt-ok Prim.refl certificateOK)",
        "rCheckReceiptCompleteCanonical",
    ),
    (
        "canonical_claim_projection",
        "(rExpr (rpcCommitment certificate))",
        "(t-int zero)",
        "m227UnitReceiptChecked",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m227-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m227-mutation", "src": "."}))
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
                print(f"M2_27_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_27_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
