# M2.41 first-order function fuel-indexed run recorder

## Purpose

M2.41 defines a total fuel-indexed recorder for the repaired `F*` interpreter
and proves exact done/stuck/limit reflection.

The recorder is an abstract AnTT contract. It does not prove correspondence to
the Rust `proof_core::run` implementation.

## Loop order

```text
fRunF zero config = fr-limit (fr-init config)

fRunF (suc fuel) (fc-done bindings ctx value state nil) =
  fr-done (fr-init (fc-done bindings ctx value state nil))

fRunF (suc fuel) config =
  fRunStepCont config (fStepF config)
    (λ events next. fRunPrepend config events next (fRunF fuel next))
```

Consequences:

- zero fuel returns `limit` without a terminal check;
- positive fuel checks `Done/nil` before stepping;
- a successful step is recorded and recursion continues;
- `fs-stuck` returns `stuck` immediately;
- reaching terminal on the last permitted transition returns `limit`;
- being stuck at the start of the final permitted iteration returns `stuck`.

## Record and outcomes

```text
data FRunRecord : Type 0 where
  fr-init : FConfig → FRunRecord
  fr-cons : FConfig → List BEvent → FConfig → FRunRecord → FRunRecord

data FRunResult : Type 0 where
  fr-done : FRunRecord → FRunResult
  fr-stuck : FRunRecord → FRunResult
  fr-limit : FRunRecord → FRunResult
```

Accessors expose initial/current configuration, count, configuration history,
per-step events, and flattened events. Chronological event accumulation is
`append events (fRunEvents rest)`.

## Recorded steps

```text
data FComputedRecordedSteps :
  FConfig → FConfig → FRunRecord → Type 0 where
  fcrs-nil : FComputedRecordedSteps config config (fr-init config)
  fcrs-cons :
    Id FStepResult (fStepF before) (fs-step events mid) →
    FComputedRecordedSteps mid final tail →
    FComputedRecordedSteps before final (fr-cons before events mid tail)
```

The record's linked tail supplies the boundary configuration. No round-trip
claim is made for arbitrary malformed records.

## Result relation

```text
data FRunFRel : Nat → FConfig → FRunResult → Type 0 where
  frf-done :
    FComputedRecordedSteps config final run →
    FTerminal final → Below (fRunCount run) fuel →
    FRunFRel fuel config (fr-done run)

  frf-stuck :
    FComputedRecordedSteps config bad run →
    Below (fRunCount run) fuel →
    (FTerminal bad → Bottom) → FStepFails bad →
    FRunFRel fuel config (fr-stuck run)

  frf-limit :
    FComputedRecordedSteps config final run →
    Id Nat (fRunCount run) fuel →
    FRunFRel fuel config (fr-limit run)
```

Done/stuck require strict `Below`; limit uses exact count equality and has no
terminal or failure premise.

## Theorems

```text
fRunFSound :
  Id FRunResult (fRunF fuel config) result →
  FRunFRel fuel config result

fRunFCompleteRecorded :
  FComputedRecordedSteps config final run →
  FTerminal final → Below (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-done run)

fRunFComputedStuck :
  FComputedRecordedSteps config bad run →
  Below (fRunCount run) fuel →
  (FTerminal bad → Bottom) → FStepFails bad →
  Id FRunResult (fRunF fuel config) (fr-stuck run)

fRunFComputedLimit :
  FComputedRecordedSteps config final run →
  Id Nat (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-limit run)

fRunFComplete :
  FRunFRel fuel config result →
  Id FRunResult (fRunF fuel config) result
```

Semantic corollaries project recorded runs to `FSteps`, stuck runs to
`FStepFails`, and limit runs to exact count equality.

## Non-vacuity

Required probes:

- zero-fuel terminal and nonterminal configurations return `limit`;
- positive-fuel terminal returns zero-step `done`;
- one-step unit/new runs return `limit` at fuel 1 and `done` at fuel 2;
- immediate and prefixed stuck runs preserve the successful prefix;
- let-drop events remain `[allocate, drop]` in order;
- fuel truncation excludes future events;
- terminal reached at exact fuel exhaustion returns `limit`;
- stuck on the last permitted iteration returns `stuck`;
- 1023/1024 transition boundary shapes pin strict `Below` versus exact count;
- wrong event order, missing/duplicate events, and truncated stuck records are
  rejected.

## Proof boundary

Proved in M2.41: totality of `fRunF`, exact done/stuck/limit reflection, linked
record count/history/event projections, and conversion to `FSteps`.

Deferred: typing/safety/liveness conclusions from `fr-done`, error semantics
from payload-free `fr-stuck` beyond M2.40's separate `FStepFails`, unbounded
termination, a universal 1024-step success bound, Rust/frontend correspondence,
static executability, accounting, closures, globals, modules, recursion,
higher-order functions, borrows/effects, and remaining integer arithmetic/frontend `i64` correspondence.

M2.42 subsequently proves typed done-run `FEval` adequacy; see
`specs/function-run-adequacy.md`. M2.43 adds a tested Rust recorder mirror; see
`specs/rust-function-run-recorder.md`. Direct Rust/AnTT correctness remains
deferred.
