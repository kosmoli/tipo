#!/usr/bin/env python3
"""Mutation-check M2.21 inference and failure completeness proofs."""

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
        "binding_lookup_completeness",
        "tBindingAtComplete {index = suc index} {ctx = cons binding rest} (t-at-suc at) =\n"
        "  tBindingAtComplete at",
        "tBindingAtComplete {index = suc index} {ctx = cons binding rest} (t-at-suc at) =\n"
        "  t-at-zero",
        "tBindingAtComplete",
    ),
    (
        "infer_var_guard",
        "tInferComplete (th-var at readable) =\n"
        "  tOptionBindSomeRespect (tBindingAtComplete at)\n"
        "    (tTypeBoolCaseRespect (tReadableBComplete readable) Prim.refl Prim.refl)",
        "tInferComplete (th-var at readable) =\n"
        "  tOptionBindSomeRespect (tBindingAtComplete at)\n"
        "    (tTypeBoolCaseRespect (tReadableBComplete t-readable-unit) Prim.refl Prim.refl)",
        "tInferComplete",
    ),
    (
        "infer_let_annotation",
        "tInferComplete (th-let valueTyped letBinding bodyTyped) =\n"
        "  tOptionBindSomeRespect (tInferComplete valueTyped)\n"
        "    (tTypeBoolCaseRespect tTypeEqBRefl",
        "tInferComplete (th-let valueTyped letBinding bodyTyped) =\n"
        "  tOptionBindSomeRespect (tInferComplete valueTyped)\n"
        "    (tTypeBoolCaseRespect (tTypeEqBRefl {ty = tt-bool})",
        "tInferComplete",
    ),
    (
        "infer_none_rejection",
        "tInferNoneRejects typed noneEq =\n"
        "  elim (idTrans (idSym (tInferComplete typed)) noneEq) [ ]",
        "tInferNoneRejects typed noneEq = tInferSound",
        "tInferNoneRejects",
    ),
    (
        "stuck_prefix",
        "  let recursive = tRunFComputedStuck rest below notTerminal stuck in\n"
        "  idTrans unfolded (tRunPrependRespect recursive)",
        "  let recursive = tRunFComputedStuck rest below notTerminal stuck in\n"
        "  unfolded",
        "tRunFComputedStuck",
    ),
    (
        "limit_zero",
        "tRunFComputedLimit {fuel = zero} tcrs-nil Prim.refl = Prim.refl",
        "tRunFComputedLimit {fuel = zero} tcrs-nil Prim.refl =\n"
        "  tRunFCompleteRecorded tcrs-nil t-terminal-done below-zero",
        "tRunFComputedLimit",
    ),
    (
        "run_dispatch_stuck",
        "tRunFComplete (trf-stuck recorded below notTerminal stuck) =\n"
        "  tRunFComputedStuck recorded below notTerminal stuck",
        "tRunFComplete (trf-stuck recorded below notTerminal stuck) =\n"
        "  tRunFComputedLimit recorded below",
        "tRunFComplete",
    ),
    (
        "borrow_no_escape",
        "        (tTypeBoolCaseRespect (tTypeEqBFalseOfNotRef noEscape)\n"
        "          Prim.refl Prim.refl))",
        "        (tTypeBoolCaseRespect (tTypeEqBRefl {ty = tt-unit})\n"
        "          Prim.refl Prim.refl))",
        "tInferComplete",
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
    with tempfile.TemporaryDirectory(prefix="m221-proof-mutation-") as tmp:
        scratch = Path(tmp)
        (scratch / "antt-project.json").write_text(
            json.dumps({"name": "m221-mutation", "src": "."})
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
                print(f"M2_21_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(f"restored proof failed:\n{restored.stdout}\n{restored.stderr}")

    print("M2_21_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
