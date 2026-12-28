# M2.15 proof-core correspondence

## Purpose

M2.15 connects the Rust `proof_core` mirror to the proved M2.14 AnTT machine
through a canonical, proof-carrying run format. A Rust run is encoded as an AnTT
commitment plus concrete typing and step derivations. AnTT checks those
derivations and proves the encoded run safe.

This is a correctness relation for the **encoded run certificate**. It is not a
proof that the Rust generator, encoder, or interpreter is correct. Those remain
tested until a separate verified translation relates Rust execution to the
canonical encoding.

## Scope

In scope:

- the M2.14 pure resource expression fragment;
- closed runs starting from `ProofState::initial()` with empty context and
  continuation stack;
- canonical encoding of expressions, types, values, slots, states, events,
  continuations, and configurations;
- generation of `THasType`/`TConfigHasType` and `TSteps` proof terms;
- real AnTT admission of generated proofs;
- byte-identical regeneration and tamper rejection;
- CLI emission and checking of proof-core run certificates.

Out of scope:

- direct verification of Rust code;
- resolver, surface parser, Typed Core, Ownership IR, certificate pipeline, or
  backend correctness;
- functions, modules, effects, quantified contracts, and full-language
  correspondence;
- open runs, non-initial states, and negative integers.

Rust history vectors use `insert(0, ...)` so their order matches AnTT `cons` for
allocated, deleted, active, and seen entries. The M2.14 `begin` and `if`
continuations restore their saved context; M2.15 emits certificates only for
runs that actually complete under those rules and does not claim that every
typed expression terminates.

## AnTT certificate schema

```text
data ProofCoreCommitment : Type 0 where
  mk-proof-core-commitment :
    TExpr -> TType -> List BEvent -> TValue -> BState -> ProofCoreCommitment

data CommittedProofCoreSafety :
  ProofCoreCommitment -> TExpr -> TType -> List BEvent -> TValue -> BState -> Type 0 where
  committed-proof-core-safe :
    Id ProofCoreCommitment commitment
      (mk-proof-core-commitment expr result events value final) ->
    TConfigHasType (tc-eval nil expr bInitial nil) result ->
    TSteps (tc-eval nil expr bInitial nil) events (tc-done nil value final nil) ->
    BorrowTraceSafeFrom bInitial events final × NoActiveLoans final.active ->
    CommittedProofCoreSafety commitment expr result events value final

proofCoreRunSafe :
  CommittedProofCoreSafety
    (mk-proof-core-commitment expr result events value final)
    expr result events value final ->
  BorrowTraceSafeFrom bInitial events final × NoActiveLoans final.active
```

`proofCoreRunSafe` is a projection over `tClosedRunSafe`; the substantive
M2.15 work is the canonical certificate boundary and its checked concrete
instances. Generated proofs also carry initial and final typing:

```text
tipoProofRunCorrect :
  TConfigHasType tipoInitial tipoResult ×
  TConfigHasType tipoFinal tipoResult ×
  TSteps tipoInitial tipoEvents tipoFinal ×
  BorrowTraceSafeFrom bInitial tipoEvents tipoFinalState ×
  NoActiveLoans tipoFinalState.active
```

## Rust manifest and generator

`ProofRun` records the initial configuration, every intermediate configuration,
and the events emitted by each step in addition to the flattened event list and
final configuration.

```rust
pub struct ProofRun {
    pub events: Vec<TraceEvent>,
    pub step_events: Vec<Vec<TraceEvent>>,
    pub steps: Vec<ProofConfig>,
    pub config: ProofConfig,
}
```

The correspondence module exposes:

```rust
pub struct ProofCoreManifest {
    pub expression: String,
    pub result: String,
    pub events: String,
    pub value: String,
    pub final_state: String,
    pub typing: String,
    pub steps: String,
    pub theorem_name: String,
}

pub fn encode_proof_core_run(
    initial: &ProofConfig,
    result: ProofType,
    run: &ProofRun,
) -> Result<ProofCoreManifest, ProofCoreError>;

pub fn emit_proof_core_proof(
    base: &str,
    manifest: &ProofCoreManifest,
) -> String;

pub fn check_proof_core_source(
    initial: &ProofConfig,
    result: ProofType,
    run: &ProofRun,
    base: &str,
    theorem: &str,
    proof: &str,
) -> Result<ProofCoreManifest, ProofCoreError>;
```

The encoder rejects non-closed initial configurations, non-initial states,
ill-typed programs, inconsistent step recordings, unsupported events, and any
premise it cannot prove. It never emits placeholders or admits a partial proof.

## CLI

A JSON request describes a `ProofExpr` and expected result type:

```json
{
  "expr": {
    "Let": {
      "ty": "Handle",
      "value": "NewHandle",
      "body": { "Delete": 0 }
    }
  },
  "result": "Unit"
}
```

Commands:

```text
emit-proof-core-proof <request.json> <base-proof.antt>
check-proof-core <request.json> <proof.antt> <base-proof.antt> <theorem>
```

`emit-proof-core-proof` runs the Rust machine, encodes the manifest, and prints a
proof source. `check-proof-core` regenerates the source byte-for-byte and invokes
the existing isolated AnTT facade.

## Correctness and trust boundary

The generated theorem is checked by the pinned AnTT kernel. If admitted, it
proves that the encoded initial configuration is typed, the encoded steps form a
`TSteps` derivation, and the resulting trace is safe with no active loans at the
end.

The Rust generator is tested against real AnTT and against tampered proof
sources. This does not prove that Rust `step` implements the encoded relation for
all possible inputs; it proves every accepted canonical certificate and tests
the generator on the supported fragment.

## Non-vacuity and mutation

The milestone includes concrete certificates for:

- allocation followed by explicit delete;
- allocation, borrow/read, borrow end, and scope drop;
- a nested borrow run;
- rejection of an ill-typed request;
- rejection of a proof whose step or event list is changed.

Proof-source mutation replaces `proofCoreRunSafe` with a false statement and
requires AnTT rejection. Rust mutations disable typing validation, step
recording, and canonical regeneration independently and require named tests to
fail.
