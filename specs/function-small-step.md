# M2.31 first-order function small-step semantics

## Purpose

M2.31 adds a CEK-style small-step machine for the first-order `F*` fragment,
proves forward reflection from big-step `FEval`, and proves weak progress for
initial execution-typed configurations.

The machine is operational and may execute ill-typed lambda bodies. Typing is
not required for `FStep`; the proved boundary is the execution-aware fragment
from M2.30.

## Machine

```text
data FCont where
  fk-let         : FType → FExpr → FCont
  fk-let-body    : List FBinding → List FSlot → FCont
  fk-if          : FExpr → FExpr → FCont
  fk-apply-func  : FExpr → FCont
  fk-apply-arg   : FValue → FCont
  fk-apply-return : List FBinding → List FSlot → FCont

data FConfig where
  fc-eval : List FBinding → List FSlot → FExpr → BState → List FCont → FConfig
  fc-done : List FBinding → List FSlot → FValue → BState → List FCont → FConfig

data FStep : FConfig → List BEvent → FConfig → Type 0
```

Primitive steps mirror `FEval`. Let, if, and apply push continuations. Return
steps use the current post-value/post-condition/post-argument context; only
callee return saves and restores the post-argument caller context.

Cleanup uses the existing `FLetClean` relation, so keep/drop/moved/deleted
behavior and event order are identical to `FEval`.

## Runs, terminal configurations, and progress

```text
data FSteps : FConfig → List BEvent → FConfig → Type 0 where
  f-steps-nil  : FSteps config nil config
  f-steps-cons : FStep before first mid → FSteps mid second after →
                 FSteps before (append BEvent first second) after

data FTerminal : FConfig → Type 0 where
  f-terminal-done : FTerminal (fc-done bindings ctx value state nil)

data FProgress : FConfig → Type 0 where
  f-progress-terminal : FTerminal config → FProgress config
  f-progress-step     : FStep config events next → FProgress config
```

A `Done` configuration with a nonempty continuation is not terminal and must
step.

## Theorems

```text
fEvalSteps :
  FEval bindings ctx expr state events ctx' value final →
  FSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil)

fStepDeterministic :
  FStep before events after → FStep before events' after' →
  Id (List BEvent) events events' × Id FConfig after after'

fStepsTerminalDeterministic :
  FSteps before events after → FSteps before events' after' →
  FTerminal after → FTerminal after' →
  Id (List BEvent) events events' × Id FConfig after after'

fEvalDeterministic :
  FEval bindings ctx expr state events ctx' value final →
  FEval bindings ctx expr state events' ctx'' value' final' →
  Id (List BEvent) events events' × Id (List FSlot) ctx' ctx'' ×
  Id FValue value value' × Id BState final final'

fProgressOfSteps :
  FSteps config events final → FTerminal final → FProgress config

fExecHasTypeProgress :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FProgress (fc-eval bindings ctx expr state nil)
```

`fExecHasTypeProgress` composes M2.30 executability, `fEvalSteps`, and
`fProgressOfSteps`. It proves initial-configuration weak progress; it does not
claim a residual-configuration type-preservation theorem.

## Non-vacuity

Accepted `FSteps` probes cover identity, let-bound functions, handle
consume/return/delete, nested calls, owned-variable move, and explicit delete.

A raw ill-typed lambda-body call has a successful terminal `FSteps` derivation
but no `FEval`; this demonstrates why unrestricted reverse reflection is false.
A zero-step versus one-step nil-event probe demonstrates why determinism is
stated for terminal runs rather than arbitrary `FSteps`.

## Proof boundary

Proved in M2.31: CEK machine, forward big-step/small-step reflection, one-step
determinism, terminal-run determinism, big-step determinism, and initial
execution-typed weak progress.

Deferred: residual `FConfigHasType`/`FConfigExec`, step type preservation,
reverse reflection, executable `FStepF`/failure reflection, raw error unwind,
terminal accounting/leak freedom, Rust mirror correctness, Typed Core/source
translation, canonical proof emission, certificates, closures, globals,
modules, recursion, higher-order functions, borrows/Ref, effects, and negative
integers.
