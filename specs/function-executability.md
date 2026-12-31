# M2.30 first-order function executability

## Purpose

M2.30 adds an execution-aware typing judgment for the first-order `F*` fragment
and proves that every accepted derivation constructs a successful `FEval` run.
Plain `FHasType` is unchanged and remains non-executable for terms such as
repeated delete or use of a moved/deleted slot.

## Judgment

```text
data FExecHasType :
  List FBinding → List FSlot → FExpr → BState → List BEvent →
  List FSlot → FValue → BState → FType → Type 0
```

The indices mirror `FEval`: static bindings, runtime context, expression,
initial state, events, final runtime context, result value, final state, and
static result type.

Rules:

- literals, allocation, copy/move variable reads, move, delete, and lambda mirror
  their `FEval` counterparts;
- `let` evaluates the value first, extends the resulting context, evaluates the
  body, then applies an explicit cleanup plan;
- `if` evaluates the condition and then the selected branch from the resulting
  context; the unselected branch requires ordinary `FHasType` only;
- `apply` evaluates the function, then the argument from the function's output
  context, then the callee body from a singleton parameter context, and finally
  cleans the parameter and restores the caller context;
- lambda creation requires static body typing only; the body is executed by
  `apply`.

## Cleanup plans

```text
data FExecClean : FSlot → FValue → Type 0 where
  fec-unit | fec-bool | fec-int | fec-function | fec-moved | fec-deleted
  fec-keep  : FExecClean (fs-owned id) (fv-handle id)
  fec-drop  : FDifferent id value → FExecClean (fs-owned id) value
```

`fExecCleanEvents` and `fExecCleanFinal` compute the event list and final state.
`fLetCleanExists` proves that every plan accepted from a consistent, linear
context produces the corresponding `FLetClean`, preserves tail-context
consistency and result liveness, preserves well-formedness, and leaves active
loans unchanged.

## Context and run packages

```text
record FExecContext bindings ctx state where
  matches : FCtxMatches bindings ctx
  consistent : FCtxConsistent ctx state
  linear : FCtxLinear ctx
  wellFormed : TStateWellFormed state
  noLoans : Id (List Loan) state.active nil

record FExecRun bindings ctx ctx' expr state value final where
  events : List BEvent
  evaluated : FEval bindings ctx expr state events ctx' value final
  report : FResourceReport state events nil ctx' value final
  matches : FCtxMatches bindings ctx'
  linear : FCtxLinear ctx'
```

`FExecRun` is the strong induction result. Its report reuses M2.29 safety; its
matches/linearity fields support the next let/call boundary.

## Theorems

```text
fExecHasTypeHasType :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FHasType bindings expr ty

fExecHasTypeValueTyped :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FValueHasType value ty

fExecHasTypeRun :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FExecRun bindings ctx ctx' expr state value final

fExecHasTypeExecutes :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FEval bindings ctx expr state events ctx' value final
```

The public executability theorem is the evaluation projection of
`fExecHasTypeRun`.

## Non-vacuity

Accepted execution-typing probes cover literals, allocation, copy/move variable
reads, let cleanup, both if branches, lambda, identity application, let-bound
functions, handle consume/return/delete/different-result cleanup, handle-variable
arguments, and nested calls.

Rejected execution-typing probes cover moved/deleted variable reads and delete
on an already deleted slot. Each negative probe is paired with an inhabited plain-`FHasType`
witness, demonstrating why the stronger judgment is necessary.

## Proof boundary

Proved in M2.30: execution-aware typing, cleanup-plan existence, successful
`FEval` construction for every accepted derivation, and composition with M2.29
resource safety.

Deferred: plain `FHasType` executability, step determinism, residual
configuration typing, reverse reflection, raw error unwind, terminal
accounting/leak freedom, Rust mirror correctness, Typed Core/source translation,
canonical proof emission, certificates, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence. M2.31
proves forward small-step reflection and initial progress; see
`specs/function-small-step.md`.
