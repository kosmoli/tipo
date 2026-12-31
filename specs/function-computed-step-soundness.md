# M2.38 first-order function computed-step soundness

## Purpose

M2.38 proves soundness of the total deterministic interpreter `fStepF` for
execution-aware typed configurations and relates equality-indexed computed
runs to relational `FSteps` runs.

Unrestricted computed-success soundness is false for the raw interpreter:
ill-typed function-slot copy and function let-value can compute `fs-step`
without the body evidence required by `FStep`. M2.38 therefore keeps the
interpreter unchanged and states the theorem with an explicit `FConfigExec`
premise.

## One-step reflection

```text
fStepFSound :
  Id FStepResult (fStepF config) (fs-step events next) →
  FConfigExec config out → FStep config events next
```

The proof constructs the canonical relational step from `FConfigExec`, uses
`fStepFComplete` to align it with the supplied computed result, and transports
events and successor through `fStepPairInj`.

The existing converse remains:

```text
fStepFComplete :
  FStep config events next →
  Id FStepResult (fStepF config) (fs-step events next)
```

## Computed runs

```text
data FComputedSteps : FConfig → List BEvent → FConfig → Type 0 where
  fcsteps-nil : FComputedSteps config nil config
  fcsteps-cons :
    Id FStepResult (fStepF before) (fs-step first mid) →
    FComputedSteps mid second after →
    FComputedSteps before (append BEvent first second) after
```

Theorems:

```text
fStepsComputed :
  FSteps before events after → FComputedSteps before events after

fComputedStepsToStepsExec :
  FConfigExec before out → FComputedSteps before events after →
  FSteps before events after

fStepFConfigExecPreserve :
  FConfigExec before out →
  Id FStepResult (fStepF before) (fs-step events after) →
  FConfigExec after out

fComputedStepsPreserveConfigExec :
  FConfigExec before out → FComputedSteps before events after →
  FConfigExec after out
```

## Terminal / stuck characterization

Under `FConfigExec`, `fs-stuck` is exactly the terminal sentinel:

```text
fStepFConfigExecStuckTerminal :
  FConfigExec config out → Id FStepResult (fStepF config) fs-stuck →
  FTerminal config

fStepFConfigExecNotStuck :
  FConfigExec config out → (FTerminal config → Bottom) →
  Id FStepResult (fStepF config) fs-stuck → Bottom
```

M2.40 adds structured raw stuck reflection; arbitrary raw error values and
termination remain outside this milestone.

## Adequacy corollary

After the existing typed reverse-reflection theorem:

```text
fConfigExecComputedStepsEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FComputedSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state events ctx' value final
```

## Non-vacuity

Required probes:

- the pre-M2.39 raw ill-typed function copy counterexample computed `fs-step`
  without a relational `FStep`, pinning the original need for `FConfigExec`;
  M2.39 later repairs this interpreter boundary;
- typed computed soundness for primitives, variables, let/if/apply phases,
  cleanup returns, and function values;
- relational-to-computed and computed-to-relational run bridges;
- computed preservation for identity and let-drop runs;
- terminal stuck and nonterminal not-stuck probes;
- wrong-event and wrong-successor computed equalities are rejected;
- computed-run adequacy reconstructs `FEval`.

## Proof boundary

Proved in M2.38: typed computed-step soundness, relational/computed run
bridges under `FConfigExec`, computed preservation, terminal stuck
characterization, and computed-run `FEval` adequacy.

Deferred: Rust/frontend failure correspondence, raw progress, termination, static
executability/progress, reverse reflection, resource safety/accounting, Rust
interpreter correspondence, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence.

M2.39 repairs the raw interpreter and proves unrestricted successful
computed-step/run reflection; see `specs/function-raw-step-soundness.md`.
