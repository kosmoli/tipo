# M2.9 canonical program correspondence

## Purpose

M2.7 replaces structural receipt attachment with a canonical, machine-checked
correspondence for a restricted resource fragment. The checker regenerates the
proof source from authoritative Typed Core and contract, then requires the
receipt to match that exact source.

## Supported fragment

The canonical encoder supports:

- `(unit)`;
- `(new-handle)`;
- `let` bindings whose value is `(new-handle)`;
- `begin` sequences over supported expressions;
- `move` and `delete` of lexically bound handles by de Bruijn index;
- arbitrary nesting and shadowing of the above resource fragment.

Other expressions are rejected as unsupported rather than approximated.
Borrowing, conditionals, functions, modules, and effects remain outside the
canonical resource-lowering fragment. Borrowing has a separate trace-level
correspondence in `specs/borrow-correspondence.md`.

## Manifest

`CorrespondenceManifest` records:

- Typed IR, Ownership IR, specification, and coverage digests;
- encoded AnTT expression, ops, result, and final state;
- concrete `Lower` proof term;
- terminal accounting proof term;
- theorem name `tipoSemanticSafety`.

The recursive encoder tracks lexical `BindingId` entries, resource slots,
allocation order, deletion order, and the next resource ID. It generates
`At`, freshness, liveness, inequality, cleanup, discard, and accounting proof
terms from that model. Each digest is encoded as a 32-element `List Nat` in
`ProgramCommitment`.

## Generated theorem

The generated source appends to the base AnTT development:

```text
tipoLowering : Lower nil tipoExpr initial tipoOps tipoResult tipoFinal nil
tipoCovered : CoveredLower nil tipoExpr initial tipoOps tipoResult tipoFinal nil
tipoRun : RawRuns tipoOps initial (ok tipoFinal)
tipoSemanticSafety :
  CommittedSemanticSafety tipoProgramCommitment tipoExpr tipoOps tipoResult tipoFinal
```

`tipoSemanticSafety` is constructed from the machine-checked
`programCorrectSemanticSafety` theorem and the concrete `tipoCovered` proof.

## Checking

`check_correspondence_source` regenerates the expected source and requires byte
for byte equality. `check_certificate_with_correspondence` then invokes the
isolated AnTT facade on that canonical source and verifies the receipt.

`verify_erasure_with_correspondence` performs the same check before proof
erasure and computational re-execution.

## CLI

```sh
tipo emit-correspondence-proof program.scm contract.scm base.antt

tipo certify program.scm contract.scm \
  --correspondence --base-proof base.antt --theorem tipoSemanticSafety

tipo verify program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoSemanticSafety

tipo verify-erasure program.scm certificate.json contract.scm \
  --correspondence --base-proof base.antt --theorem tipoSemanticSafety
```

## Proof boundary

The generated `tipoCovered` and `tipoSemanticSafety` proofs are checked
by AnTT for the supported fragment. The Rust encoder, byte-equality check, and
certificate wiring are tested, not proved. M2.9 does not prove that the encoder
covers the full language, that every source program has a contract, or that the
theorem describes effects, borrows as expression lowering, functions, modules,
or backend artifacts.
