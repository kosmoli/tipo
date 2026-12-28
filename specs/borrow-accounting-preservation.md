# M2.13 borrow-lowering accounting preservation

## Purpose

M2.12 proves a general accounting-preservation theorem for structural
`BorrowLower`, replacing M2.11's concrete-only accounting evidence as the primary
certificate proof.

## Complete accounting view

`BAccountedComplete allowed allocated deleted` states that every allocated
resource is either allowed or deleted. `bAccountedStepsComplete` and
`bAccountedCompleteSteps` prove equivalence with the inductive `BAccounted`
evidence used by canonical generators.

`ownedIdsB` extracts owned resources from lexical slots. `escapeB` maps unit to
no escaping handles and handle results to a singleton allowed set.

## Preservation

`borrowLowerAccountedComplete` proves:

```text
BAccountedComplete (ownedIdsB ctx) s.allocated s.deleted ->
BorrowLower ctx e s trace v sf sfCtx ->
BAccountedComplete (append Nat (ownedIdsB sfCtx) (escapeB v))
  sf.allocated sf.deleted
```

Supporting lemmas cover allowed-set weakening, deletion, borrow termination,
context move/delete, let cleanup, and non-tail begin discard.
`borrowLowerAccounted` converts the result back to `BAccounted` steps.

`BLetValue` / `b-let-handle` strengthens `bl-let` so the value bound in the
context is provably the owned handle produced by the value lowering.

## Certificates

Canonical borrow lowering certificates now use
`borrowLowerAccounted b-accounted-nil tipoBorrowLower`. The generator still
emits concrete `tipoBorrowAccountedEvidence` as an independent cross-check.

## Proof boundary

General accounting preservation is proved for the structural relation. The
Rust encoder, byte-equality check, and certificate wiring remain tested, not
proved. Raw borrow executability, quantified function contracts, module
certificates, and backend verification remain deferred.
