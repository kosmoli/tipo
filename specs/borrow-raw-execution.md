# M2.13 raw borrow execution

## Purpose

M2.13 defines a total raw evaluator for borrow traces and proves that safe
traces and structural borrow lowerings execute successfully.

## Outcomes and evaluator

`BRawOutcome` represents success plus explicit invalid-free, double-free,
free-while-borrowed, use-after-free, duplicate-loan, unknown-loan, and
invalid-event failures.

`BRawStep` is a total function from one event and state to an outcome.
`BRawEval` is a total function from a finite event list and state to an
outcome. `BRawRuns trace s outcome` identifies the evaluator result with the
claimed outcome. `bRawTotal` exposes the total evaluator directly.

## Executability

`bSafeTraceExecutes` proves that every `BorrowTraceSafeFrom` derivation evaluates
to `b-raw-ok sf`. `borrowLowerExecutes` composes this with
`borrowLowerTraceSafe`, yielding a raw run for every structural borrow lowering.

The trace relation now carries allocation/liveness premises for borrow start
and read, and borrow end uses `removeLoanId` so the proof state matches the raw
state exactly.

## Non-vacuity

Machine-checked probes show:

- deleting an unallocated resource produces `b-raw-invalid-free`;
- ending an unknown loan produces `b-raw-unknown-loan`;
- reading through an unknown loan produces `b-raw-unknown-loan`;
- a duplicate-delete trace cannot satisfy `BNoDuplicateFreeFrom`.

## Certificates

`CommittedBorrowLowerSemanticSafety` now requires a `BRawRuns` proof in addition
to lowering, trace safety, closed loans, result liveness, and accounting.

## Proof boundary

Raw totality is by construction; safe-trace executability and lowering raw-run
existence are proved. The Rust encoder, byte-equality check, and certificate
wiring remain tested, not proved. Quantified function contracts, module
certificates, and backend verification remain deferred.
