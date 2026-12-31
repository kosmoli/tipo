# M2.43 Rust function run-recorder mirror

## Purpose

M2.43 mirrors the M2.41 abstract `F*` run recorder in Rust `proof_core` and
pins the exact loop/outcome/record contract with absolute and differential
tests.

This is a **tested mirror**, not a proof that Rust `run_f` equals AnTT `fRunF`.
No new AnTT theorem is added.

## Shared record

Move the existing vector-backed certificate record into `proof_core` and
re-export it from `proof_core_certificate`:

```rust
pub const PROOF_CORE_RUN_FUEL: usize = 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProofRunRecord {
    pub steps: Vec<ProofConfig>,
    pub step_events: Vec<Vec<TraceEvent>>,
}
```

The vector shape avoids recursive serde depth issues and remains compatible
with the existing canonical linked-record renderer.

## Payload-free result

```rust
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum ProofRunResult {
    Done(ProofRunRecord),
    Stuck(ProofRunRecord),
    Limit(ProofRunRecord),
}
```

`Stuck` intentionally carries no diagnostic payload. The legacy `run` path
retains exact `ProofStepError` values through a private detailed exit type.

## Loop contract

```rust
pub fn run_f(fuel: usize, config: ProofConfig) -> ProofRunResult
```

1. `fuel == 0` returns `Limit` without terminal or step checks.
2. Before each permitted iteration, `Done { kont, .. } if kont.is_empty()`
   returns `Done`.
3. A successful step appends its configuration and per-step events.
4. A step error returns `Stuck` with the successful prefix only.
5. Exhausting fuel returns `Limit`, even when the last transition reached a
   terminal configuration.
6. Stuck at the start of the final permitted iteration returns `Stuck`.

The existing `run(config)` uses the same loop with
`PROOF_CORE_RUN_FUEL`, maps `Done` to `ProofRun`, `Stuck` to the original
`ProofStepError`, and `Limit` to `ProofStepError::StepLimit`.

## Accessors

`ProofRunRecord` exposes `initial`, `current`, `count`, `configs`,
`step_events`, chronological `events`, and `is_well_formed`. Empty or malformed
records are representable through public fields/deserialization, so endpoint
accessors return `Option`.

`ProofRunResult` exposes `record`, `events`, and `is_done`/`is_stuck`/
`is_limit`.

## Required tests

- Zero-fuel terminal and nonterminal configurations return `Limit`.
- Positive-fuel terminal returns zero-step `Done`.
- Unit and new-handle runs return `Limit` at fuel 1 and `Done` at fuel 2.
- Immediate and prefixed stuck runs preserve the successful prefix.
- Let-drop preserves exact per-step and flattened event order.
- Terminal reached on the last permitted transition returns `Limit`.
- Stuck on the last permitted iteration returns `Stuck`.
- 1023/1024 transition boundaries are pinned independently of production
  helpers.
- Legacy `run` parity and exact error mapping are preserved.
- Serde round-trips preserve complete records and reject unknown fields.

## Proof boundary

Tested: Rust recorder conformance to the M2.41 loop/outcome/record contract,
independent-oracle agreement, and legacy wrapper compatibility.

Deferred: direct Rust correctness, Rust `step` equals AnTT `fStepF`, vector
record equals linked `FRunRecord`, Rust fuel arithmetic equals Nat, Rust error
payloads correspond to `FStepFails`, Rust `Done` implies `FEval`/safety/liveness,
unbounded termination, and a universal 1024-step success bound.
