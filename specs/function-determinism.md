# M2.32 first-order function determinism

## Purpose

M2.32 proves output determinism for the first-order `F*` machine and big-step
semantics. It keeps `FStep`, `FLetClean`, and `FEval` unchanged.

The previous attempt failed because dependent pattern matching compared two
cleanup proofs with identical implicit resource IDs, which AnTT rejects without
axiom K. M2.32 avoids that shape: cleanup outputs are related to canonical
computational projections, and step determinism is derived from a total
deterministic interpreter rather than by comparing two `FStep` proofs.

## Deterministic interpreter

```text
data FStepResult where
  fs-step : List BEvent → FConfig → FStepResult
  fs-stuck : FStepResult

fStepF : FConfig → FStepResult

fStepFComplete :
  FStep config events next →
  Id FStepResult (fStepF config) (fs-step events next)
```

`fStepF` mirrors every `FStep` constructor using total slot lookup and boolean
guards. Cleanup uses `fCleanLegalB`, `fCleanEvents`, and `fCleanFinal`.
`fStepFComplete` proves that every inductive step is accepted with exactly the
same events and successor configuration.

## Theorems

```text
fStepDeterministic :
  FStep before events1 after1 → FStep before events2 after2 →
  Id (List BEvent) events1 events2 × Id FConfig after1 after2

fStepsTerminalDeterministic :
  FSteps config events1 final1 → FSteps config events2 final2 →
  FTerminal final1 → FTerminal final2 →
  Id (List BEvent) events1 events2 × Id FConfig final1 final2

fEvalDeterministic :
  FEval bindings ctx expr state events1 ctx1 value1 final1 →
  FEval bindings ctx expr state events2 ctx2 value2 final2 →
  Id (List BEvent) events1 events2 ×
  Id (List FSlot) ctx1 ctx2 ×
  Id FValue value1 value2 ×
  Id BState final1 final2
```

Unqualified `FSteps` determinism is false: a configuration has both a zero-step
nil-event run and a one-step nil-event run. The terminal theorem excludes that
ambiguity by requiring both endpoints to be terminal.

## Proof method

- `fAtUnique` and `fLetBindingUnique` handle static/runtime lookup uniqueness.
- `fSlotValueF` / `fValueSlotF` computational accessors derive value and slot
  uniqueness from option equality.
- `fBaseBindingFComplete` derives base-binding uniqueness without comparing
  base-type proofs.
- `fLetCleanOutputSpec` relates each cleanup proof to canonical events/final
  state; `fLetCleanDeterministic` follows by transitivity.
- `fStepFComplete` accepts every inductive step with its exact output.
- `fStepDeterministic` compares the two `fStepF` results.
- `fStepNotTerminal` uses `fStepFComplete` to contradict a step from a terminal
  configuration.
- `fStepsTerminalDeterministic` inducts on the first run and uses
  `fStepNotTerminal` for nil/cons cases.
- `fEvalDeterministic` composes `fEvalSteps`, terminal-run determinism, and
  computational `FConfig` accessors.

## Non-vacuity

Required probes:

- one-step copy, owned move/delete, let-value, let-body cleanup, apply
  argument/return, and both if branches;
- terminal zero-step and one-step determinism instances;
- `FCopyableSlot (fs-owned id) → ⊥` and `FDifferent id (fv-handle id) → ⊥`;
- identity and cleanup-heavy `FEval` determinism instances;
- retention of the raw ill-typed lambda-body probe as the operational/static
  typing boundary.

## Proof boundary

Proved in M2.32: deterministic `fStepF` completeness, one-step output
determinism, terminal-run output determinism, and big-step output determinism.

Deferred: Rust/frontend failure correspondence, proof irrelevance or uniqueness of typing/cleanup
derivations, static residual executability/progress, unrestricted typed reverse
reflection, termination, raw error unwind, terminal
accounting/leak freedom, Rust mirror correctness, Typed Core/source translation,
canonical proof emission, certificates, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence.

M2.38 adds typed computed-step soundness and computed-run adequacy; see
`specs/function-computed-step-soundness.md`. Unrestricted raw soundness and
Rust/frontend failure correspondence remain deferred.
