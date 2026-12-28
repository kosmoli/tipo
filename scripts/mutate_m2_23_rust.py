#!/usr/bin/env python3
"""Mutation-check M2.23 Rust effect IR and certificate closure."""

from __future__ import annotations

import hashlib
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]
EFFECT = ROOT / "crates/tipo-core/src/effect_ir.rs"
CERTIFICATE = ROOT / "crates/tipo-core/src/certificate.rs"
SAFETY = ROOT / "crates/tipo-core/src/safety.rs"
MODULE = ROOT / "crates/tipo-core/src/module_certificate.rs"

MUTATIONS = [
    {
        "name": "allocation_guard",
        "file": EFFECT,
        "target": "effect_ir_tests",
        "test": "event_coverage_accepts_only_matching_internal_events",
        "old": "            TraceEvent::Allocate(_) => self.allocate,",
        "new": "            TraceEvent::Allocate(_) => false,",
    },
    {
        "name": "allocation_inference",
        "file": EFFECT,
        "target": "effect_ir_tests",
        "test": "resource_operations_set_exact_summary_flags",
        "old": "        TypedExprKind::NewHandle => EffectSummary {\n            allocate: true,",
        "new": "        TypedExprKind::NewHandle => EffectSummary {\n            allocate: false,",
    },
    {
        "name": "effect_digest",
        "file": EFFECT,
        "target": "effect_ir_tests",
        "test": "effect_digest_is_stable_and_sensitive",
        "old": "    hasher.finalize().into()",
        "new": "    let _ = hasher;\n    [0u8; 32]",
    },
    {
        "name": "certificate_effect_guard",
        "file": CERTIFICATE,
        "target": "effect_ir_tests",
        "test": "certificate_rejects_effect_digest_and_theorem_tampering",
        "old": "    if certificate.effect_ir_digest != effect_ir_digest {\n"
        "        return Err(CertificateError::EffectIrDigestMismatch);\n"
        "    }\n",
        "new": "",
    },
    {
        "name": "certificate_theorem_guard",
        "file": CERTIFICATE,
        "target": "effect_ir_tests",
        "test": "certificate_rejects_effect_digest_and_theorem_tampering",
        "old": "    if certificate.theorem != CERTIFICATE_THEOREM {\n"
        "        return Err(CertificateError::TheoremMismatch);\n"
        "    }\n",
        "new": "",
    },
    {
        "name": "module_effect_guard",
        "file": MODULE,
        "target": "effect_ir_tests",
        "test": "module_certificate_rejects_effect_digest_tampering",
        "old": "    if certificate.effect_ir_digest != expected.effect_ir_digest {\n"
        "        return Err(ModuleCertificateError::EffectIrDigestMismatch);\n"
        "    }\n",
        "new": "",
    },
    {
        "name": "semantic_safety_effect",
        "file": SAFETY,
        "target": "m2_4_safety_tests",
        "test": "semantic_safety_projection_rejects_corrupted_evidence",
        "old": "            && self.specification_satisfied\n            && self.effect_safe",
        "new": "            && self.specification_satisfied",
    },
    {
        "name": "erasure_effect_digest",
        "file": SAFETY,
        "target": "m2_4_safety_tests",
        "test": "erasure_preserves_computational_evidence",
        "old": "        effect_ir_digest: correct.report.effect_ir_digest,",
        "new": "        effect_ir_digest: [0; 32],",
    },
    {
        "name": "binding_effect_guard",
        "file": CERTIFICATE,
        "target": "antt_binding_tests",
        "test": "tampered_binding_effect_digest_is_rejected",
        "old": "        || binding.effect_ir_digest != correct.report.effect_ir_digest\n",
        "new": "",
    },
]


def run_test(mutation: dict[str, str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [
            "cargo",
            "test",
            "-p",
            "tipo-core",
            "--test",
            mutation["target"],
            mutation["test"],
            "--",
            "--exact",
        ],
        cwd=ROOT,
        text=True,
        capture_output=True,
        check=False,
    )


def main() -> int:
    paths = sorted({mutation["file"] for mutation in MUTATIONS})
    originals = {path: path.read_bytes() for path in paths}
    hashes = {path: hashlib.sha256(data).hexdigest() for path, data in originals.items()}
    for mutation in MUTATIONS:
        path = mutation["file"]
        source = originals[path].decode()
        baseline = run_test(mutation)
        if baseline.returncode != 0 or "1 passed" not in baseline.stdout:
            raise RuntimeError(
                f"baseline {mutation['test']} failed:\n"
                f"{baseline.stdout}\n{baseline.stderr}"
            )
        if source.count(mutation["old"]) != 1:
            raise RuntimeError(f"{mutation['name']}: mutation anchor count is not one")
        mutated = source.replace(mutation["old"], mutation["new"], 1).encode()
        if mutated == originals[path]:
            raise RuntimeError(f"{mutation['name']}: mutation did not change the source")
        try:
            path.write_bytes(mutated)
            result = run_test(mutation)
            output = result.stdout + result.stderr
            if result.returncode == 0:
                raise RuntimeError(f"{mutation['name']}: mutation was accepted")
            if "panicked" not in output or mutation["test"] not in output:
                raise RuntimeError(f"{mutation['name']}: unexpected failure:\n{output}")
            print(f"M2_23_RUST_MUTATION_{mutation['name'].upper()}=EXPECTED_RED")
        finally:
            path.write_bytes(originals[path])
            if hashlib.sha256(path.read_bytes()).hexdigest() != hashes[path]:
                raise RuntimeError(f"{path.name} restoration hash mismatch")

    for mutation in MUTATIONS:
        restored = run_test(mutation)
        if restored.returncode != 0 or "1 passed" not in restored.stdout:
            raise RuntimeError(
                f"restored {mutation['test']} failed:\n"
                f"{restored.stdout}\n{restored.stderr}"
            )
    print("M2_23_RUST_MUTATIONS=PASS")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
