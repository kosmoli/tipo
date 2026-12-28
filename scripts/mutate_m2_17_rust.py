#!/usr/bin/env python3
"""Mutation-check the M2.17 Rust module-certificate guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
CONTRACT = ROOT / "crates/tipo-core/src/contract.rs"
MODULE_CONTRACT = ROOT / "crates/tipo-core/src/module_contract.rs"
MODULE_CERTIFICATE = ROOT / "crates/tipo-core/src/module_certificate.rs"

MUTATIONS = [
    {
        "name": "ordered_binding",
        "path": CONTRACT,
        "target": "module_contract_tests",
        "test": "rejects_wrong_order_count_and_target_names",
        "old": "        if source.name != attachment.target {",
        "new": "        if false && source.name != attachment.target {",
        "expected": "rejects_wrong_order_count_and_target_names",
    },
    {
        "name": "prefix_execution",
        "path": MODULE_CONTRACT,
        "target": "module_contract_tests",
        "test": "checks_module_with_global_function_calls",
        "old": "            |_| eval_typed_module_declaration(&typed, index),",
        "new": "            |declaration| crate::eval::eval_typed(declaration),",
        "expected": "checks_module_with_global_function_calls",
    },
    {
        "name": "body_contract_check",
        "path": MODULE_CONTRACT,
        "target": "module_contract_tests",
        "test": "rejects_false_body_ensure",
        "old": "        &typed.body,\n        bound.body,",
        "new": "        &typed.body,\n        &crate::contract::Contract {\n"
        "            name: bound.body.name.clone(),\n"
        "            parameter: None,\n"
        "            require: crate::contract::ContractExpr::Bool(true),\n"
        "            ensure: crate::contract::ContractExpr::Bool(true),\n"
        "        },",
        "expected": "rejects_false_body_ensure",
    },
    {
        "name": "module_digest_comparison",
        "path": MODULE_CERTIFICATE,
        "target": "module_certificate_tests",
        "test": "rejects_digest_tampering",
        "old": "    if certificate.typed_ir_digest != expected.typed_ir_digest {",
        "new": "    if false && certificate.typed_ir_digest != expected.typed_ir_digest {",
        "expected": "rejects_digest_tampering",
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
    paths = (CONTRACT, MODULE_CONTRACT, MODULE_CERTIFICATE)
    originals = {path: path.read_bytes() for path in paths}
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
            print(f"M2_17_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError("Rust source restoration hash mismatch")

    for target, expected in (
        ("module_contract_tests", "14 passed"),
        ("module_certificate_tests", "7 passed"),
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

    print("M2_17_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
