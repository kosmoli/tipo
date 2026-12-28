# M2.11 borrow result liveness and accounting

## Purpose

M2.11 extends borrow lowering certificates with result liveness and concrete
terminal accounting evidence.

## Result liveness

`BNoBorrowResult` restricts `with-borrow` results to unit or owned handles.
`BLiveRVal` proves that a unit result is trivially live or a handle result is
allocated and not deleted.

`borrowLowerResultLive` proves by induction that every `BorrowLower` has a live
result. `bLiveAfterDrop` and `bLiveAfterEnd` preserve liveness across scope
cleanup and borrow termination.

## Terminal accounting

`BAccounted` relates an allowed resource set with allocated and deleted
history. `escapeB` maps unit to no escaping handles and handle results to a
singleton allowed set.

The canonical generator constructs a concrete `BAccounted` proof for the final
state. `CommittedBorrowLowerSemanticSafety` now requires:

- structural lowering;
- trace safety;
- closed active loans;
- result liveness;
- terminal accounting.

## Proof boundary

Result liveness is proved for all structural borrow lowerings. Terminal
accounting is concrete checked evidence for canonical generated programs; a
general accounting-preservation theorem is not claimed. The Rust encoder,
byte-equality check, and certificate wiring are tested, not proved. Raw borrow
executability, quantified function contracts, module certificates, and backend
verification remain deferred.
