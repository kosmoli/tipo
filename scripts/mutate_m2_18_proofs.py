#!/usr/bin/env python3
"""Mutation-check generated M2.18 module correspondence proofs."""

from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
ANTT_BIN = os.environ.get(
    "ANTT_BIN", "/home/komo/works/tipo-tools/rattle/antt/target/release/antt"
)
BASE = ROOT / "proofs/minimal/Lib.antt"

MUTATIONS = [
    (
        "function_contract_post",
        "contract-semantic-safe tipoFullModuleDecl0Witness0Safe (eq-refl) (Prim.refl)",
        "contract-semantic-safe tipoFullModuleDecl0Witness0Safe (eq-refl) (eq-refl)",
        "tipoFullModuleDecl0Witness0ContractSafe",
    ),
    (
        "function_run_safety",
        "functionRunSafety tipoFullModuleDecl0Witness0Run tInitialWellFormed no-active-loans-nil",
        "functionRunSafety tipoFullModuleDecl0Witness0Run tInitialWellFormed eq-refl",
        "tipoFullModuleDecl0Witness0Safe",
    ),
    (
        "module_body_evidence",
        ", tipoFullModuleBodySafety)",
        ", nil)",
        "tipoModuleRunCorrespondenceSafety",
    ),
]


def run(command: list[str], cwd: Path, env: dict[str, str] | None = None) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        command,
        cwd=cwd,
        env=env,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    with tempfile.TemporaryDirectory(prefix="m218-proof-mutation-") as tmp:
        scratch = Path(tmp)
        module = scratch / "module.scm"
        contract = scratch / "contract.scm"
        certificate = scratch / "certificate.json"
        module.write_text(
            "(declare id (-> Bool Bool)) (define id (lambda (x) x)) "
            "(declare answer (-> Unit Int)) (define answer (lambda (x) 42)) (unit)"
        )
        contract.write_text(
            "(module-contract bool-module "
            "(declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) "
            "(declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) "
            "(body (contract body-unit (require #t) (ensure (result) (= result (unit))))))"
        )
        certified = run(
            [
                "cargo",
                "run",
                "-q",
                "-p",
                "tipo-reference-interpreter",
                "--",
                "certify-module",
                str(module),
                str(contract),
            ],
            ROOT,
        )
        if certified.returncode != 0:
            raise RuntimeError(f"certify-module failed:\n{certified.stdout}\n{certified.stderr}")
        certificate.write_text(certified.stdout)
        emitted = run(
            [
                "cargo",
                "run",
                "-q",
                "-p",
                "tipo-reference-interpreter",
                "--",
                "emit-module-correspondence-proof",
                str(module),
                str(contract),
                str(certificate),
                str(BASE),
            ],
            ROOT,
        )
        if emitted.returncode != 0:
            raise RuntimeError(
                f"emit-module-correspondence-proof failed:\n{emitted.stdout}\n{emitted.stderr}"
            )
        original = emitted.stdout.encode()
        original_hash = hashlib.sha256(original).hexdigest()
        source = original.decode()

        project = scratch / "antt-project.json"
        project.write_text(json.dumps({"name": "m218-mutation", "src": "."}))
        proof = scratch / "Lib.antt"
        env = os.environ.copy()
        env["ANTT_CACHE_DIR"] = str(scratch / "cache")

        def check() -> subprocess.CompletedProcess[str]:
            proof.write_bytes(original)
            return run([ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"], scratch, env)

        baseline = check()
        baseline_output = baseline.stdout + baseline.stderr
        if baseline.returncode != 0 or "2728 declaration(s) admitted" not in baseline_output:
            raise RuntimeError(
                f"baseline generated proof failed:\n{baseline_output}"
            )

        for name, old, new, theorem in MUTATIONS:
            count = source.count(old)
            if count != 1:
                raise RuntimeError(f"{name}: expected one mutation anchor, found {count}")
            mutated = source.replace(old, new, 1).encode()
            if mutated == original:
                raise RuntimeError(f"{name} mutation did not change the proof source")
            try:
                proof.write_bytes(mutated)
                result = run([ANTT_BIN, "check", "-j", "1", "--no-cache", "Lib.antt"], scratch, env)
                output = result.stdout + result.stderr
                if result.returncode == 0:
                    raise RuntimeError(f"{name} mutation was accepted")
                if theorem not in output or not any(
                    marker in output
                    for marker in ("TypeMismatch", "ConstructorOfWrongType")
                ):
                    raise RuntimeError(f"{name} failed unexpectedly:\n{output}")
                print(f"M2_18_PROOF_MUTATION_{name.upper()}=EXPECTED_RED")
            finally:
                proof.write_bytes(original)
                if hashlib.sha256(proof.read_bytes()).hexdigest() != original_hash:
                    raise RuntimeError("generated proof restoration hash mismatch")

        restored = check()
        if restored.returncode != 0:
            raise RuntimeError(
                f"restored generated proof failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_18_PROOF_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
