#!/usr/bin/env python3
"""Mutation-check the M2.16 Rust quantified-contract guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CONTRACT = ROOT / "crates/tipo-core/src/contract.rs"
CERTIFICATE = ROOT / "crates/tipo-core/src/certificate.rs"

MUTATIONS = [
    {
        "name": "binder_validation",
        "path": CONTRACT,
        "target": "contract_tests",
        "test": "bool_identity_quantified_contract_is_accepted",
        "old": "        ContractExpr::Var(name) if bound_variables.contains(name) => Ok(()),",
        "new": "        ContractExpr::Var(name) if bound_variables.contains(name) => Err(ContractError::UnboundVariable(name.clone())),",
        "expected": "bool_identity_quantified_contract_is_accepted",
    },
    {
        "name": "witness_enumeration",
        "path": CONTRACT,
        "target": "contract_tests",
        "test": "false_quantified_ensure_is_rejected",
        "old": "        QuantifiedParameterType::Bool => vec![Value::Bool(false), Value::Bool(true)],",
        "new": "        QuantifiedParameterType::Bool => vec![Value::Bool(false)],",
        "expected": "false_quantified_ensure_is_rejected",
    },
    {
        "name": "ensure_evaluation",
        "path": CONTRACT,
        "target": "contract_tests",
        "test": "false_quantified_ensure_is_rejected",
        "old": "            match eval_contract_expr(&contract.ensure, &environment)? {\n"
        "                Value::Bool(true) => {}\n"
        "                Value::Bool(false) => return Err(ContractError::EnsureFailed),",
        "new": "            match eval_contract_expr(&contract.ensure, &environment)? {\n"
        "                Value::Bool(true) => {}\n"
        "                Value::Bool(false) => {},",
        "expected": "false_quantified_ensure_is_rejected",
    },
    {
        "name": "certificate_function_validation",
        "path": CERTIFICATE,
        "target": "certificate_tests",
        "test": "quantified_contract_certificate_and_erasure_round_trip",
        "old": "    if contract.parameter.is_some() {",
        "new": "    if false && contract.parameter.is_some() {",
        "expected": "quantified_contract_certificate_and_erasure_round_trip",
    },
]


def replace_once(text: str, old: str, new: str) -> str:
    count = text.count(old)
    if count != 1:
        raise RuntimeError(f"expected one mutation anchor, found {count}")
    return text.replace(old, new, 1)


def run_test(target: str, name: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            target,
            name,
            "--",
            "--exact",
        ],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    originals = {path: path.read_bytes() for path in (CONTRACT, CERTIFICATE)}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}
    texts = {path: data.decode() for path, data in originals.items()}

    for mutation in MUTATIONS:
        path = mutation["path"]
        baseline = run_test(mutation["target"], mutation["test"])
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline test {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )

        mutated = replace_once(texts[path], mutation["old"], mutation["new"]).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{mutation['name']} mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run_test(mutation["target"], mutation["test"])
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']} mutation was accepted")
            if mutation["expected"] not in output or not any(
                marker in output for marker in ("assertion", "panicked")
            ):
                raise RuntimeError(
                    f"{mutation['name']} mutation failed for an unexpected reason:\n{output}"
                )
            print(f"M2_16_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError("Rust source restoration hash mismatch")

    for target, expected in (
        ("contract_tests", "23 passed"),
        ("certificate_tests", "15 passed"),
    ):
        restored = subprocess.run(
            ["cargo", "test", "-p", "tipo-core", "--test", target],
            cwd=ROOT,
            text=True,
            capture_output=True,
            check=False,
        )
        if restored.returncode != 0 or expected not in restored.stdout:
            raise RuntimeError(
                f"restored {target} failed:\n{restored.stdout}\n{restored.stderr}"
            )

    print("M2_16_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
