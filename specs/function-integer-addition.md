# M2.46 F* integer addition

## Purpose

M2.46 adds total unbounded integer addition to abstract `F*`: a computational
`FInt` operation, an `f-add` expression, left-to-right big-step and CEK
semantics, structured non-integer failures, and recorder/adequacy coverage.

This milestone is AnTT-only. Rust `proof_core`, frontend `i64`, parsers, and
machine-integer overflow behavior remain out of scope.

## Arithmetic

```antt
fNatAdd : Nat → Nat → Nat
fNatAdd zero second = second
fNatAdd (suc first) second = suc (fNatAdd first second)

fIntAddPosNeg : Nat → Nat → FInt
fIntAddPosNeg zero negativePayload = fi-negsuc negativePayload
fIntAddPosNeg (suc positive) zero = fi-pos positive
fIntAddPosNeg (suc positive) (suc negativePayload) =
  fIntAddPosNeg positive negativePayload

fIntAdd : FInt → FInt → FInt
fIntAdd (fi-pos first) (fi-pos second) =
  fi-pos (fNatAdd first second)
fIntAdd (fi-pos positive) (fi-negsuc negativePayload) =
  fIntAddPosNeg positive negativePayload
fIntAdd (fi-negsuc negativePayload) (fi-pos positive) =
  fIntAddPosNeg positive negativePayload
fIntAdd (fi-negsuc first) (fi-negsuc second) =
  fi-negsuc (suc (fNatAdd first second))
```

The mixed-sign helper computes `a - (b + 1)` by structural cancellation. Every
result is canonical; zero can only be `fi-pos zero`.

Proved arithmetic contract:

- `fNatAddZeroRight`;
- `fNatAddSucRight`;
- `fNatAddComm`;
- `fIntAddZeroLeft`;
- `fIntAddZeroRight`;
- `fIntAddComm`.

Associativity, order, general cancellation, division, and unary negation are
deferred. M2.47 adds subtraction and M2.48 adds multiplication; see
`specs/function-integer-subtraction.md` and
`specs/function-integer-multiplication.md`.

## Expression and typing

```antt
f-add : FExpr → FExpr → FExpr
fth-add :
  FHasType ctx left ft-int → FHasType ctx right ft-int →
  FHasType ctx (f-add left right) ft-int
```

Inference, uniqueness, soundness, and completeness gain an `f-add` clause.
Expression equality compares both operands.

## Big-step and execution-aware semantics

```antt
fe-add :
  FEval bindings ctx left state first ctx1 (fv-int x) mid →
  FEval bindings ctx1 right mid second ctx2 (fv-int y) final →
  FEval bindings ctx (f-add left right) state
    (append BEvent first second) ctx2 (fv-int (fIntAdd x y)) final
```

`FExecHasType.fex-add` mirrors this rule. The right operand starts from the
left operand's output context and state. No new value, slot, binding, event,
or state constructors are added.

## CEK machine

Two continuation frames:

```antt
fk-add-left : FExpr → FCont
fk-add-right : FInt → FCont
```

Three relational steps:

```text
f-step-add:
  eval (f-add left right) → eval left [fk-add-left right]

f-step-add-left:
  done (fv-int x) [fk-add-left right] →
  eval right [fk-add-right x]

f-step-add-right:
  done (fv-int y) [fk-add-right x] →
  done (fv-int (fIntAdd x y))
```

The computed interpreter, completeness, soundness, determinism, preservation,
progress, residual typing, readiness, and reflection clauses are extended
without changing public theorem signatures.

## Structured failure

`f-add` entry never sticks. Return frames can receive non-integer values:

- `ffail-add-left-non-int`;
- `ffail-add-right-non-int`.

A new `FNonIntValue` evidence type has unit, bool, handle, and function
constructors. Left failure prevents right evaluation; right failure preserves
the successful left prefix.

## Recorder and adequacy

No recorder or adequacy constructors change. New probes pin:

- literal addition: five transitions, fuel 5 `fr-limit`, fuel 6 `fr-done`;
- nested addition and exact event/context/state propagation;
- wrong left type sticks at fuel 3;
- wrong right type sticks at fuel 5;
- typed done-run `FEval` adequacy with exact sum and endpoint.

## Required probes

- Arithmetic sign matrix: positive/positive, negative/negative, mixed positive,
  mixed negative, exact cancellation in both orders, zero identities.
- Bounded `-3..3` commutativity and zero-identity checks, labelled finite.
- Large bounded values below the AnTT Nat literal cap.
- Typing/inference/equality and wrong-type rejection.
- Big-step event order and post-left context/state threading.
- CEK step shape, computed reflection, and raw non-int failures.
- Residual/static/readiness and preservation/progress.
- Recorder fuel boundaries, stuck prefixes, and adequacy.

## Proof boundary

Proved: total canonical addition, zero identities, commutativity, and unchanged
`F*` semantic theorems over `f-add`.

Deferred: associativity/order/cancellation laws, other arithmetic operators,
Rust/frontend `i64` correctness, parser range/overflow behavior, certificates,
and full-language arithmetic integration.
