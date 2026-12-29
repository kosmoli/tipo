# M2.24 certificate and derivation checker

## Trust model

The generator is untrusted. A certificate contains only digests, environment
identities, a theorem label, and a proof-obligation list; it does not contain a
trusted lowering or coverage proof.

The checker recomputes every accepted artifact from the authoritative input
and external contract. Expression CLI entry points parse and resolve source,
then re-run typechecking through the resolved-input wrappers:

```text
typed digest
canonical Effect IR
Effect IR digest
canonical Ownership IR
cleanup coverage
Ownership IR digest
coverage digest
execution trace replay and terminal validation
contract require/ensure satisfaction
```

A certificate never selects its own specification or environment. `Env` is a
commitment DTO with no `Default`; production callers supply the commitment from
`AuthorityBundle::resolve`. See `specs/authority-input.md`.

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
    effect_ir_digest: Digest,
    ownership_ir_digest: Digest,
    coverage_digest: Digest,
    env: Env,
    obligations: Vec<ProofObligation>,
    theorem: String,
}
```

`ProofObligation` contains `WellTyped`, `OwnershipSafe`, `BorrowSafe`,
`EffectSafe`, `LoweringCovered`, and `Satisfies`. M2.23 moves the expression
certificate to version 2 and the theorem label to `DerivationCorrect/2`.
`EffectSafe` is no longer only a label: the checker recomputes the conservative
`EffectIr` from authoritative Typed Core and compares its domain-separated
digest. See `specs/effect-ir.md`.

## Generator

`generate_certificate` performs canonical lowering and coverage.
`generate_certificate_resolved` and `check_certificate_resolved` re-run
`check_resolved` before delegating to the typed-level checker. Typed-level APIs
remain low-level trusted-input helpers.
`forge_certificate` is an explicit test/CLI utility that can produce:

- omitted-drop lowering;
- tampered lowering;
- forged coverage digest;
- tampered Effect IR digest;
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
6. theorem-label mismatch;
7. Typed IR digest mismatch;
8. Effect IR digest mismatch;
9. canonical coverage failure;
10. Ownership IR digest mismatch;
11. coverage digest mismatch;
12. execution validation failure;
13. contract satisfaction failure.

A successful report states `specification_bound=true` and
`specification_satisfied=true`. Satisfaction is currently limited to closed
expressions; see `specs/contracts.md`.

`check_program_correct` retains the full evidence as `ProgramCorrect`.
`verify_erasure` requires an explicit environment commitment, removes proof-layer
fields, re-executes the authoritative program, and requires identical
computational commitments; see `specs/semantic-safety.md`.

M2.13 adds a required `BRawRuns` proof to
`CommittedBorrowLowerSemanticSafety`. The checker regenerates the structural
lowering and verifies the receipt against the exact source. Concrete
`tipoBorrowAccountedEvidence` remains as a cross-check. See
`specs/borrow-raw-execution.md`.

## CLI

```sh
tipo authority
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
that borrow-aware lowering has raw executability.
