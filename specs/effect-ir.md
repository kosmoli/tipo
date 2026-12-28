# M2.23 effect IR and certificate closure

## Purpose

M2.23 replaces the nominal `EffectSafe` obligation with a computed effect
summary for the current resource fragment, binds its digest through expression
and module certificates, and proves abstract effect-coverage soundness in AnTT.

This milestone does not introduce IO/ST semantics. It proves a closed-world
property: the current event alphabet is internal, and every committed run is
covered by the effect summary computed from authoritative Typed Core.

## Rust effect IR

```rust
pub const EFFECT_IR_VERSION: u32 = 1;

pub struct EffectSummary {
    pub allocate: bool,
    pub move_owned: bool,
    pub delete: bool,
    pub drop: bool,
    pub borrow_start: bool,
    pub borrow_end: bool,
    pub borrow_read: bool,
}

pub struct EffectIr {
    pub version: u32,
    pub summary: EffectSummary,
}
```

`EffectIr::infer_expr` computes a conservative may-summary from `TypedExpr`:

- literals and variables: empty;
- `NewHandle`: `allocate`;
- `Move`: `move_owned`;
- `Delete`: `delete`;
- `Read`: `borrow_read`;
- `WithBorrow`: `borrow_start | borrow_end | body`;
- `Let`: `value | body | drop`;
- non-tail `Begin` operands: union of all operands plus `drop`;
- `If`: union of condition and both branches;
- `Lambda`: body plus `drop` for potential frame cleanup;
- `Apply`: function, argument, and `drop` for potential call cleanup.

`EffectIr::infer_module` unions declaration summaries in source order with the
body summary. Declaration order remains bound by the existing typed-module
digest.

`EffectSummary::allows` accepts only the matching internal event. Error events
and unknown external events are rejected. `effect_safe(summary, trace)` requires
every event to be allowed.

The digest is domain-separated:

```text
SHA-256("tipo-effect-ir/v2\0" || canonical_json({ version, summary }))
```

## Certificate schema v2

Expression and module certificates move to version 2. The expression theorem
label becomes `DerivationCorrect/2`; the module label becomes
`ModuleDerivationCorrect/2`.

New required fields:

- `Certificate.effect_ir_digest`
- `CertificateReport.effect_ir_digest`
- `AnttBinding.effect_ir_digest`
- `ErasedProgram.effect_ir_digest`
- `ModuleCertificate.effect_ir_digest`
- `ModuleCertificateReport.effect_ir_digest`
- `ErasedModule.effect_ir_digest`

`ProgramCorrect` and `ModuleCorrect` retain the canonical `EffectIr` used by the
checker. Generation and checking both derive it from authoritative Typed Core;
the certificate never supplies it.

The expression checker also validates the theorem label, closing the existing
gap where `Certificate.theorem` was generated but never compared.

`SemanticSafety` gains `effect_safe`, included in `all()` for expression and
module projections.

## AnTT effect model

```text
record EffectSummary where
  allocate : BBool
  moveOwned : BBool
  delete : BBool
  drop : BBool
  borrowStart : BBool
  borrowEnd : BBool
  borrowRead : BBool

data EffectEvent where
  internal-event : BEvent → EffectEvent
  external-event : EffectEvent

data EffectSafe : EffectSummary → List EffectEvent → Type 0
```

`effectSummaryOfExpr` mirrors the conservative Rust summary for the shared
proof-core fragment. `effectSummaryOfConfig` adds continuation cleanup effects:
let-body and begin continuations may drop, and borrow continuations may end a
loan.

Executable boolean checkers `effectSummaryAllowsB` and `effectEventsSafeB` are
proved sound against `EffectSafe`. Step coverage is discharged by the boolean
checker; `TSteps` coverage follows by induction and append.

The main theorem is:

```text
tClosedRunEffectSafe :
  TSteps (tc-eval nil expr bInitial nil) events final →
  EffectSafe (effectSummaryOfExpr expr) (liftEvents events)
```

A parallel `EffectCommitment` / `CommittedEffectSafety` artifact relation
requires commitment equality, typing, a complete run, lifted-event equality,
and effect-safety evidence. `effectCommitmentSound` projects the evidence.

## Non-vacuity

Required probes:

- empty trace under the empty summary;
- allocation under an allocating summary;
- delete, drop, borrow-start/end/read coverage;
- allocation rejected under the empty summary;
- `external-event` rejected under every summary;
- ill-typed delete cannot construct `CommittedEffectSafety`;
- tampered effect commitment cannot construct `CommittedEffectSafety`.

## Proof boundary

Proved in AnTT: the encoded conservative effect summary covers every encoded
`TSteps` run, and accepted effect artifacts imply `EffectSafe`.

Tested in Rust: effect inference, digest canonicalization, certificate and
binding tamper rejection, module aggregation, erasure preservation, and exact
event coverage.

Deferred: IO/ST typing and semantics, external effects, action ordering,
`runST`, regions, direct Rust correctness, authoritative dependency/spec/axiom
bundles, contract elaboration, and semantic receipt-to-program correspondence.
