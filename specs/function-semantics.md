# M2.28 first-order unary function semantics

## Purpose

M2.28 adds a parallel relational semantics for first-order unary functions. It
does not extend the M2.14 `T*` expression machine in place. The new `F*` layer
models non-capturing lambdas, first-class local function values, call-by-value
application, caller-context restoration, and handle-parameter cleanup.

This milestone proves relational typing, executable inference reflection, and
big-step type soundness. Resource safety, executability, small-step reflection,
Rust mirroring, canonical proof emission, certificates, and run-recorder
integration remained deferred at this milestone. M2.41 subsequently added the
abstract fuel-indexed run recorder; see `specs/function-run-recorder.md`.

## Language fragment

Types:

```text
Unit | Bool | Int (FInt) | Handle | Arrow Base Base
```

`Arrow` is first-order: its parameter and result must be base types. Function
values carry parameter type, result type, and a body expression. They do not
carry an environment.

Expressions:

```text
Unit | Bool | Int | NewHandle | Var | Let | If | Move | Delete
Lambda argType resultType body
Apply function argument
```

A lambda body is checked in a fresh singleton parameter context. Outer locals,
outer parameters, and globals are therefore unbound; capture is rejected by
construction.

M2.45 replaces the integer payload with canonical `FInt`: `fi-pos n` denotes
`n`, and `fi-negsuc n` denotes `-(n + 1)`. Zero is `fi-pos zero`; there is no
negative zero. M2.46 adds total canonical addition and the left-to-right
`f-add` expression. M2.47 adds total canonical subtraction and the left-to-right
`f-sub` expression. M2.48 adds total canonical multiplication and the
left-to-right `f-mul` expression. See `specs/function-signed-integers.md`,
`specs/function-integer-addition.md`, `specs/function-integer-subtraction.md`,
and `specs/function-integer-multiplication.md`.

Calls evaluate the function before the argument. The argument is evaluated in
the current caller context. The callee receives a singleton parameter context.
On return, the parameter slot is cleaned and the exact caller context is
restored. Handle arguments are restricted to fresh allocation or explicit move.

## Relational evaluation

```text
data FEval :
  List FBinding → List FSlot → FExpr → BState → List BEvent →
  List FSlot → FValue → BState → Type 0
```

`FEval` carries static bindings and runtime slots separately. This preserves the
typing context across let and call boundaries while still recording runtime
moves and deletes. Evaluation composes events in execution order.

Let and call cleanup reuse the existing ownership discipline:

- scalar and function values allocate nothing and clean up nothing;
- moved or deleted handle parameters clean up nothing;
- an owned handle parameter equal to the returned handle is kept;
- a different live owned handle parameter with no active loan is dropped;
- locals clean up before the call frame is restored.

Raw error unwind is not modelled. A failed or ill-typed call has no successful
`FEval` derivation.

## Theorems

```text
fInferSound :
  fInfer ctx expr = to-some ty → FHasType ctx expr ty

fInferComplete :
  FHasType ctx expr ty → fInfer ctx expr = to-some ty

fEvalTypeSound :
  FHasType bindings expr ty →
  FCtxMatches bindings ctx →
  FEval bindings ctx expr state events ctx' value final →
  FValueHasType value ty
```

`FCtxMatches` is the static-binding/runtime-slot correspondence required by the
type-soundness proof. It is not a resource-safety predicate.

## Non-vacuity

Accepted and type-sound evaluations:

- integer identity application;
- let-bound function variable application;
- handle-consuming call with `allocate; drop`;
- handle-returning call with no drop;
- handle-deleting call with no second drop;
- callee allocating a different result handle while dropping the parameter;
- nested call restoring the caller context.

Rejected terms:

- lambda capturing an outer local;
- application of a non-function;
- argument type mismatch;
- function-typed parameter or result.

## Proof boundary

Proved in AnTT: the relational `F*` typing and evaluation semantics, executable
inference soundness/completeness, context matching, and big-step type soundness.

Deferred: resource safety and terminal liveness, executability, small-step
`FStep`/`FStepF` reflection, progress, Rust mirror correctness, Typed Core/source
translation, canonical proof emission, certificates, receipts, run recorders,
closures, globals, modules, recursion, higher-order functions, borrows/Ref,
effects, remaining integer arithmetic/frontend `i64` correspondence, raw error
unwind, and unbounded termination.

The deferred safety theorem must first repair owned-handle variable aliasing.
The M2.28 `FEval` relation permits `var` to read an owned handle without
marking the source slot moved, so a general context-consistency preservation
theorem is not yet sound. M2.29 repairs this with `fe-var-copy`/`fe-var-move`
and proves framed resource safety for successful `FEval` runs; see
`specs/function-resource-safety.md`. M2.30 proves executability for the stronger
execution-aware judgment; plain `FHasType` executability remains deferred.
