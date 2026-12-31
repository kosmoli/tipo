# M2.35 first-order function static residual typing

## Purpose

M2.35 adds a static residual typing judgment for the first-order `F*` machine
and proves that execution-aware residual typing projects to it.

The static judgment is intentionally weaker than `FConfigExec`: it accepts some
non-executable residuals, including moved/deleted variable reads and dead
handles. It is useful for type-level reasoning, not executability or progress.

Operational `FCont`, `FConfig`, `FStep`, and `FSteps` remain proof-free.

## Judgments

```text
data FContStackHasType :
  List FBinding → List FSlot → FValue → List FCont → FType → Type 0

data FConfigHasType : FConfig → FType → Type 0
```

The continuation stack is indexed by the actual consumed value. This matches
the evidence retained by `FKontExec` and avoids requiring function-value or
base-result evidence that pass-through frames do not carry.

Stack constructors cover nil, let, let-body, if, apply-function, apply-argument,
and apply-return. Configuration constructors cover nil-continuation evaluation,
non-nil-continuation evaluation, and done configurations.

## Theorems

```text
fKontExecContStackHasType :
  FKontExec bindings ctx value state kont out →
  FContStackHasType bindings ctx value kont out

fConfigExecHasType :
  FConfigExec config out → FConfigHasType config out

fHasTypeConfigHasType :
  FHasType bindings expr ty → FCtxMatches bindings ctx →
  FConfigHasType (fc-eval bindings ctx expr state nil) ty

fValueHasTypeDoneConfigHasType :
  FValueHasType value ty → FCtxMatches bindings ctx →
  FConfigHasType (fc-done bindings ctx value state nil) ty
```

The projection recurses on one `FKontExec` proof and reuses
`fExecHasTypeHasType` / `fExecHasTypeValueTyped` for expression, branch, body,
and value evidence. Cleanup proofs and states are ignored.

## Non-vacuity

Required probes:

- project unit, int, allocation, identity, let-drop, handle-variable
  application, handle return, and residual let/if/apply/callee-return frames;
- direct static moved-variable, deleted-variable, and dead-handle inhabitants,
  paired with execution-aware rejection;
- wrong-type done/eval negatives;
- ill-typed function-body and unselected-if-branch negatives;
- saved-context restoration positives where an outer binding has a different
  type from the inner binding.

## Proof boundary

Proved in M2.35: execution-aware-to-static residual projection and static
initial/terminal inhabitation.

Deferred: unqualified static cleanup preservation, static residual
executability or progress, static preservation under arbitrary raw `FStep`,
reverse reflection from static typing, liveness, cleanup,
resource safety, structural run-to-derivation correspondence, unrestricted raw
computed-step soundness and Rust/frontend failure correspondence, Rust mirror correctness, Typed
Core/source translation, canonical proof emission, certificates, closures,
globals, modules, recursion, higher-order functions, borrows/Ref, effects, and
remaining integer arithmetic/frontend `i64` correspondence.

M2.37 proves full forward preservation under explicit cleanup readiness; see
`specs/function-cleanup-readiness.md`.
