# M1.3 proof interface

## Top-level checker interface

```text
check_certificate(env, program, spec, cert) = true
    -> ProgramCorrect(env, program, spec)
```

`spec` is authoritative input supplied outside the certificate. A certificate
cannot choose or weaken its own specification.

## ProgramCorrect

```text
ProgramCorrect(env, program, spec) :=
    WellTyped(env, program)
  ∧ OwnershipSafe(env, program)
  ∧ BorrowSafe(env, program)
  ∧ EffectSafe(env, program)
  ∧ Satisfies(env, program, spec)
```

## Frozen data shapes

```rust
struct Env {
    dependencies: Digest,
    semantics_version: Digest,
    axiom_set: Digest,
    kernel_configuration: Digest,
}

struct Certificate {
    declaration_id: DeclId,
    specification_digest: Digest,
    resolved_dependencies: Digest,
    typed_ir_digest: Digest,
    effect_ir_digest: Digest,
    ownership_ir_digest: Digest,
    semantics_version: Digest,
    axiom_set_digest: Digest,
    kernel_configuration: Digest,
    theorem: TheoremId,
}

enum ProofObligation {
    WellTyped,
    OwnershipSafe,
    BorrowSafe,
    EffectSafe,
    Satisfies,
}
```

M1.3 does not implement the certificate checker. It freezes the interface and
keeps the abstract resource-machine soundness theorem unchanged while adding
lexical function evaluation, runtime type validation, and stronger AnTT state
invariants.

## M0.2 theorem

```text
WellTypedFrom s ops final ->
RawRuns ops s outcome ->
Finished outcome final × NoDuplicateDeleteFrom s.deleted (runTrace run)
```

`ResourceSafe trace` is `NoDuplicateDeleteFrom nil trace`. The raw semantics can
fail. The executable model additionally rejects use-after-free,
delete/move-while-borrowed, use-after-move, invalid-read, and
use-after-borrow-end events.

## Scope boundary

The AnTT development proves an abstract allocation/deletion machine. It does
not yet prove the Rust checker, source-to-IR lowering, macro expander,
certificate checker, or C backend.
