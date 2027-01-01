# M2.45 F* signed integer literals

## Purpose

M2.45 extends the abstract `F*` integer payload from unbounded natural numbers
to a canonical signed integer type. It adds negative literal support without
adding arithmetic, unary negation, new evaluation steps, or new failure cases.

This milestone is AnTT-only. Rust `proof_core` remains the Nat-based `T*`
mirror, and frontend `i64` correspondence remains deferred.

## Representation

```antt
data FInt : Type 0 where
  fi-pos : Nat → FInt
  fi-negsuc : Nat → FInt
```

`fi-pos n` denotes `n`; `fi-negsuc n` denotes `-(n + 1)`. Zero is `fi-pos zero`,
`-1` is `fi-negsuc zero`, and `-2` is `fi-negsuc (suc zero)`. There is no negative
zero.

Only the payload types change:

```antt
f-int  : FInt → FExpr
fv-int : FInt → FValue
fs-int : FInt → FSlot
```

`ft-int`, `fb-int`, `fbind-int`, indices, resource/loan IDs, counters, and fuel
remain unchanged.

## Equality

Add computational `fIntEqB`, soundness `fIntEqBTrueId`, and reflexivity
`fIntEqBRefl`. Positive/positive and negative/negative compare their Nat
payloads; cross-sign comparisons are false. `fExprEqB` and `fSlotEqB` use this
helper for integer payloads.

## Semantics

No new expression, value, slot, typing, evaluation, step, continuation, failure,
or recorder constructors are added. Existing integer clauses are preserved
under the payload migration.

Negative literals:

- infer as `ft-int`;
- evaluate and step to `fv-int` with `nil` events and unchanged state;
- are copyable base values;
- participate in let/var, identity application, branch return, cleanup, and
  recorder probes;
- retain existing `ff-non-bool-int` / `ff-non-function-int` /
  `ff-not-owned-int` failures when used in the wrong position.

## Required probes

- `-1`, zero, and positive literals across `FHasType`, `fInfer`, `FValueHasType`,
  `FValueSlot`, `FSlotValue`, `FCopyableSlot`, and `FExecHasType`.
- Direct `FEval`, `FStep`, `fStepF`, `fStepFComplete`, and `fStepFSound`.
- Let/var copy, identity application, and branch return.
- Wrong-type rejection and negative literal non-failure.
- Negative value under `if`/apply and negative slot under move/delete.
- Equality soundness/reflexivity and cross-sign false controls.
- Recorder fuel 0/1/2, exact endpoint/events/count, stuck prefix, and typed
  done-run adequacy.
- Large positive/negative Nat probes at 699999. Exact `i64::MAX`/`MIN` shapes
  are not instantiated because AnTT's local unary `Nat` literal cap is 700000;
  this does not claim parser range or overflow correctness.

## Count and digest impact

Changing `Lib.antt` changes the base source digest and therefore regenerated
proof/receipt bytes. All hardcoded AnTT admitted counts in historical verifiers,
mutation scripts, and real-AnTT Rust assertions must be refreshed by the exact
declaration delta.

## Proof boundary

Proved: signed literal typing/evaluation/step behavior and unchanged
soundness/completeness/adequacy theorems over the extended payload.

Deferred: associativity, order, general cancellation, division, unary negation,
Rust/frontend `i64` correctness, parser range/overflow behavior, certificates,
and full-language arithmetic integration. M2.46 proves total addition, zero
identities, and commutativity; M2.47 proves total subtraction, zero-right, and
self-cancellation; M2.48 proves total multiplication and zero/one identities.
See `specs/function-integer-addition.md`,
`specs/function-integer-subtraction.md`, and
`specs/function-integer-multiplication.md`.
