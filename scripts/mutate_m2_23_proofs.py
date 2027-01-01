#!/usr/bin/env python3
"""Mutation-check M2.23 proof-core effect coverage."""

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
        "allocation_summary",
        "effectSummaryOfExpr t-new = effectSummaryAllocate",
        "effectSummaryOfExpr t-new = effectSummaryEmpty",
        "tStepEffectSafeB",
    ),
    (
        "allocation_guard",
        "effectSummaryAllowsB summary (resource-event (ev-allocate _)) = summary.allocate",
        "effectSummaryAllowsB summary (resource-event (ev-allocate _)) = b-false",
        "effectSummaryAllowsBSound",
    ),
    (
        "let_coverage",
        "tStepEffectCovered {before = tc-eval ctx (t-let ty value body) s nil} t-step-let =\n"
        "  effectCoveredLetEntryNil",
        "tStepEffectCovered {before = tc-eval ctx (t-let ty value body) s nil} t-step-let =\n"
        "  effectCoveredRefl",
        "tStepEffectCovered",
    ),
    (
        "borrow_coverage",
        "  effectCoveredBorrowEntryNil {bodySummary = effectSummaryOfExpr body}",
        "  effectCoveredRefl",
        "tStepEffectCovered",
    ),
    (
        "effect_append",
        "  effectSafeRespect (idSym (liftEventsAppend {first = first} {second = second}))\n"
        "    (effectSafeAppend firstSafe secondSafe)",
        "  effectSafeRespect Prim.refl (effectSafeAppend firstSafe secondSafe)",
        "effectSafeAppendLift",
    ),
    (
        "steps_dispatch",
        "tStepsEffectSafe (t-steps-cons step rest) =\n"
        "  effectSafeAppendLift",
        "tStepsEffectSafe (t-steps-cons step rest) =\n"
        "  effect-safe-nil",
        "tStepsEffectSafe",
    ),
    (
        "commitment_projection",
        "effectCommitmentSound (committed-effect-safe _ _ _ _ safe) = safe",
        "effectCommitmentSound (committed-effect-safe _ _ _ _ safe) = effect-safe-nil",
        "effectCommitmentSound",
    ),
    (
        "external_constructor",
        "data EffectSafe : EffectSummary → List EffectEvent → Type 0 where\n"
        "  effect-safe-nil : {summary : EffectSummary} → EffectSafe summary nil",
        "data EffectSafe : EffectSummary → List EffectEvent → Type 0 where\n"
        "  effect-safe-external : {summary : EffectSummary} {rest : List EffectEvent} →\n"
        "    EffectSafe summary (cons external-event rest)\n"
        "  effect-safe-nil : {summary : EffectSummary} → EffectSafe summary nil",
        "effectExternalRejected",
    ),
    (
        "probe_summary",
        "    (effectEventsSafeB effectSummaryAllocate\n"
        "      (cons (resource-event (ev-allocate zero)) nil))\n"
        "    b-true",
        "    (effectEventsSafeB effectSummaryEmpty\n"
        "      (cons (resource-event (ev-allocate zero)) nil))\n"
        "    b-true",
        "effectAllocateSafeB",
    ),
    (
        "signature_weakening",
        "  TSteps (tc-eval nil expr bInitial nil) events final →\n"
        "  EffectSafe (effectSummaryOfExpr expr) (liftEvents events)",
        "  THasType nil expr tt-unit →\n"
        "  TSteps (tc-eval nil expr bInitial nil) events final →\n"
        "  EffectSafe (effectSummaryOfExpr expr) (liftEvents events)",
        "tClosedRunEffectSafe",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m223-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m223-mutation", "src": "."}))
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
                print(f"M2_23_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_23_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
