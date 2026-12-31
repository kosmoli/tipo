# M2.29 first-order function resource safety

## Purpose

M2.29 repairs the owned-handle aliasing gap in the M2.28 `F*` semantics and
proves resource safety for successful `FEval` runs. It does not claim that every
statically well-typed `FHasType` term executes.

Plain `FHasType` executability is false for the current language because static
typing does not thread runtime move/delete state. For example, a typed body may
delete a binding that an earlier value or condition already deleted. M2.30
introduces the required execution-aware typing judgment; see
`specs/function-executability.md`.

## Owned-variable repair

Variable evaluation is split into copy and move rules:

```text
fe-var-copy :
  FCopyableSlot slot →
  FAt FSlot index ctx slot →
  FSlotValue slot value →
  FEval bindings ctx (f-var index) state nil ctx value state

fe-var-move :
  FAt FSlot index ctx (fs-owned id) →
  BLive id state →
  FEval bindings ctx (f-var index) state nil
    (fSetAt FSlot index (fs-moved id) ctx) (fv-handle id) state
```

`FCopyableSlot` includes Unit, Bool, Int, and function slots only. There is no
copy rule for owned, moved, or deleted handle slots. Handle arguments may now be
fresh allocation, explicit move, or owned variable move.

## Context invariants

Successful-run safety requires more than local slot validity:

- `FCtxConsistent` relates each runtime slot to state liveness/deletion history.
- `FCtxLinear` forbids duplicate current owned resource IDs.
- `FCtxDisjoint` separates caller and callee owned-ID sets.
- `FValueUnalias` prevents a returned handle from aliasing a remaining owned slot.
- `FNoOwned` supports framing and uniqueness proofs.

These invariants are preserved by allocation, copy/move, delete, let, if, and
call cleanup.

## Theorems

The main induction is framed so nested calls preserve the caller context:

```text
fEvalSafeFrame :
  FCtxConsistent ctx state →
  FCtxConsistent outer state →
  FCtxDisjoint outer ctx →
  FCtxLinear ctx →
  FCtxLinear outer →
  TStateWellFormed state →
  Id (List Loan) state.active nil →
  FEval bindings ctx expr state events ctx' value final →
  FResourceReport state events outer ctx' value final
```

`FResourceReport` contains trace safety, final well-formedness, final context
consistency/linearity, caller-context preservation, disjointness, result liveness,
result unaliasing, and unchanged active loans.

The public typed theorem composes the framed result with M2.28 type soundness:

```text
fEvalSafe :
  FHasType bindings expr ty →
  FCtxMatches bindings ctx →
  FCtxConsistent ctx state →
  FCtxLinear ctx →
  TStateWellFormed state →
  Id (List Loan) state.active nil →
  FEval bindings ctx expr state events ctx' value final →
  FResourceReport state events nil ctx' value final × FValueHasType value ty
```

## Non-vacuity

Required accepted probes:

- owned variable read moves the source slot;
- copyable variable read preserves the slot;
- handle variable argument transfers ownership;
- identity, let-bound function, handle cleanup, and nested-call runs remain safe;
- duplicate-owned contexts are rejected by linearity;
- old copy-style owned variable evaluation is uninhabited;
- moved/deleted variable evaluation is uninhabited.

## Proof boundary

Proved in M2.29: owned-variable move semantics, context invariants and their
preservation, framed resource safety for successful `FEval`, and the typed
closed-run corollary.

Deferred: plain `FHasType` executability, small-step reflection/progress, raw
error unwind, terminal accounting/leak freedom, Rust mirror correctness, Typed
Core/source translation, certificates, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and remaining integer arithmetic/frontend `i64` correspondence. M2.30
proves executability for the stronger execution-aware judgment; see
`specs/function-executability.md`.
