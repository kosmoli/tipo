# M2.39 first-order function raw computed-step soundness

## Purpose

M2.39 repairs the deterministic `fStepF` interpreter so every successful
computed step reflects into the relational `FStep` machine without a typing
premise.

M2.38 proved typed/ready computed-step soundness and exhibited raw
counterexamples. M2.39 closes those counterexamples by adding only the guards
required by `FStep`; the relational machine and big-step semantics stay
unchanged.

## Raw repairs

### Function-slot copy

`fVarSlotF` accepts a function slot only when the lambda is inferable at its
stated arrow type:

```text
fFunctionSlotF arg res body =
  tOptionBind (fInfer nil (f-lambda arg res body))
    (λ found. tBBoolElim (fTypeEqB found (ft-arrow arg res))
      (to-some (fs-function arg res body)) to-none)
```

### Function let-value

`fValueSlotF` checks both arrow components and the same function-slot validator
before producing a function slot.

### Let-body restoration shape

`fLetBodyCtxF` requires nonempty current bindings/context and equality of the
current tails with the outer bindings/context saved in `fk-let-body`. It then
uses the existing cleanup guard and restores the saved context.

### Apply-return restoration shape

`fApplyReturnCtxF` requires a singleton runtime context and a singleton static
binding whose head is a base binding. It then uses the existing cleanup guard
and restores the saved caller context.

No body-typing guard is added to lambda creation, apply-function, or
apply-argument. Raw ill-typed lambda-body execution remains valid.

## Theorems

The M2.38 typed theorem is renamed:

```text
fStepFSoundExec :
  Id FStepResult (fStepF config) (fs-step events next) →
  FConfigExec config out → FStep config events next
```

The new unrestricted theorem is:

```text
fStepFSound :
  Id FStepResult (fStepF config) (fs-step events next) →
  FStep config events next

fComputedStepsToSteps :
  FComputedSteps before events after → FSteps before events after
```

`fStepFComplete` keeps its existing type and remains total completeness for
every relational step.

## Proof method

- Add generic option/bool inversion helpers and `fSlotAtSound`.
- Add proof-free syntactic equality booleans for expressions, bindings, slots,
  and lists, with soundness and reflexivity lemmas.
- Add `fFunctionSlotFSound`, `fValueSlotFSound`, cleanup-guard soundness, and
  source/output transport helpers.
- Construct one canonical relational step and align computed events/successor
  through `fStepFComplete` and `fStepPairInj`.
- Avoid matching two cleanup proofs or typing proofs; invert one computed
  guard equality at a time.

## Non-vacuity

Required probes:

- valid typed function copy and function let-value;
- ill-typed, non-base, and arrow-mismatched function copy/let-value return
  `fs-stuck`;
- malformed let-body and apply-return source shapes return `fs-stuck`;
- shape-only mismatches accepted by `FStep` still compute;
- unrestricted soundness for every `FStep` constructor;
- computed-run reflection for identity, let-drop, let-function, and the raw
  ill-typed lambda-body run;
- typed `fStepFSoundExec` remains available as a compatibility theorem.

## Proof boundary

Proved in M2.39: unrestricted successful computed-step reflection for the
repaired interpreter, unrestricted computed-run reflection, and continued
relational-to-computed completeness.

Deferred: Rust/frontend failure correspondence, raw progress, termination, static
executability/progress, reverse reflection, resource safety/accounting, Rust
interpreter correspondence, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence.

M2.40 subsequently proves structured raw stuck reflection; see
`specs/function-stuck-reflection.md`.
