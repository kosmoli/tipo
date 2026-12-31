# M2.42 first-order function run-recorder adequacy

## Purpose

M2.42 connects the M2.41 fuel-indexed `F*` run recorder to the M2.34 big-step
`FEval` semantics under execution-aware typing.

The milestone is deliberately thin: it composes recorded `FSteps` with the
existing `fConfigExecStepsEval` adequacy theorem. It does not reconstruct a
structural `FEval` derivation from an arbitrary run.

## Public interface

```text
fStepsEndRespect :
  Id FConfig first second →
  FSteps config events first →
  FSteps config events second

fConfigExecRunFDoneEval :
  {fuel : Nat} {bindings : List FBinding} {ctx ctx' : List FSlot}
    {expr : FExpr} {state final : BState} {value : FValue}
    {run : FRunRecord} {ty : FType} →
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  Id FRunResult (fRunF fuel (fc-eval bindings ctx expr state nil))
    (fr-done run) →
  Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state (fRunEvents run) ctx' value final

fConfigExecRunFDoneRelEval :
  {fuel : Nat} {bindings : List FBinding} {ctx ctx' : List FSlot}
    {expr : FExpr} {state final : BState} {value : FValue}
    {run : FRunRecord} {ty : FType} →
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FRunFRel fuel (fc-eval bindings ctx expr state nil) (fr-done run) →
  Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state (fRunEvents run) ctx' value final
```

The endpoint equality is explicit. It states that the recorded current
configuration is closed `Done/nil` and exposes its context, value, and final
state. No safety, well-formedness, loan, or extra terminal premise is added.

## Proof method

1. `fRunFDoneSteps done` gives `FSteps initial (fRunEvents run) current`.
2. `fStepsEndRespect currentEq` transports the endpoint to the supplied closed
   configuration.
3. `fConfigExecStepsEval typed` produces `FEval` with exactly the recorded
   events and endpoint fields.
4. The relational wrapper uses `fRunFComplete`.

## Non-vacuity

Required probes:

- Unit done run at fuel 2 yields `FEval` with no events and `fv-unit`.
- Let-drop done run at fuel 6 yields `FEval` with `[allocate, drop]` and
  `btState2`.
- Raw ill-typed done runs remain raw-successful but cannot satisfy the initial
  `FConfigExec` premise.
- Wrong endpoint context/value/state equalities are rejected.
- `fr-limit` and `fr-stuck` cannot be used as `fr-done`.
- Event order and done-fuel boundaries are pinned.

## Proof boundary

Proved in M2.42: exact `fr-done` to `FEval` adequacy for the abstract `F*`
machine under initial execution-aware typing, preserving recorded events and
endpoint context/value/state.

Deferred: unrestricted `fr-done → FEval`, adequacy for `fr-stuck`/`fr-limit`,
structural run-to-derivation correspondence, Rust/frontend correspondence,
unbounded termination, universal 1024-step success, static executability,
resource accounting, closures, globals, modules, recursion, higher-order
functions, borrows/effects, and remaining integer arithmetic/frontend `i64` correspondence.
