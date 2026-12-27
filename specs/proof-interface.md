# M2.0 proof interface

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

M2.0 does not implement the certificate checker. It freezes the interface,
proves total raw execution for the unified free-operation machine, and requires
three-way trace/terminal/result consistency in checked execution.

## M0.2 theorem

```text
WellTypedFrom s ops final ->
RawRuns ops s outcome ->
Finished outcome final × NoDuplicateFreeFrom s.deleted (runTrace run)
```

`ResourceSafe trace` is `NoDuplicateFreeFrom nil trace`. `FreeKind` distinguishes
explicit delete from implicit drop, and `rawTotal` gives a raw execution for
every finite operation sequence. The executable model additionally rejects
use-after-free, delete/move/drop-while-borrowed, use-after-move, invalid-read,
and use-after-borrow-end events.

## Raw totality

```text
rawTotal : (ops : Ops) -> (s : State) ->
  (outcome : Outcome) × RawRuns ops s outcome
```

The proof uses decidable Nat equality and list membership. Invalid and duplicate
free operations produce explicit failing outcomes rather than leaving the raw
semantics stuck.

## Scope boundary

The AnTT development proves an abstract allocation/free machine. It does
not yet prove the Rust checker, source-to-IR lowering, macro expander,
certificate checker, or C backend.
