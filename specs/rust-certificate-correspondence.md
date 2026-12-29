# M2.26 Rust-shaped proof-core certificate correspondence

## Purpose

M2.26 adds a versioned, serializable Rust proof-core certificate with a
vector-shaped run record and an independent checker. It also defines an AnTT
mirror of that artifact shape and proves checker reflection and safety.

This is an artifact correspondence, not direct verification of Rust source,
`u64`/`Vec`, serde, JSON, the Rust generator, or the Rust interpreter.

## Rust certificate schema

```rust
pub struct ProofCoreCertificate {
    pub version: u32,
    pub commitment: ProofCoreCommitment,
    pub run: ProofRunRecord,
}

pub struct ProofCoreCommitment {
    pub expr: ProofExpr,
    pub result_type: ProofType,
    pub events: Vec<TraceEvent>,
    pub value: ProofValue,
    pub final_state: ProofState,
}

pub struct ProofRunRecord {
    pub steps: Vec<ProofConfig>,
    pub step_events: Vec<Vec<TraceEvent>>,
}
```

`steps` includes the initial and final configurations. `step_events[i]`
describes the transition from `steps[i]` to `steps[i + 1]`.

The independent checker requires:

1. version 1;
2. non-empty `steps` and `steps.len() == step_events.len() + 1`;
3. closed typing via `has_type(&[], expr, result_type)`;
4. initial configuration equals `tc-eval nil expr bInitial nil`;
5. final configuration equals `tc-done nil value final_state nil`;
6. flattened step events equal committed events;
7. every zipped Rust `step` result equals the submitted transition.

The checker does not call `run`, the certificate generator, or proof emitters.
It rejects unsupported trace events explicitly.

## AnTT mirror

```text
data RProofCoreCertificate : Type 0 where
  mk-r-proof-core-certificate :
    Nat → RProofCoreCommitment → RProofRunRecord → RProofCoreCertificate
```

The mirror uses the same AnTT semantic types as M2.25 but keeps the Rust vector
shape. `rCertificateToAnTT` converts the vector record into the linked
`TRunRecord` required by M2.25.

`rCheckCertificate` independently checks version, inference, endpoints,
flattened events, and every vector transition. It returns the converted AnTT
certificate only when all gates pass.

## Theorems

```text
rCheckCertificateSound :
  rCheckCertificate cert = some antt →
  tCheckCertificate antt = b-true × ProofCoreCertificateOK antt

rCertificateRoundTrip :
  CanonicalRun run →
  rCertificateToAnTT
    (rCertificateOf (mk-proof-core-certificate commitment run)) =
    some (mk-proof-core-certificate commitment run)

rCheckCertificateCompleteCanonical :
  ProofCoreCertificateOK antt →
  rCheckCertificate (rCertificateOf antt) = some antt

rCheckCertificateCommittedSound :
  rCheckCertificate cert =
    some (mk-proof-core-certificate commitment run) →
  CommittedProofCoreSafety commitment ...
```

Canonical round-trip completeness converts every M2.25 accepted certificate
into the Rust-shaped vector representation and proves the Rust-shaped checker
accepts it.

## Canonical proof emission

Rust emits a concrete `RProofCoreCertificate`, a checker equality proof, and a
`CommittedProofCoreSafety` theorem obtained from `rCheckCertificateCommittedSound`.
The CLI adds `emit-proof-core-certificate` and `check-proof-core-certificate`.
The checker regenerates canonical source and invokes the real AnTT facade.

## Non-vacuity

Accepted probes: unit, delete, and borrow/read/end certificates.

Rejected probes: wrong version, empty/malformed record, wrong result, wrong
initial/final configuration, wrong flattened events, forged step, extra
terminal step, ill-typed delete, and unsafe borrow read.

## Proof boundary

Proved in AnTT: the Rust-shaped artifact checker, conversion round trip,
canonical completeness, and the bridge to `CommittedProofCoreSafety`.

Tested: Rust DTO/serde, Rust checker, canonical emitter, byte equality, CLI, and
real AnTT admission.

Deferred: direct Rust correctness, `u64`/`Vec`/serde/JSON correctness, generator
and interpreter correctness, unbounded termination, Typed Core/frontend,
contracts, effects, functions, modules, and full receipt-to-program semantics.
M2.27 proves the specialized proof-core receipt claim binding; SHA-256, facade
correctness, and the Rust receipt envelope remain trusted or tested.
