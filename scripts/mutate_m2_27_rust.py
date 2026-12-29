#!/usr/bin/env python3
"""Mutation-check M2.27 proof-core receipt binding guards."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
RECEIPT = ROOT / "crates/tipo-core/src/proof_core_receipt.rs"
CERTIFICATE = ROOT / "crates/tipo-core/src/proof_core_certificate.rs"
CLI = ROOT / "protos/reference-interpreter/src/main.rs"

CORE_TEST = "proof_core_receipt_tests"
CLI_TEST = "cli_proof_core_receipt_emit_check_and_tamper"

MUTATIONS = [
    (
        "theorem_name_guard",
        [(RECEIPT, "if receipt.theorem_name != PROOF_CORE_RECEIPT_THEOREM {", "if false {")],
        "receipt_rejects_wrong_theorem_name_and_product_type",
        False,
    ),
    (
        "source_digest_guard",
        [(RECEIPT, "if receipt.source_digest != digest(source.as_bytes()) {", "if false {")],
        "receipt_rejects_swapped_certificate_and_tampered_digests",
        False,
    ),
    (
        "theorem_type_guard",
        [
            (
                RECEIPT,
                "if !proof_core_receipt_theorem_type_matches(certificate, &receipt.theorem_type)? {",
                "if false {",
            )
        ],
        "receipt_rejects_wrong_theorem_name_and_product_type",
        False,
    ),
    (
        "theorem_type_digest_guard",
        [
            (
                RECEIPT,
                "if receipt.theorem_type_digest != digest(receipt.theorem_type.as_bytes()) {",
                "if false {",
            )
        ],
        "receipt_rejects_swapped_certificate_and_tampered_digests",
        False,
    ),
    (
        "certificate_guard_combined",
        [
            (
                RECEIPT,
                "let report = check_proof_core_certificate(&binding.certificate)\n        .map_err(ProofCoreReceiptError::Certificate)?;",
                "let report = ProofCoreCertificateReport { step_count: 0, event_count: 0 };",
            ),
            (
                CERTIFICATE,
                "check_proof_core_certificate(certificate)?;",
                "let _ = certificate;",
            ),
        ],
        "receipt_rejects_tampered_certificate",
        False,
    ),
    (
        "receipt_reverification",
        [
            (
                RECEIPT,
                "verify_antt_receipt(\n        config,\n        &source,\n        PROOF_CORE_RECEIPT_THEOREM,\n        &binding.receipt,\n    )\n    .map_err(map_antt_error)?;",
                "let _ = (config, &source, PROOF_CORE_RECEIPT_THEOREM, &binding.receipt);",
            )
        ],
        "receipt_rejects_tampered_counts_and_checker_identity",
        False,
    ),
    (
        "theorem_type_normalizer_accept_all",
        [
            (
                RECEIPT,
                "Ok(\n        normalize_theorem_type(&proof_core_receipt_theorem_type(certificate)?)\n            == normalize_theorem_type(actual),\n    )",
                "let _ = (certificate, actual);\n    Ok(true)",
            )
        ],
        "generation_rejects_decoy_theorem_type_from_facade",
        False,
    ),
    (
        "cli_receipt_verification_bypass",
        [
            (
                CLI,
                "verify_proof_core_certificate_receipt(&base_proof, &binding, &antt_config_from_env())\n            .map_err(|error| format!(\"proof-core receipt verification failed: {error}\"))?;",
                "let _ = (&base_proof, &binding, antt_config_from_env());",
            )
        ],
        CLI_TEST,
        True,
    ),
]


def run(command: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(command, cwd=ROOT, text=True, capture_output=True, check=False)


def main() -> int:
    paths = [RECEIPT, CERTIFICATE, CLI]
    originals = {path: path.read_bytes() for path in paths}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}

    baseline = run(["cargo", "test", "-p", "tipo-core", "--test", CORE_TEST])
    if baseline.returncode != 0 or "8 passed" not in baseline.stdout:
        raise RuntimeError(f"core baseline failed:\n{baseline.stdout}\n{baseline.stderr}")
    baseline_cli = run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-reference-interpreter",
            "--test",
            "cli",
            CLI_TEST,
            "--",
            "--exact",
        ]
    )
    if baseline_cli.returncode != 0 or "1 passed" not in baseline_cli.stdout:
        raise RuntimeError(f"CLI baseline failed:\n{baseline_cli.stdout}\n{baseline_cli.stderr}")

    for name, replacements, test_name, is_cli in MUTATIONS:
        mutated = {path: originals[path].decode() for path in paths}
        for path, old, new in replacements:
            if mutated[path].count(old) != 1:
                raise RuntimeError(f"{name}: mutation anchor count is not one in {path}")
            mutated[path] = mutated[path].replace(old, new, 1)
        try:
            for path, text in mutated.items():
                path.write_text(text)
            if is_cli:
                command = [
                    "cargo",
                    "test",
                    "-p",
                    "tipo-reference-interpreter",
                    "--test",
                    "cli",
                    test_name,
                    "--",
                    "--exact",
                ]
            else:
                command = [
                    "cargo",
                    "test",
                    "-p",
                    "tipo-core",
                    "--test",
                    CORE_TEST,
                    test_name,
                    "--",
                    "--exact",
                ]
            result = run(command)
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{name}: mutation was accepted")
            if test_name not in output or "FAILED" not in output:
                raise RuntimeError(f"{name}: unexpected failure:\n{output}")
            print(f"M2_27_RUST_MUTATION_{name.upper()}=EXPECTED_RED")
        finally:
            for path, data in originals.items():
                path.write_bytes(data)
                if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                    raise RuntimeError("restoration hash mismatch")

    restored = run(["cargo", "test", "-p", "tipo-core", "--test", CORE_TEST])
    if restored.returncode != 0 or "8 passed" not in restored.stdout:
        raise RuntimeError(f"restored core tests failed:\n{restored.stdout}\n{restored.stderr}")
    print("M2_27_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
