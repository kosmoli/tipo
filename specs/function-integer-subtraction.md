# M2.47 F* integer subtraction

## Purpose

M2.47 adds total unbounded integer subtraction to abstract `F*`: a computational
`FInt` operation, an `f-sub` expression, left-to-right big-step and CEK
semantics, structured non-integer failures, and recorder/adequacy coverage.

This milestone is AnTT-only. Rust `proof_core`, frontend `i64`, parsers, and
machine-integer overflow behavior remain out of scope.

## Arithmetic

```antt
fIntSubNat : Nat → Nat → FInt
fIntSubNat zero zero = fi-pos zero
fIntSubNat zero (suc second) = fi-negsuc second
fIntSubNat (suc first) zero = fi-pos (suc first)
fIntSubNat (suc first) (suc second) = fIntSubNat first second

fIntSub : FInt → FInt → FInt
fIntSub (fi-pos first) (fi-pos second) = fIntSubNat first second
fIntSub (fi-pos positive) (fi-negsuc negativePayload) =
  fi-pos (suc (fNatAdd positive negativePayload))
fIntSub (fi-negsuc negativePayload) (fi-pos positive) =
  fi-negsuc (fNatAdd negativePayload positive)
fIntSub (fi-negsuc first) (fi-negsuc second) = fIntSubNat second first
```

`fIntSubNat` compares natural payloads structurally and returns a canonical
signed result. Mixed-sign subtraction reuses total `fNatAdd`; every result is
canonical and zero can only be `fi-pos zero`. No truncated Nat subtraction,
comparison, or unary-negation API is introduced.

Proved arithmetic contract:

- `fIntSubNatZeroRight`;
- `fIntSubNatSelf`;
- `fIntSubZeroRight`;
- `fIntSubSelf`.

Associativity, order, general cancellation, unary negation, multiplication,
division, and anti-commutativity are deferred.

## Expression and typing

```antt
f-sub : FExpr → FExpr → FExpr
fth-sub :
  FHasType ctx left ft-int → FHasType ctx right ft-int →
  FHasType ctx (f-sub left right) ft-int
```

Inference, uniqueness, soundness, and completeness gain an `f-sub` clause.
Expression equality compares both operands.

## Big-step and execution-aware semantics

```antt
fe-sub :
  FEval bindings ctx left state first ctx1 (fv-int x) mid →
  FEval bindings ctx1 right mid second ctx2 (fv-int y) final →
  FEval bindings ctx (f-sub left right) state
    (append BEvent first second) ctx2 (fv-int (fIntSub x y)) final
```

`FExecHasType.fex-sub` mirrors this rule. The right operand starts from the
left operand's output context and state. No new value, slot, binding, event,
or state constructors are added.

## CEK machine

Two continuation frames:

```antt
fk-sub-left : FExpr → FCont
fk-sub-right : FInt → FCont
```

Three relational steps:

```text
f-step-sub:
  eval (f-sub left right) → eval left [fk-sub-left right]

f-step-sub-left:
  done (fv-int x) [fk-sub-left right] →
  eval right [fk-sub-right x]

f-step-sub-right:
  done (fv-int y) [fk-sub-right x] →
  done (fv-int (fIntSub x y))
```

The computed interpreter, completeness, soundness, determinism, preservation,
progress, residual typing, readiness, and reflection clauses are extended
without changing public theorem signatures.

## Structured failure

`f-sub` entry never sticks. Return frames can receive non-integer values:

- `ffail-sub-left-non-int`;
- `ffail-sub-right-non-int`.

The existing `FNonIntValue` evidence type is reused. Left failure prevents
right evaluation; right failure preserves the successful left prefix.

## Recorder and adequacy

No recorder or adequacy constructors change. New probes pin:

- literal subtraction: five transitions, fuel 5 `fr-limit`, fuel 6 `fr-done`;
- nested subtraction and exact event/context/state propagation;
- wrong left type sticks at fuel 3;
- wrong right type sticks at fuel 5;
- typed done-run `FEval` adequacy with exact difference and endpoint.

## Required probes

- Arithmetic sign matrix: positive/positive, negative/negative, both mixed
  signs, exact cancellation in both orders, zero-left and zero-right behavior.
- Bounded `-3..3` result checks, labelled finite.
- Large bounded values below the AnTT Nat literal cap.
- Typing/inference/equality and wrong-type rejection.
- Big-step event order and post-left context/state threading.
- CEK step shape, computed reflection, and raw non-int failures.
- Residual/static/readiness and preservation/progress.
- Recorder fuel boundaries, stuck prefixes, and adequacy.

## Proof boundary

Proved: total canonical subtraction, zero-right and self-cancellation laws,
and unchanged `F*` semantic theorems over `f-sub`.

Deferred: associativity/order/general cancellation/anti-commutativity laws,
other arithmetic operators, Rust/frontend `i64` correctness, parser range and
overflow behavior, certificates, and full-language arithmetic integration.
