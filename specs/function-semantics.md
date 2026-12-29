# M2.28 first-order unary function semantics

## Purpose

M2.28 adds a parallel relational semantics for first-order unary functions. It
does not extend the M2.14 `T*` expression machine in place. The new `F*` layer
models non-capturing lambdas, first-class local function values, call-by-value
application, caller-context restoration, and handle-parameter cleanup.

This milestone proves relational typing, evaluation existence, type soundness,
and resource safety. Small-step reflection, Rust mirroring, canonical proof
emission, certificates, and run-recorder integration remain deferred.

## Language fragment

Types:

```text
Unit | Bool | Int (Nat) | Handle | Arrow Base Base
```

`Arrow` is first-order: its parameter and result must be base types. Function
values carry parameter type, result type, and a body expression. They do not
carry an environment.

Expressions:

```text
Unit | Bool | Int | NewHandle | Var | Let | Begin | If | Move | Delete
Lambda argType resultType body
Apply function argument
```

A lambda body is checked in a fresh singleton parameter context. Outer locals,
outer parameters, and globals are therefore unbound; capture is rejected by
construction.

Calls evaluate the function before the argument. The argument is evaluated in
the current caller context. The callee receives a singleton parameter context.
On return, the parameter slot is cleaned and the exact caller context is
restored.

## Relational evaluation

```text
data FEval :
  List FSlot → FExpr → BState → List BEvent → FValue → BState → Type 0
```

Evaluation composes events in execution order. Let and call cleanup reuse the
same ownership discipline as the existing machine:

- scalar and function values allocate nothing and clean up nothing;
- moved or deleted handle parameters clean up nothing;
- an owned handle parameter equal to the returned handle is kept;
- a different live owned handle parameter with no active loan is dropped;
- locals clean up before the call frame is restored.

Raw error unwind is not modelled. A failed or ill-typed call has no successful
`FEval` derivation.

## Theorems

```text
fEvalExists :
  FHasType (fBindings ctx) expr ty →
  FCtxConsistent ctx state →
  TStateWellFormed state →
  (events : List BEvent) → (value : FValue) → (final : BState) →
  FEval ctx expr state events value final

fEvalTypeSound :
  FHasType (fBindings ctx) expr ty →
  FEval ctx expr state events value final →
  FValueHasType value ty

fEvalSafe :
  FHasType (fBindings ctx) expr ty →
  FCtxConsistent ctx state →
  FEval ctx expr state events value final →
  BorrowTraceSafeFrom state events final ×
  TStateWellFormed final ×
  FValueLive value final
```

`fEvalExists` is the executability theorem for this fragment. It is not a
termination proof for arbitrary Rust or source programs.

## Non-vacuity

Required accepted evaluations:

- integer identity application;
- let-bound function variable application;
- handle-consuming call with `allocate; drop`;
- handle-returning call with no drop;
- handle-deleting call with no second drop;
- callee allocating a different result handle while dropping the parameter;
- nested call restoring the caller context.

Required rejected terms:

- lambda capturing an outer local;
- lambda capturing an outer parameter;
- application of a non-function;
- argument type mismatch;
- function-typed parameter or result;
- use-after-move or use-after-delete inside a callee.

## Proof boundary

Proved in AnTT: the relational `F*` typing and evaluation semantics, executability
for the declared fragment, type soundness, and resource safety.

Deferred: small-step `FStep`/`FStepF` reflection, progress in the small-step
sense, Rust mirror correctness, Typed Core/source translation, canonical proof
emission, certificates, receipts, run recorders, closures, globals, modules,
recursion, higher-order functions, borrows/Ref, effects, negative integers,
raw error unwind, and unbounded termination.
