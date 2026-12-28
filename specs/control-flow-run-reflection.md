# M2.20 control-flow and run-recorder reflection

## Purpose

M2.20 extends the M2.19 executable proof-core reflection from primitive steps
to the complete M2.14 small-step machine and adds a total fuel-indexed run
recorder.

The proved objects remain AnTT-encoded functions. The Rust `proof_core` mirror
is tested against the independent oracle and is not directly verified.

## Context relation repair

The previous `TStep` continuation constructors used one context variable for
both the saved lexical context and the current runtime context. That excluded
valid runs where a nested expression changed an outer slot's ownership state.

M2.20 separates these contexts in `t-step-let-value`, `t-step-let-body`,
`t-step-return-begin`, and the If-return constructors. The produced context
still follows the existing Rust semantics:

- Let-value binds into the saved outer context;
- LetBody restores the actual current tail;
- Begin/If returns evaluate with the saved outer context;
- Borrow-return keeps its exact borrowed-head/inner-context check and restores
  the saved outer context.

Rust behavior is unchanged except that LetBody cleanup now rejects a
`BorrowedOwner` slot, matching `TLetClean`. Valid typed runs are unaffected.

## Complete single-step reflection

`TStepError` gains `te-type-mismatch`, `te-duplicate-loan`, and
`te-invalid-context`. `tStepF` now covers every `TStep` constructor:

- Let/Begin/If/WithBorrow entry;
- Let value binding and LetBody cleanup;
- Begin temporary discard;
- If true/false return;
- Borrow return and context restoration;
- all M2.19 primitive cases.

The soundness statement is unchanged:

```text
tStepF config = ts-step events next → TStep config events next
```

Completeness retains the Rust duplicate-loan guard and therefore uses state
well-formedness:

```text
tStepFComplete :
  TStep config events next →
  TStateWellFormed (tConfigState config) →
  tStepF config = ts-step events next
```

The state premise supplies borrow-loan freshness. No typing, readiness, or
context-consistency premise is required for relation completeness.

## Run recorder

`TRunRecord` is a linked record corresponding to Rust `ProofRun`:

```text
tr-init config
tr-cons before events next rest
```

Accessors reconstruct initial/current configuration, configuration history,
per-step events, step count, and flattened events. `tRunF` is structural on
fuel and mirrors the Rust loop exactly:

- zero fuel returns `tr-limit` without a terminal check;
- positive fuel checks `Done` with an empty continuation first;
- a successful step is prepended and recursion continues;
- a stuck step returns `tr-stuck` with the recorded prefix;
- exhaustion returns `tr-limit` with the recorded prefix.

`TComputedRecordedSteps` records `tStepF` equalities; `TRecordedSteps` records
`TStep` derivations. The main theorems are:

```text
tRunFSound :
  tRunF fuel config = result → TRunFRel fuel config result

tRecordedStepsToSteps :
  TRecordedSteps config final record →
  TSteps config (tRunEvents record) final

tRunFCompleteRecorded :
  TComputedRecordedSteps config final record →
  TTerminal final →
  Below (tRunCount record) fuel →
  tRunF fuel config = tr-done record
```

Completeness for arbitrary `TRunFRel` results, including stuck and limit
records, remains deferred; successful recorded runs have the theorem above.

The Rust oracle pins the exact 1024-step boundary. AnTT zero-fuel and one-step
probes pin the loop's terminal-check order: a run that becomes terminal on the
last permitted transition still returns `tr-limit`.

## Proof boundary

AnTT proves soundness/completeness of the encoded step function, soundness of
the encoded run recorder, and completeness for successful recorded runs. Rust
cleanup alignment, the independent oracle, and the real `proof_core`
implementation remain tested, not proved.

Deferred:

- direct correctness of Rust source or its `u64`/`Vec` representation;
- error soundness/completeness as a separate relation;
- completeness for arbitrary stuck/limit run records;
- unbounded termination;
- Typed Core/frontend correspondence;
- Lambda/Apply, modules, effects, and backend artifacts.
