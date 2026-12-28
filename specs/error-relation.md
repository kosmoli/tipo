# M2.22 proof-core error relation

## Purpose

M2.22 adds an independent inductive failure relation for the proof-core
single-step machine and proves exact stuck-error reflection in both directions.

The relation describes semantic guard failures. It is not defined as
`tStepF config = ts-stuck error`, and it does not reuse the successful `TStep`
relation.

## Theorems

```text
tStepFStuckSound :
  tStepF config = ts-stuck error →
  TStepFails config error

tStepFStuckComplete :
  TStepFails config error →
  tStepF config = ts-stuck error
```

Both theorems are unconditional. They do not require typing, safety, readiness,
or state well-formedness: malformed raw configurations are precisely what the
failure relation must describe.

## Failure predicates

The relation uses semantic evidence rather than boolean equalities:

- `TNoSlotAt index ctx` means no `TAt` derivation exists for the lookup.
- `TDeadResource id state` covers never-allocated and already-deleted cases.
- `TDuplicateResource id state` covers allocated and deleted history.
- `TActiveResourceLoan id state` is `MemLoanResource id state.active`.
- `TMissingLoan loan state` is `NotMemLoanId loan state.active`.
- `TDuplicateLoan loan state` is `MemLoanId loan state.seen`.
- Slot classifications distinguish expected-move, non-owned, non-borrowed,
  invalid let-cleanup, and invalid borrow-return slots.
- `TLetValueMismatch`, `TIfConditionFailure`, and
  `TInvalidBorrowReturnShape` describe exact continuation failures.

`te-unsupported` has no producer in `tStepF`; therefore `TStepFails` has no
unsupported constructor.

## Constructor coverage

`TStepFails` mirrors every stuck branch of `tStepF`:

- terminal `Done` with empty continuation;
- duplicate allocation;
- variable lookup, unreadable slot, and unbound failures;
- move/delete ownership, liveness, and active-loan failures;
- read borrowedness, liveness, and unknown-loan failures;
- borrow-start ownership, liveness, and duplicate-loan failures;
- let-return invalid annotation and value/binding mismatch;
- let-body empty context, invalid cleanup slot, dead resource, and active loan;
- begin-return dead resource and active loan;
- if-return non-boolean type mismatch;
- borrow-return empty context, invalid head, malformed saved shape, and unknown
  loan.

Guard precedence is part of the relation: dead-resource checks precede loan
checks; borrow-start checks liveness before duplicate-loan; borrow-return checks
saved shape before active-loan membership.

## Proof structure

Forward failure-reflection lemmas connect semantic predicates to the executable
guards: absent lookup, false liveness, true duplicate allocation, false
no-active-loan, absent value slot, false slot-list equality, and true/false
borrow-return guards.

Helper lemmas prove stuck reflection for each computational family, then
`tStepFStuckSound` and `tStepFStuckComplete` dispatch over `TStepFails` and the
corresponding `tStepF` clauses.

## Non-vacuity

Closed probes inhabit `TStepFails` and apply the completeness theorem for every
error family, including:

- nonzero unbound indices and the var-slot zero-payload quirk;
- both dead-resource and duplicate-resource variants;
- active, unknown, and seen-only duplicate loans;
- all reachable let/if mismatch cases;
- malformed let-body and borrow-return contexts;
- multi-violation cases that pin guard precedence.

A negative probe proves `TStepFails config te-unsupported → bottom`.

## Proof boundary

AnTT proves the encoded failure relation and exact stuck reflection. The Rust
`proof_core` implementation remains tested by the independent oracle.

Deferred:

- direct correctness of Rust source or its representation;
- a typed-error completeness theorem relating failures to static diagnostics;
- unbounded termination;
- Typed Core/frontend correspondence;
- Lambda/Apply, modules, effects, and backend artifacts.
