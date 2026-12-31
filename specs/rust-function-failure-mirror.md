# M2.44 Rust structured failure mirror

## Purpose

M2.44 adds a Rust-native structured failure classifier for the current
`proof_core` fragment and pins it against the M2.40 AnTT failure probes.

This is a **tested partial/overlap mirror**. It does not prove that Rust `step`
equals AnTT `fStepF`, and it does not change existing Rust execution semantics.

## Scope constraints

A literal constructor-for-constructor mirror is not currently possible:

- Rust `ProofConfig` has no static bindings or function/apply forms.
- Rust `Var(Owned)` remains a legacy `ExpectedMove(0)` failure; M2.44 does not
  change it to AnTT's live-check-and-move behavior.
- Rust `LetBody` restores the actual context tail; M2.44 does not add AnTT's
  saved-binding/context equality guards.
- Rust has `Begin` and borrow operations absent from the `F*` machine.

Unreachable AnTT function/apply variants are omitted. Rust-only failures are
represented explicitly rather than collapsed into a fake `F*` variant.

## Public API

```rust
pub enum ProofStepResult {
    Step { events: Vec<TraceEvent>, next: ProofConfig },
    Stuck,
}

pub enum ProofStepFails {
    AlreadyDone,
    Failure(ProofStepFailure),
}

pub fn step_f(config: &ProofConfig) -> ProofStepResult;
pub fn step_fails(config: &ProofConfig) -> Option<ProofStepFails>;

// Unchanged legacy API:
pub fn step(config: &ProofConfig)
    -> Result<(Vec<TraceEvent>, ProofConfig), ProofStepError>;
```

`step_f` discards diagnostics and mirrors payload-free `fs-stuck`.
`step_fails` exposes structured evidence and separates terminal `AlreadyDone`
from nonterminal failure. Legacy `step` and `run` keep their exact
`ProofStepError` values and display text.

## Structured failure inventory

AnTT-aligned classifications where the Rust semantics overlap:

- `NewDuplicateResource { resource, reason }`
- `VarUnbound { index }`
- `MoveUnbound`, `MoveNotOwned`, `MoveDeadResource`
- `DeleteUnbound`, `DeleteNotOwned`, `DeleteDeadResource`, `DeleteActiveLoan`
- `LetReturnNoBinding`, `LetReturnValueMismatch`, `LetReturnBorrowedOwner`
- `LetBodyNoContext`, `LetBodyCleanupInvalidSlot`,
  `LetBodyCleanupDeadResource`, `LetBodyCleanupActiveLoan`
- `IfNonBool { found }`

Rust-specific extensions:

- `VarOwned`, `VarBorrowedOwner`, `VarMoved`, `VarDeleted`, `VarBorrowed`
- `BeginDiscardDeadResource`, `BeginDiscardActiveLoan`
- `BorrowStartUnbound`, `BorrowStartNotOwnable`, `BorrowStartDeadResource`,
  `BorrowStartDuplicateLoan`
- `ReadUnbound`, `ReadNotBorrow`, `ReadDeadResource`, `ReadUnknownLoan`
- `BorrowReturnNoContext`, `BorrowReturnInvalidHead`, `BorrowReturnWrongResource`,
  `BorrowReturnWrongLoan`, `BorrowReturnWrongInnerContext`, `BorrowReturnUnknownLoan`

`DeadResourceReason` distinguishes `Unallocated` from `Deleted`.
`DuplicateResourceReason` distinguishes `Allocated` from `Deleted` and preserves
allocated-first precedence.

A `Legacy` fallback keeps the classifier total if a future `ProofStepError` is
added without a structured mapping. Known fixtures must never use it.

## Guard precedence

- Variable: lookup → slot shape.
- Move/delete: lookup → owned shape → liveness → active loan for delete.
- Let return: legal binding → value-slot match.
- Let body: nonempty context → cleanup slot classification; same-handle keep
  precedes liveness and loan checks.
- Begin discard: liveness → active loan.
- If: boolean value check.
- Borrow start: lookup → ownable shape → liveness → duplicate loan.
- Read: lookup → borrowed shape → liveness → active loan.
- Borrow return: context/head/resource/loan/inner-tail shape → active loan.
- Terminal: `Done/nil` is `AlreadyDone`; `Done/cons` dispatches on the head.

## Recorder integration

The private recorder exit retains both structured failure and exact legacy
error. `ProofRunResult::Stuck` remains payload-free; legacy `run` still returns
the original `ProofStepError`.

## Required tests

- Absolute structured variants for every reachable failure family.
- Nonzero indices/resource/loan IDs and exact payloads.
- Combined-failure fixtures proving guard order.
- Same-handle keep success contrasts.
- Terminal `AlreadyDone` versus nonterminal `Done/cons` failure.
- Legacy diagnostic parity, including intentional zero-index quirks.
- `step_f(c).is_stuck() == step_fails(c).is_some()`.
- `AlreadyDone` iff terminal.
- Existing oracle and M2.43 recorder regression coverage.

## Proof boundary

Proved remains M2.40's abstract `FStepFailure`/`FStepFails` reflection.

Tested by M2.44: finite Rust structured classification, guard precedence,
terminal separation, recorder integration, and exact legacy diagnostic
preservation for the supported Rust fragment.

Deferred: direct Rust correctness, exhaustive 26-constructor correspondence,
Rust `step = fStepF`, semantic Rust-error/`FStepFails` correspondence,
function/apply and borrow cross-fragment correspondence, frontend diagnostics,
Rust `Done → FEval`/safety/liveness, unbounded termination, and full-language
integration.
