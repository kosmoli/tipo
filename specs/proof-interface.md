# M2.10 proof interface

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

M2.10 adds structural borrow-aware lowering. `BorrowLower` follows `BExpr`
shape and `borrowLowerTraceSafe` proves that every lowering yields a safe
trace. The checker regenerates the concrete lowering proof from authoritative
Typed Core and contract, requires byte-identical source, and verifies the
receipt. See `specs/borrow-lowering.md`.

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

## Expression lowering

```text
Lower ctx e s ops v sf ctx' -> WellTypedFrom s ops sf
CoveredLower ctx e s ops v sf ctx' ->
  WellTypedFrom s ops sf × LiveRVal v sf × Accounted ...
```

`CoveredLower` carries an input and output accounting certificate. Closed
certified lowerings execute successfully, produce live results, and account for
every allocated ID as deleted or returned. `omittedDropNoContract` machine-checks
that an alloc-only lowering of `(let ((h (new-handle))) (unit))` cannot satisfy
the contract.

The contract is proved for a minimal expression language. It does not prove the
Rust lowering, functions, borrows, raw errors, or lowering uniqueness.

## M2.2 derivation checker

The implemented certificate is a digest-and-obligation commitment. The checker
does not trust a submitted Ownership IR; it lowers the authoritative Typed Core
again and compares digests and coverage. See `specs/certificate.md` for the
schema, rejection order, CLI, and current `Satisfies` limitation.

The checker accepts the obligation set `WellTyped`, `OwnershipSafe`,
`BorrowSafe`, `EffectSafe`, `LoweringCovered`, and `Satisfies`. A successful
report binds the external contract and sets `specification_satisfied=true` for
the closed-expression fragment. See `specs/contracts.md`.

The abstract theorem `programCorrectSemanticSafety` connects `CoveredLower`
and `RawRuns` to `SemanticSafety`, which carries no-duplicate-free evidence,
result liveness, and terminal accounting. See `specs/semantic-safety.md`.

## Scope boundary

The AnTT development proves an abstract allocation/free machine and the minimal
expression-lowering contract. M2.4 adds the abstract
`ProgramCorrect -> SemanticSafety` connection and executable proof erasure, but
does not prove the Rust derivation checker, quantified function contracts,
module certificates, C backend erasure, the macro expander, code generation, the
external AnTT facade, full-language canonical correspondence, raw borrow
executability, or borrow-lowering result accounting.
