# M2.36 first-order function static preservation

## Purpose

M2.36 proves forward preservation of static residual typing under `FStep` and
`FSteps`.

The M2.35 judgment is not preserved as written: `fcs-apply-func` did not check
the consumed function value's body, so a step could move from a statically
accepted ill-typed function configuration to a rejected apply-argument
configuration. M2.36 repairs the relation before proving preservation.

## Judgment repairs

- Add `FValueHasType functionValue (ft-arrow arg res)` and
  `Id FValue functionValue (fv-function arg res body)` to `fcs-apply-func`.
- Retain the same function-value evidence in `fke-apply-func`; construction uses
  `fExecHasTypeValueTyped` on the evaluated function.
- Add `FContTypeStackHasType`, a type-indexed pending stack for evaluation
  configurations, and use type-indexed tails in `FContStackHasType` so push
  steps do not require future result values.
- Change `FConfigHasType`'s eval-kont constructor to use the pending type stack
  and carry input `FCtxMatches`.
- Relax `fcs-let-body` and `fcs-apply-return` to arbitrary current contexts with
  matching evidence, while their tails remain indexed by saved outer contexts.
  Both value and type stacks retain saved-context matching evidence.

The value-indexed `FContStackHasType` remains the done-configuration judgment.

## Theorems

```text
fStepPreservesConfigHasType :
  (step : FStep before events after) → FConfigHasType before out →
  FStepNonCleanup before after events step → FConfigHasType after out

fStepsPreserveConfigExecHasType :
  FConfigExec before out → FSteps before events after →
  FConfigHasType after out
```

`FStepNonCleanup` is a proof-carrying guard computed by `fStepCleanupB`; it
admits every `FStep` constructor except let-body and apply-return cleanup.
Cleanup preservation is obtained from execution-aware typing through
`fStepPreservesConfigExecHasType` / `fStepsPreserveConfigExecHasType`, not from
static typing alone.

Supporting projections:

```text
fContStackHasTypeTypeStack :
  FContStackHasType bindings ctx value kont out →
  FContTypeStackHasType bindings kont valueType out

fKontExecContTypeStackHasType :
  FKontExec bindings ctx value state kont out →
  FContTypeStackHasType bindings kont input out
```

The second projection is parameterized by the consumed value's input type.

## Proof method

- Primitive evaluation rebuilds the done value stack, transporting the pending
  tail through context/value respect helpers.
- Let/if/apply entry steps push the corresponding pending type-stack frame.
- Let-value and apply-argument steps construct the extended body context and
  push a restoration frame over the saved tail.
- If and apply-function steps project the saved tail to a pending type stack
  for the next evaluation phase.
- Cleanup returns are covered by the execution-aware-to-static corollary.
  Unqualified static cleanup preservation remains deferred because static
  restoration frames do not carry the execution invariants required to
  canonicalize arbitrary cleanup proofs.
- Run preservation over execution-aware runs is induction on `FSteps` plus
  static projection.

## Non-vacuity

Required probes:

- the M2.35 ill-typed apply-function counterexample is rejected after repair;
- preservation for primitives, copy/move/delete, let entry/value/body/cleanup,
  both if branches, apply entry/function/argument/return, and nested calls;
- direct saved-context restoration with an outer binding type different from
  the inner binding;
- execution-aware-source static preservation corollary;
- terminal static value typing.

## Proof boundary

Proved in M2.36: repaired static residual judgment, non-cleanup static step
preservation, and execution-aware-run-to-static preservation.

Deferred: unqualified static cleanup preservation, static residual
executability or progress, termination, liveness, cleanup or resource safety,
event accounting, reverse reflection from static typing, structural
run-to-derivation correspondence, unrestricted raw computed-step soundness
and structured stuck/error reflection, Rust mirror correctness, Typed Core/source translation, canonical
proof emission, certificates, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and negative integers.

M2.37 adds `FConfigCleanupReady` and proves full forward preservation for ready
steps and ready runs; see `specs/function-cleanup-readiness.md`. Readiness for
cleanup heads still carries `FConfigExec` and is not derived from static typing
alone.
