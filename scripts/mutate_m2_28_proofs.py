#!/usr/bin/env python3
"""Mutation-check M2.28 first-order function semantics."""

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
        "lambda_capture_context",
        """fInfer ctx (f-lambda arg res body) =
  tBBoolElim (tAndB (fBaseTypeB arg) (fBaseTypeB res))
    (tOptionBind (fBaseBindingF arg)
      (λ binding. tOptionBind (fInfer (cons binding nil) body)""",
        """fInfer ctx (f-lambda arg res body) =
  tBBoolElim (tAndB (fBaseTypeB arg) (fBaseTypeB res))
    (tOptionBind (fBaseBindingF arg)
      (λ binding. tOptionBind (fInfer ctx body)""",
        "fInferSound",
    ),
    (
        "handle_argument_use",
        "fArgumentUseB ft-handle expr = b-false",
        "fArgumentUseB ft-handle expr = b-true",
        "fArgumentUseBSound",
    ),
    (
        "apply_argument_type",
        "tBBoolElim (fTypeEqB found arg) (to-some res) to-none",
        "tBBoolElim b-true (to-some res) to-none",
        "m228BadArgumentInferRefl",
    ),
    (
        "let_context_matching",
        "fCtxMatchesTail bodyMatches",
        "matches",
        "m228LetFunctionTypeSound",
    ),
    (
        "inference_soundness_dispatch",
        "(fHasTypeRespect (fTypeEqBTrue resultEq) bodyTyped)",
        "bodyTyped",
        "fInferSound",
    ),
    (
        "inference_completeness_dispatch",
        "fBBoolCaseRespect (fApplyArgumentUseBComplete argumentUse)",
        "fBBoolCaseRespect Prim.refl",
        "fInferComplete",
    ),
    (
        "type_soundness_apply_dispatch",
        "fHasTypeValueRespect bodyResultEq",
        "fHasTypeValueRespect Prim.refl",
        "fEvalTypeSound",
    ),
    (
        "type_soundness_let_context",
        "(fIdCong2 {f = cons} bindingEq Prim.refl) bodyTyped in",
        "(fIdCong2 {f = cons} Prim.refl Prim.refl) bodyTyped in",
        "m228LetFunctionTypeSound",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=cwd, env=env, text=True, capture_output=True, check=False)


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    with tempfile.TemporaryDirectory(prefix="m228-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(json.dumps({"name": "m228-mutation", "src": "."}))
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
                        "ConstructorArity",
                        "unsolved",
                    )
                ):
                    raise RuntimeError(f"{name}: unexpected rejection:\n{output}")
                print(f"M2_28_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_28_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
