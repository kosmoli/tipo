# M2.13 borrow-aware expression lowering

## Purpose

M2.10 upgrades borrow correspondence from flattened traces to structural
expression lowering. `BorrowLower` follows `BExpr` shape and produces a
concrete `BEvent` trace, value, final state, and context.

It does not modify the proved resource `State`/`Lower` relation and does not
introduce a new raw borrow executor.

## Relations

- `BSlot` tracks owned, moved, deleted, and borrowed lexical slots.
- `BVal` tracks unit, handle, and borrow values.
- `BExpr` mirrors the supported resource fragment and adds `with-borrow` and
  `read`.
- `BClean` decides moved/deleted/keep/drop at let exit.
- `BDiscard` decides unit/handle discard at non-tail `begin` positions.
- `BorrowLower` carries context, source state, trace, result, final state, and
  final context.

`bl-with-borrow` carries owner lookup, liveness, loan freshness, the structural
body lowering, and an `EndLoan` proof. `bl-read` carries borrower lookup and
active-loan evidence.

## Safety theorem

`borrowLowerTraceSafe` proves by induction that every `BorrowLower` yields a
`BorrowTraceSafeFrom` proof. M2.11 adds `borrowLowerResultLive` and concrete
terminal accounting evidence; see `specs/borrow-liveness-accounting.md`.
`CommittedBorrowLowerSemanticSafety` packages:

- a program commitment;
- the concrete `BExpr` and trace;
- structural lowering evidence;
- trace safety;
- a closed active-loan set;
- result liveness;
- concrete terminal accounting evidence.

M2.13 adds total raw execution and `borrowLowerExecutes`; see
`specs/borrow-raw-execution.md`.

M2.12 proves general accounting preservation with `borrowLowerAccounted`; see
`specs/borrow-accounting-preservation.md`.

## Canonical generation

`encode_borrow_lowering` recursively emits `BExpr`, trace, result, final state,
and a concrete `BorrowLower` proof term. `emit_borrow_lowering_proof` appends a
`tipoBorrowLowerSemanticSafety` theorem. The checker regenerates the source
byte-for-byte before facade verification.

## CLI

```sh
tipo emit-borrow-lowering-proof program.scm contract.scm base.antt
tipo certify program.scm contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
tipo verify program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
tipo verify-erasure program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowLowerSemanticSafety
```

## Proof boundary

The structural lowering, trace-safety theorem, result-liveness theorem,
general accounting-preservation theorem, and raw-run existence theorem are
machine-checked. The Rust encoder, byte-equality check, and certificate wiring
are tested, not proved. M2.13 does not prove quantified function contracts,
module certificates, or backend artifacts.
