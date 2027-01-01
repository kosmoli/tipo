#!/usr/bin/env python3
"""Mutation-check M2.22 proof-core error relation."""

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
        "var_payload",
        "tVarExpectedBorrowSlotFStuckComplete = Prim.refl",
        "tVarExpectedBorrowSlotFStuckComplete =\n"
        "  tVarExpectedMoveSlotFStuckComplete t-expected-move-owned",
        "tVarExpectedBorrowSlotFStuckComplete",
    ),
    (
        "dead_reflection",
        "tLiveBFalseOfDeadResource (t-dead-unallocated notAllocated) =\n"
        "  tAndBFalseLeft (memBFalse notAllocated)",
        "tLiveBFalseOfDeadResource (t-dead-unallocated notAllocated) =\n"
        "  tAndBFalseRight (memBFalse notAllocated)",
        "tLiveBFalseOfDeadResource",
    ),
    (
        "active_reflection",
        "tNoActiveLoanBFalseOfMemLoanResource mem-loan-resource-head =\n"
        "  tAndBFalseLeft (tNotBFalseEq tNatEqBRefl)",
        "tNoActiveLoanBFalseOfMemLoanResource mem-loan-resource-head =\n"
        "  tAndBFalseRight (tNotBFalseEq tNatEqBRefl)",
        "tNoActiveLoanBFalseOfMemLoanResource",
    ),
    (
        "duplicate_seen",
        "tBorrowDuplicateStartFStuckComplete live duplicate =\n"
        "  tStepBoolCaseRespect (tLiveBTrue live)\n"
        "    (tStepBoolCaseRespect (tLoanActiveBTrue duplicate) Prim.refl Prim.refl)\n"
        "    Prim.refl",
        "tBorrowDuplicateStartFStuckComplete live duplicate =\n"
        "  tStepBoolCaseRespect (tLiveBTrue live)\n"
        "    (tStepBoolCaseRespect (tLoanActiveBFalse duplicate) Prim.refl Prim.refl)\n"
        "    Prim.refl",
        "tBorrowDuplicateStartFStuckComplete",
    ),
    (
        "let_mismatch",
        "    (idTrans (tStepOptionBindErrNone noneEq)\n"
        "      (tsStuckRespect (tLetValueSlotErrorEq letBinding noneEq)))",
        "    (idTrans (tStepOptionBindErrNone noneEq) Prim.refl)",
        "tLetReturnMismatchComplete",
    ),
    (
        "borrow_shape",
        "tBorrowReturnShapeComplete shape =\n"
        "  tStepBoolCaseRespect (tBorrowReturnGuardFalseOfShape shape) Prim.refl Prim.refl",
        "tBorrowReturnShapeComplete shape =\n"
        "  tStepBoolCaseRespect (tBorrowReturnGuardTrueOfEqualities Prim.refl Prim.refl Prim.refl)\n"
        "    Prim.refl Prim.refl",
        "tBorrowReturnShapeComplete",
    ),
    (
        "soundness_dispatch",
        "tStepFStuckSound {config = tc-eval ctx (t-var index) state kont} h = tVarFStuck h",
        "tStepFStuckSound {config = tc-eval ctx (t-var index) state kont} h = Prim.refl",
        "tStepFStuckSound",
    ),
    (
        "completeness_dispatch",
        "tStepFStuckComplete (tf-delete-active-loan at live active) =\n"
        "  idTrans (tStepOptionBindErrSome (tSlotAtComplete at))\n"
        "    (tDeleteActiveSlotFStuckComplete live active)",
        "tStepFStuckComplete (tf-delete-active-loan at live active) =\n"
        "  idTrans (tStepOptionBindErrSome (tSlotAtComplete at))\n"
        "    (tDeleteDeadSlotFStuckComplete (t-dead-unallocated (λ mem. elim mem [ ])))",
        "tStepFStuckComplete",
    ),
    (
        "unsupported_constructor",
        "data TStepFails : TConfig → TStepError → Type 0 where\n"
        "  tf-already-done :",
        "data TStepFails : TConfig → TStepError → Type 0 where\n"
        "  tf-unsupported : {config : TConfig} → TStepFails config te-unsupported\n"
        "  tf-already-done :",
        "tStepFStuckComplete",
    ),
    (
        "probe_payload",
        "    (ts-stuck (te-expected-move zero))\n"
        "tStepFStuckCompleteVarExpectedMove",
        "    (ts-stuck (te-expected-move (suc zero)))\n"
        "tStepFStuckCompleteVarExpectedMove",
        "tStepFStuckCompleteVarExpectedMove",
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
    with tempfile.TemporaryDirectory(prefix="m222-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(
            json.dumps({"name": "m222-mutation", "src": "."})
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
                        "MissingCases",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_22_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_22_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
