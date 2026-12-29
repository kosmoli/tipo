# M2.27 proof-core receipt claim binding

## Purpose

M2.27 binds a persisted AnTT receipt to the exact semantic claim of a canonical
proof-core certificate. Acceptance requires both an exact claim match and the
M2.26 certificate checker; the resulting artifact yields
`CommittedProofCoreSafety`.

This is a proof-carrying receipt/artifact binding. It does not prove SHA-256,
the external facade, Rust serde/JSON, the Rust checker/emitter, or direct Rust
correctness.

## AnTT claim model

```text
data ProofCoreReceiptClaim : Type 0 where
  mk-proof-core-receipt-claim :
    TExpr → TType → List BEvent → TValue → BState → ProofCoreReceiptClaim

data RProofCoreReceipt : Type 0 where
  mk-r-proof-core-receipt :
    RProofCoreCertificate → ProofCoreReceiptClaim → RProofCoreReceipt
```

`rCanonicalClaim` derives the claim from the certificate commitment.
`rClaimEqB` compares expression, result type, events, value, and final state
using the existing structural boolean equalities.

`rCheckReceipt` accepts only when the submitted claim equals the canonical
claim and `rCheckCertificate` accepts the certificate.

## Acceptance and theorems

```text
data RProofCoreReceiptOK :
  RProofCoreReceipt → ProofCoreCertificate → Type 0 where
  mk-r-proof-core-receipt-ok :
    Id ProofCoreReceiptClaim (rReceiptClaim receipt) (rCanonicalClaim receipt) →
    RProofCoreCertificateOK (rReceiptCertificate receipt) antt →
    RProofCoreReceiptOK receipt antt

rCheckReceiptSound :
  rCheckReceipt receipt = some antt → RProofCoreReceiptOK receipt antt

rCheckReceiptComplete :
  RProofCoreReceiptOK receipt antt → rCheckReceipt receipt = some antt

rCheckReceiptCommittedSound :
  rCheckReceipt receipt =
    some (mk-proof-core-certificate commitment run) →
  Id ProofCoreReceiptClaim (rReceiptClaim receipt) (rCanonicalClaim receipt) ×
  CommittedProofCoreSafety commitment ...

rCheckReceiptCompleteCanonical :
  RProofCoreCertificateOK certificate antt →
  Id ProofCoreReceiptClaim claim (rCanonicalClaim (mk-r-proof-core-receipt certificate claim)) →
  rCheckReceipt (mk-r-proof-core-receipt certificate claim) = some antt
```

The soundness theorem preserves exact claim equality and safety. It is not a
digest-only or theorem-type-substring claim.

## Rust receipt binding

```rust
pub struct ProofCoreCertificateReceipt {
    pub certificate: ProofCoreCertificate,
    pub receipt: AnttReceipt,
}
```

Generation and verification require:

1. independent Rust certificate checking;
2. byte-identical canonical AnTT source regeneration;
3. receipt source digest equal to the canonical source bytes;
4. exact theorem name `m226CertificateCorrect`;
5. exact printed theorem type equal to the concrete
   `CommittedProofCoreSafety ...` type rendered from the certificate;
6. exact theorem-type digest;
7. facade re-execution and exact `AnttReceipt` equality.

The CLI adds `emit-proof-core-receipt` and `check-proof-core-receipt` while
preserving the M2.26 commands.

## Non-vacuity

Accepted: unit, delete, and borrow/read/end receipts.

Rejected: wrong expression/result/events/value/final-state claims, swapped
receipts, wrong theorem name, product or decoy theorem types, tampered source or
theorem-type digests, tampered counts/checker identity, forged steps, extra
terminal steps, wrong endpoints, ill-typed delete, and unsafe borrow read.

## Proof boundary

Proved in AnTT: exact receipt claim equality, checker reflection, canonical
completeness, and the committed-safety bridge.

Tested: Rust receipt DTO/serde, exact theorem-type renderer, source/type digest
checks, facade re-verification, canonical source comparison, and CLI.

Deferred: SHA-256 correctness/collision resistance, facade correctness, raw
string-to-claim decoding, Rust DTO/checker/emitter correctness, full source or
Typed Core correspondence, effects, contracts, functions/modules, open runs,
negative integers, unbounded termination, Lambda/Apply, closures, globals, and
module execution.
