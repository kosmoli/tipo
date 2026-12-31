# M2.40 first-order function structured stuck reflection

## Purpose

M2.40 defines a structured failure judgment for the repaired deterministic
`fStepF` interpreter and proves exact stuck reflection in both directions.

`fs-stuck` is payload-free. M2.40 therefore keeps `FStepResult` unchanged and
indexes the failure judgment only by `FConfig`. Terminal stuck is represented
explicitly and separated from nonterminal failure.

## Public interface

```text
data FStepFailure : FConfig → Type 0
data FStepFails : FConfig → Type 0 where
  ff-already-done : FStepFails (fc-done bindings ctx value state nil)
  ff-failure : FStepFailure config → FStepFails config

fStepFStuckSound :
  Id FStepResult (fStepF config) fs-stuck → FStepFails config

fStepFStuckComplete :
  FStepFails config → Id FStepResult (fStepF config) fs-stuck
```

Both theorems are unconditional over raw configurations.

## Supporting predicates

- `FNoSlotAt index ctx`: no slot exists at the requested de Bruijn index.
- `FNoLetBinding ty` and `FNoValueSlot value binding`.
- `FNonBaseType`, `FNotOwnedSlot`, `FNonBoolValue`, `FNonFunctionValue`.
- `FFunctionSlotFailure`: non-base argument/result, uninferable body, or body
  result mismatch, in executable guard order.
- `FCleanupFailure`: dead resource or active loan, both requiring a different
  returned value.
- `FInvalidLetBodyTails`: binding-tail mismatch, or slot-tail mismatch after a
  successful binding-tail equality.
- `FApplyReturnBinding` and `FInvalidApplyReturnCtx`: exact singleton/base
  shape acceptance and five disjoint rejection cases.

## Nonterminal failure constructors

- Allocation: duplicate resource.
- Variable: unbound, invalid function slot, dead owned resource, moved slot,
  deleted slot.
- Move: unbound, not owned, dead resource.
- Delete: unbound, not owned, dead resource, active loan.
- Let return: no binding, value-slot mismatch.
- Let body: no bindings, no context, tail mismatch, cleanup failure.
- If return: non-boolean value.
- Apply function: non-function value.
- Apply argument: non-function saved value, non-base argument, value-slot
  mismatch.
- Apply return: invalid context shape, cleanup failure.

Later-failure constructors carry earlier successful evidence. This preserves
precedence: delete checks liveness before loans; let-body checks shape before
cleanup; cleanup checks same-handle keep before liveness and loans.

## Proof method

- Add evidence-preserving stuck inversions for option bind and boolean case.
- Reflect lookup, function-slot, value-slot, cleanup, tail-equality, and
  apply-return shape guards.
- Prove helper soundness/completeness first, then dispatch over `fStepF`.
- Invert one computed equality at a time; do not match typing, cleanup, or
  failure proofs against each other.

## Corollaries

```text
fStepFFailureOfStuckOfNotTerminal :
  Id FStepResult (fStepF config) fs-stuck →
  (FTerminal config → Bottom) → FStepFailure config

fStepFTerminalOfStuckOfNoFailure :
  Id FStepResult (fStepF config) fs-stuck →
  (FStepFailure config → Bottom) → FTerminal config

fStepFFailureNotStep :
  FStepFailure config → FStep config events next → Bottom
```

## Non-vacuity

Required probes:

- terminal done/nil and nonterminal done-with-continuation contrast;
- duplicate allocation from allocated and deleted history;
- unbound variable/move/delete at nonzero indices;
- every non-owned slot shape for move/delete;
- dead-unallocated, dead-deleted, active-loan, and dead-plus-active precedence;
- invalid function copy/let-value and valid counterparts;
- malformed let-body/apply-return shapes and cleanup failures;
- non-boolean if and non-function apply values;
- wrong-payload and wrong-precedence negative controls;
- same-handle keep, dead-handle value acceptance, and raw ill-typed lambda-body
  success controls.

## Proof boundary

Proved in M2.40: structured raw stuck soundness and completeness for the
repaired `F*` interpreter, terminal separation, and failure/step exclusion.

Deferred: Rust failure correspondence, frontend diagnostics, termination, raw
progress, reverse reflection, resource accounting, closures, globals, modules,
recursion, higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence.

M2.41 subsequently proves the abstract fuel-indexed run recorder; see
`specs/function-run-recorder.md`. M2.43 adds the tested Rust recorder mirror;
M2.44 adds the tested partial structured failure mirror described in
`specs/rust-function-failure-mirror.md`. Direct Rust/AnTT correctness remains
deferred.
