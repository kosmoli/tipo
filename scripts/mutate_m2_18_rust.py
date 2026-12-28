#!/usr/bin/env python3
"""Mutation-check the M2.18 Rust canonical artifact guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
FULL = ROOT / "crates/tipo-core/src/full_correspondence.rs"
CONTRACT = ROOT / "crates/tipo-core/src/contract.rs"

MUTATIONS = [
    {
        "name": "lexical_binding_lookup",
        "path": FULL,
        "target": "full_correspondence_tests",
        "test": "rejects_unsupported_typed_forms",
        "old": "    locals\n"
        "        .iter()\n"
        "        .position(|candidate| *candidate == binding)\n"
        "        .ok_or(FullCorrespondenceError::UnboundGlobal(binding))",
        "new": "    let _ = locals;\n    Ok(0)",
        "expected": "rejects_unsupported_typed_forms",
    },
    {
        "name": "begin_folding",
        "path": FULL,
        "target": "full_correspondence_tests",
        "test": "bridges_literals_variables_let_begin_and_if",
        "old": "fn fold_begin(mut expressions: Vec<ProofExpr>) -> ProofExpr {\n"
        "    match expressions.pop() {\n"
        "        None => ProofExpr::Unit,\n"
        "        Some(last) => {\n"
        "            let mut folded = last;\n"
        "            while let Some(previous) = expressions.pop() {\n"
        "                folded = ProofExpr::Begin(Box::new(previous), Box::new(folded));\n"
        "            }\n"
        "            folded\n"
        "        }\n"
        "    }\n"
        "}",
        "new": "fn fold_begin(_expressions: Vec<ProofExpr>) -> ProofExpr {\n"
        "    ProofExpr::Unit\n"
        "}",
        "expected": "bridges_literals_variables_let_begin_and_if",
    },
    {
        "name": "witness_evidence_retention",
        "path": CONTRACT,
        "target": "module_contract_tests",
        "test": "retains_canonical_witness_call_evidence",
        "old": "            calls.push(ContractCallEvidence {\n"
        "                witness: witness.clone(),\n"
        "                call: call.clone(),\n"
        "            });",
        "new": "            let _ = (&witness, &call);",
        "expected": "retains_canonical_witness_call_evidence",
    },
    {
        "name": "module_source_comparison",
        "path": FULL,
        "target": "full_correspondence_tests",
        "test": "module_correspondence_source_regenerates_and_checks_with_real_antt",
        "old": "    if proof != expected {",
        "new": "    if false && proof != expected {",
        "expected": "module_correspondence_source_regenerates_and_checks_with_real_antt",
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
    paths = (FULL, CONTRACT)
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
            print(f"M2_18_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError("Rust source restoration hash mismatch")

    for target, expected in (
        ("full_correspondence_tests", "9 passed"),
        ("module_contract_tests", "14 passed"),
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

    print("M2_18_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
