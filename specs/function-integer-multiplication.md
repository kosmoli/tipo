# M2.48 F* integer multiplication

## Purpose

M2.48 adds total unbounded integer multiplication to abstract `F*`: a
computational `FInt` operation, an `f-mul` expression, left-to-right big-step and
CEK semantics, structured non-integer failures, and recorder/adequacy coverage.

This milestone is AnTT-only. Rust `proof_core`, frontend `i64`, parsers, and
machine-integer overflow behavior remain out of scope.

## Arithmetic

```antt
fNatMul : Nat → Nat → Nat
fNatMul zero second = zero
fNatMul (suc first) second = fNatAdd second (fNatMul first second)

fIntMul : FInt → FInt → FInt
fIntMul (fi-pos first) (fi-pos second) =
  fi-pos (fNatMul first second)
fIntMul (fi-pos positive) (fi-negsuc negativePayload) =
  fIntSubNat zero (fNatMul positive (suc negativePayload))
fIntMul (fi-negsuc negativePayload) (fi-pos positive) =
  fIntSubNat zero (fNatMul (suc negativePayload) positive)
fIntMul (fi-negsuc first) (fi-negsuc second) =
  fi-pos (fNatMul (suc first) (suc second))
```

`fNatMul` is structural repeated addition. Negative products reuse
`fIntSubNat zero`, which maps a Nat magnitude to its canonical signed negation,
including zero. Every result is canonical and zero can only be `fi-pos zero`.

Proved arithmetic contract:

- `fNatMulZeroLeft`;
- `fNatMulZeroRight`;
- `fNatMulOneLeft`;
- `fNatMulOneRight`;
- `fIntMulZeroLeft`;
- `fIntMulZeroRight`;
- `fIntMulOneLeft`;
- `fIntMulOneRight`.

Commutativity, associativity, distributivity, order, cancellation, division,
unary negation, and anti-commutativity are deferred.

## Expression and typing

```antt
f-mul : FExpr → FExpr → FExpr
fth-mul :
  FHasType ctx left ft-int → FHasType ctx right ft-int →
  FHasType ctx (f-mul left right) ft-int
```

Inference, uniqueness, soundness, and completeness gain an `f-mul` clause.
Expression equality compares both operands.

## Big-step and execution-aware semantics

```antt
fe-mul :
  FEval bindings ctx left state first ctx1 (fv-int x) mid →
  FEval bindings ctx1 right mid second ctx2 (fv-int y) final →
  FEval bindings ctx (f-mul left right) state
    (append BEvent first second) ctx2 (fv-int (fIntMul x y)) final
```

`FExecHasType.fex-mul` mirrors this rule. The right operand starts from the
left operand's output context and state. No new value, slot, binding, event,
or state constructors are added.

## CEK machine

Two continuation frames:

```antt
fk-mul-left : FExpr → FCont
fk-mul-right : FInt → FCont
```

Three relational steps:

```text
f-step-mul:
  eval (f-mul left right) → eval left [fk-mul-left right]

f-step-mul-left:
  done (fv-int x) [fk-mul-left right] →
  eval right [fk-mul-right x]

f-step-mul-right:
  done (fv-int y) [fk-mul-right x] →
  done (fv-int (fIntMul x y))
```

The computed interpreter, completeness, soundness, determinism, preservation,
progress, residual typing, readiness, and reflection clauses are extended
without changing public theorem signatures.

## Structured failure

`f-mul` entry never sticks. Return frames can receive non-integer values:

- `ffail-mul-left-non-int`;
- `ffail-mul-right-non-int`.

The existing `FNonIntValue` evidence type is reused. Left failure prevents
right evaluation; right failure preserves the successful left prefix.

## Recorder and adequacy

No recorder or adequacy constructors change. New probes pin:

- literal multiplication: five transitions, fuel 5 `fr-limit`, fuel 6 `fr-done`;
- nested multiplication and exact event/context/state propagation;
- typed done-run `FEval` adequacy with exact product and endpoint.

## Required probes

- Arithmetic sign matrix: positive/positive, negative/negative, both mixed
  signs, zero on either side, one identities, and canonical zero.
- Selected bounded `-3..3` result checks, labelled finite.
- Large bounded values below the AnTT Nat literal cap.
- Typing/inference/equality and wrong-type rejection.
- Big-step event order and post-left context/state threading.
- CEK step shape, computed reflection, and raw non-int failures.
- Residual/static/readiness and preservation/progress.
- Recorder fuel boundaries, stuck prefixes, and adequacy.

## Proof boundary

Proved: total canonical multiplication, zero/one identities, and unchanged
`F*` semantic theorems over `f-mul`.

Deferred: commutativity/associativity/distributivity/order/general
cancellation/anti-commutativity laws, other arithmetic operators, Rust/frontend
`i64` correctness, parser range and overflow behavior, certificates, and
full-language arithmetic integration.
