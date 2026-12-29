# M2.25 proof-core certificate checker soundness

## Purpose

M2.25 defines an executable AnTT checker for closed proof-core run
certificates and proves soundness and completeness against an inductive
acceptance relation. Accepted certificates bridge to the existing
`CommittedProofCoreSafety` artifact.

The checker is restricted to closed runs from `bInitial` that finish at
`tc-done nil value final nil`. Functions, modules, effects, contracts,
environment metadata, digests, and open runs are outside this milestone.

## Certificate shape

```text
data ProofCoreCertificate : Type 0 where
  mk-proof-core-certificate :
    ProofCoreCommitment → TRunRecord → ProofCoreCertificate
```

`ProofCoreCommitment` is the existing commitment to expression, result type,
events, value, and final state. `TRunRecord` is the existing linked record of
initial/current configurations, per-step events, flattened events, and count.

Total projections recover the committed expression/result/events/value/final
state and construct the required initial and terminal configurations.

## Executable checker

Add total structural equality functions for events, values, states, expressions,
continuations, and configurations. Reuse the existing boolean equality and
soundness helpers for booleans, naturals, types, slots, and slot lists.

The checker computes:

- inference agreement via `tInfer nil expr = to-some result`;
- run initial configuration equality;
- run current configuration equality with the committed terminal;
- flattened event equality;
- every linked step against `tStepF`, including exact events and next
  configuration.

A stuck step, extra terminal step, wrong result, wrong final value, wrong
flattened trace, or forged per-step event makes the checker return `b-false`.

## Acceptance relation

```text
data ProofCoreCertificateOK : ProofCoreCertificate → Type 0 where
  proof-core-certificate-ok :
    THasType nil (pcExpr commitment) (pcResult commitment) →
    Id TConfig (tRunInitial run) (pcInitial commitment) →
    Id TConfig (tRunCurrent run) (pcTerminal commitment) →
    Id (List BEvent) (tRunEvents run) (pcEvents commitment) →
    TComputedRecordedSteps (pcInitial commitment) (pcTerminal commitment) run →
    ProofCoreCertificateOK (mk-proof-core-certificate commitment run)
```

`TComputedRecordedSteps` is the existing inductive relation that carries the
`tStepF` success equalities. Terminality is enforced by the final-configuration
equality.

## Theorems

```text
tCheckCertificateSound :
  Id BBool (tCheckCertificate certificate) b-true →
  ProofCoreCertificateOK certificate

tCheckCertificateComplete :
  ProofCoreCertificateOK certificate →
  Id BBool (tCheckCertificate certificate) b-true
```

The bridge theorem is:

```text
tCheckCertificateCommittedSound :
  Id BBool
    (tCheckCertificate
      (mk-proof-core-certificate
        (mk-proof-core-commitment expr result events value final) run)) b-true →
  CommittedProofCoreSafety
    (mk-proof-core-commitment expr result events value final)
    expr result events value final
```

For completeness relative to existing artifacts, construct a linked record from
any `TSteps` derivation and prove the executable checker accepts it:

```text
tStepsRecord :
  TSteps before events after → TRunRecord

tStepsRecordComputed :
  TSteps before events after →
  TSafeConfig before →
  TComputedRecordedSteps before after (tStepsRecord steps)

proofCoreCertificateOfCommitted :
  CommittedProofCoreSafety ... → ProofCoreCertificate

tCheckCertificateCommittedComplete :
  CommittedProofCoreSafety ... →
  Id BBool (tCheckCertificate (proofCoreCertificateOfCommitted certificate)) b-true
```

## Non-vacuity

Required probes:

- unit certificate accepted;
- delete and borrow committed certificates accepted by the completeness bridge;
- wrong result only rejected;
- wrong final value only rejected;
- wrong flattened events only rejected;
- forged per-step event rejected even when commitment events match the forgery;
- extra terminal step rejected;
- accepted ill-typed delete contradicts existing no-safety evidence;
- accepted unsafe borrow read contradicts existing no-safety evidence.

## Proof boundary

Proved in AnTT: the encoded boolean checker, its inductive acceptance relation,
their soundness/completeness, and the bridge to `CommittedProofCoreSafety`.

Deferred: direct correctness of Rust `proof_core`, the Rust-shaped DTO/checker,
JSON serde/canonicalization, and byte-equality implementation. M2.26 implements
and tests the Rust-shaped certificate/emitter/CLI and proves its AnTT artifact
correspondence, but metadata/environment/digest gates, effect and contract
gates, functions/modules, open runs, and direct Rust correctness remain outside
the proved checker.
