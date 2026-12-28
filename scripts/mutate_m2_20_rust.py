#!/usr/bin/env python3
"""Mutation-check M2.20 Rust continuation semantics."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
SOURCE = ROOT / "crates/tipo-core/src/proof_core.rs"
TEST = "continuation_returns_preserve_rust_context_semantics"

MUTATIONS = [
    {
        "name": "borrowed_owner_cleanup",
        "old": "        | (ProofSlot::Deleted(_), _) => Ok((Vec::new(), state.clone())),",
        "new": "        | (ProofSlot::Deleted(_), _)\n"
        "        | (ProofSlot::BorrowedOwner(_), _) => Ok((Vec::new(), state.clone())),",
    },
    {
        "name": "let_body_saved_context",
        "old": "                ProofCont::LetBody { .. } => {\n"
        "                    let Some((slot, actual_outer)) = ctx.split_first() else {\n"
        "                        return Err(ProofStepError::InvalidContext);\n"
        "                    };\n"
        "                    let (events, next) = let_clean(slot, value, state)?;\n"
        "                    Ok((\n"
        "                        events,\n"
        "                        ProofConfig::Done {\n"
        "                            ctx: actual_outer.to_vec(),",
        "new": "                ProofCont::LetBody { ctx: outer, .. } => {\n"
        "                    let Some((slot, actual_outer)) = ctx.split_first() else {\n"
        "                        return Err(ProofStepError::InvalidContext);\n"
        "                    };\n"
        "                    let (events, next) = let_clean(slot, value, state)?;\n"
        "                    Ok((\n"
        "                        events,\n"
        "                        ProofConfig::Done {\n"
        "                            ctx: outer.clone(),",
    },
    {
        "name": "begin_current_context",
        "old": "                ProofCont::Begin { ctx: outer, body } => {\n"
        "                    let (events, next) = discard_value(value, state)?;\n"
        "                    Ok((\n"
        "                        events,\n"
        "                        ProofConfig::Eval {\n"
        "                            ctx: outer.clone(),",
        "new": "                ProofCont::Begin { ctx: outer, body } => {\n"
        "                    let (events, next) = discard_value(value, state)?;\n"
        "                    Ok((\n"
        "                        events,\n"
        "                        ProofConfig::Eval {\n"
        "                            ctx: ctx.clone(),",
    },
    {
        "name": "if_branch_selection",
        "old": "                            expr: if *condition {\n"
        "                                then_expr.clone()\n"
        "                            } else {\n"
        "                                else_expr.clone()\n"
        "                            },",
        "new": "                            expr: if *condition {\n"
        "                                else_expr.clone()\n"
        "                            } else {\n"
        "                                then_expr.clone()\n"
        "                            },",
    },
    {
        "name": "borrow_identity_guard",
        "old": "                    if actual_resource != resource\n"
        "                        || actual_loan != loan\n"
        "                        || actual_inner != inner_outer\n"
        "                    {",
        "new": "                    if actual_inner != inner_outer {",
    },
]


def run_test() -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            "proof_core_oracle_tests",
            TEST,
            "--",
            "--exact",
        ],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    original = SOURCE.read_bytes()
    original_hash = hashlib.sha256(original).hexdigest()
    source = original.decode()
    for mutation in MUTATIONS:
        baseline = run_test()
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline {TEST} failed:\n{baseline.stdout}\n{baseline.stderr}"
            )
        if source.count(mutation["old"]) != 1:
            raise RuntimeError(f"{mutation['name']}: mutation anchor count is not one")
        mutated = source.replace(mutation["old"], mutation["new"], 1).encode()
        if mutated == original:
            raise RuntimeError(f"{mutation['name']}: mutation did not change the source")
        try:
            SOURCE.write_bytes(mutated)
            result = run_test()
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']}: mutation was accepted")
            if "panicked" not in output or "assertion" not in output:
                raise RuntimeError(f"{mutation['name']}: unexpected failure:\n{output}")
            print(f"M2_20_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            SOURCE.write_bytes(original)
            if hashlib.sha256(SOURCE.read_bytes()).hexdigest() != original_hash:
                raise RuntimeError("proof-core restoration hash mismatch")

    restored = run_test()
    if restored.returncode != 0 or "1 passed" not in restored.stdout:
        raise RuntimeError(
            f"restored proof-core failed:\n{restored.stdout}\n{restored.stderr}"
        )
    print("M2_20_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
