# M2.11 certificate and derivation checker

## Trust model

The generator is untrusted. A certificate contains only digests, environment
identities, a theorem label, and a proof-obligation list; it does not contain a
trusted lowering or coverage proof.

The checker recomputes every accepted artifact from the authoritative Typed
Core and external contract:

```text
typed digest
canonical Ownership IR
cleanup coverage
Ownership IR digest
coverage digest
execution trace replay and terminal validation
contract require/ensure satisfaction
```

A certificate never selects its own specification or environment.

## Schema

```rust
struct Env {
    dependency_digest: Digest,
    semantics_version: Digest,
    axiom_set: Digest,
    kernel_configuration: Digest,
}

struct Certificate {
    version: u32,
    declaration_id: u64,
    specification_name: String,
    specification_digest: Digest,
    typed_ir_digest: Digest,
    ownership_ir_digest: Digest,
    coverage_digest: Digest,
    env: Env,
    obligations: Vec<ProofObligation>,
    theorem: String,
}
```

`ProofObligation` contains `WellTyped`, `OwnershipSafe`, `BorrowSafe`,
`EffectSafe`, `LoweringCovered`, and `Satisfies`.

## Generator

`generate_certificate` performs canonical lowering and coverage.
`forge_certificate` is an explicit test/CLI utility that can produce:

- omitted-drop lowering;
- tampered lowering;
- forged coverage digest;
- wrong environment;
- missing obligation.

The generator is never consulted by the checker.

## Checker

`check_certificate` rejects, in order:

1. unsupported certificate version;
2. environment mismatch;
3. specification name mismatch;
4. specification digest mismatch;
5. missing, duplicate, or unexpected proof obligations;
6. Typed IR digest mismatch;
7. canonical coverage failure;
8. Ownership IR digest mismatch;
9. coverage digest mismatch;
10. execution validation failure;
11. contract satisfaction failure.

A successful report states `specification_bound=true` and
`specification_satisfied=true`. Satisfaction is currently limited to closed
expressions; see `specs/contracts.md`.

`check_program_correct` retains the full evidence as `ProgramCorrect`.
`verify_erasure` removes proof-layer fields, re-executes the authoritative
program, and requires identical computational commitments; see
`specs/semantic-safety.md`.

M2.11 extends `tipoBorrowLowerSemanticSafety` with result liveness and
concrete terminal accounting evidence. The checker regenerates the structural
lowering and accounting proof from authoritative Typed Core and contract, then
verifies the receipt against that exact source. See
`specs/borrow-liveness-accounting.md`.

## CLI

```sh
tipo certify program.scm contract.scm
tipo verify program.scm certificate.json contract.scm
tipo forge program.scm contract.scm --kind omit-drop
tipo verify-erasure program.scm certificate.json contract.scm
tipo certify program.scm contract.scm --antt-proof proof.antt --theorem name
tipo verify program.scm certificate.json contract.scm --antt-proof proof.antt --theorem name
tipo verify-erasure program.scm certificate.json contract.scm --antt-proof proof.antt --theorem name
tipo certify program.scm contract.scm --correspondence --base-proof base.antt --theorem tipoSemanticSafety
tipo verify program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoSemanticSafety
tipo verify-erasure program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoSemanticSafety
tipo emit-borrow-correspondence-proof program.scm contract.scm base.antt
tipo certify program.scm contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
tipo verify program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
tipo verify-erasure program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
tipo emit-borrow-lowering-proof program.scm contract.scm base.antt
tipo certify program.scm contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
tipo verify program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
tipo verify-erasure program.scm certificate.json contract.scm --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
```

## Proof boundary

The independent checker is executable and mutation-tested, not proved in AnTT.
The AnTT `CoveredLower` theorem supplies the abstract contract that certified
lowerings must satisfy, but M2.9 does not prove that the Rust checker implements
that contract, that every source program has a certificate, that closed
expression satisfaction generalizes to function contracts, that proof erasure
verifies a C backend, that the canonical encoder covers the full language, or
that borrow-aware lowering has raw executability or a general
accounting-preservation theorem.
