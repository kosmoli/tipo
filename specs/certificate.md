# M2.2 certificate and derivation checker

## Trust model

The generator is untrusted. A certificate contains only digests, environment
identities, a theorem label, and a proof-obligation list; it does not contain a
trusted lowering or coverage proof.

The checker recomputes every accepted artifact from the authoritative Typed
Core and external specification digest:

```text
typed digest
canonical Ownership IR
cleanup coverage
Ownership IR digest
coverage digest
execution trace replay and terminal validation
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
    specification_digest: Digest,
    typed_ir_digest: Digest,
    ownership_ir_digest: Digest,
    coverage_digest: Digest,
    env: Env,
    obligations: Vec<ProofObligation>,
    theorem: String,
}
```

`ProofObligation` currently contains `WellTyped`, `OwnershipSafe`,
`BorrowSafe`, `EffectSafe`, and `LoweringCovered`. `Satisfies` is deferred to
M2.3, when specification parsing and semantic binding are implemented.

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
3. specification digest mismatch;
4. missing, duplicate, or unexpected proof obligations;
5. Typed IR digest mismatch;
6. canonical coverage failure;
7. Ownership IR digest mismatch;
8. coverage digest mismatch;
9. execution validation failure.

A successful report states `specification_bound=true` and
`specification_satisfied=false`. The latter is deliberately honest: M2.2 binds
a specification digest but does not yet interpret the specification.

## CLI

```sh
tipo certify program.scm --spec <64-hex-digest>
tipo verify program.scm certificate.json --spec <64-hex-digest>
tipo forge program.scm --kind omit-drop --spec <64-hex-digest>
```

## Proof boundary

The independent checker is executable and mutation-tested, not proved in AnTT.
The AnTT `CoveredLower` theorem supplies the abstract contract that certified
lowerings must satisfy, but M2.2 does not prove that the Rust checker implements
that contract or that every source program has a certificate.
