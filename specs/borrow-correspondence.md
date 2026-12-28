# M2.10 borrow-trace correspondence

## Purpose

M2.9 adds a trace-level borrow safety extension without changing the proved
resource `State`/`Lower` relation. It generates a canonical borrow trace from a
restricted Typed Core fragment and proves that trace safe in AnTT.

This is not a borrow-aware expression lowering. It is a concrete
program-to-trace correspondence with a machine-checked trace safety proof.

## AnTT extension

`Loan` pairs a resource ID with a loan ID. `BState` tracks allocated resources,
deleted resources, active loans, and seen loans. `BEvent` wraps resource events
and adds borrow start/end/read events.

`BorrowTraceSafeFrom` is an inductive trace validator. It requires:

- no delete/drop while a resource has an active loan;
- no borrow of a deleted resource;
- fresh loan IDs;
- active loans for reads;
- matched loan termination.

`borrowTraceSafeSound` derives `BNoDuplicateFreeFrom` from a safe trace.
`CommittedBorrowSemanticSafety` packages trace safety, no-duplicate-free
evidence, and a closed active-loan set under a `ProgramCommitment`.

## Canonical generator

`encode_borrow_correspondence` supports the nested resource fragment plus:

- `with-borrow` over a lexically owned handle;
- `read` of the active borrower;
- nested and repeated borrows;
- resource allocation/deletion/drop inside the borrow body.

It emits a concrete `BEvent` list, final `BState`, and a
`BorrowTraceSafeFrom` proof term. `emit_borrow_correspondence_proof` appends a
`tipoBorrowSemanticSafety` theorem to the base AnTT source.

M2.10 upgrades this trace-level result to structural `BorrowLower` proofs; see
`specs/borrow-lowering.md`. The trace-level generator remains available for
compatibility and independent trace evidence.

`--correspondence --theorem tipoBorrowSemanticSafety` selects the borrow trace
generator. The same certificate, receipt binding, and erasure paths used by
resource correspondence apply.

```sh
tipo emit-borrow-correspondence-proof program.scm contract.scm base.antt
tipo certify program.scm contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
tipo verify program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
tipo verify-erasure program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoBorrowSemanticSafety
```

## Proof boundary

The generated borrow trace and safety proof are checked by AnTT. The Rust
trace encoder and certificate wiring are tested, not proved. M2.9 does not
provide a borrow-aware `Lower` relation, raw borrow executability theorem,
quantified function contracts, module certificates, or backend verification.
