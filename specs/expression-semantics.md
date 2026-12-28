# M2.14 expression semantics

## Purpose

M2.14 introduces a typed expression machine above the existing abstract resource
and borrow states. The machine is intentionally smaller than the Rust frontend:
it covers the pure resource expression fragment needed to state and prove type
preservation, progress, no-use-after-free, and borrow safety independently of the
Rust resolver, typechecker, lowering, and certificate code.

Function values, function application, closures, modules, effects, quantified
contracts, and backend artifacts are deferred. Integer values are represented by
`Nat`; negative integers are outside this milestone. These exclusions are part of
the specification, not implicit approximations.

## Abstract syntax

```text
TType ::= Unit | Bool | Int | Handle | Ref Loan

TValue ::= Unit
         | Bool BBool
         | Int Nat
         | Handle Nat

TBinding ::= Unit | Bool | Int | Owned | Moved | Deleted
           | Borrowed Resource Loan

TSlot ::= Unit
        | Bool BBool
        | Int Nat
        | Owned Nat
        | Moved Nat
        | Deleted Nat
        | Borrowed Resource Loan

TExpr ::= Unit
        | Bool BBool
        | Int Nat
        | NewHandle
        | Var Nat
        | Let TType TExpr TExpr
        | Begin TExpr TExpr
        | If TExpr TExpr TExpr
        | Move Nat
        | Delete Nat
        | WithBorrow Owner Loan TExpr
        | Read Nat
```

`Let` carries the static type of its value expression. `WithBorrow` carries the
owner index and the fresh loan identity. Variables are de Bruijn indices into a
lexical context.

## Typing relation

`THasType seen bindings expr ty` judges an expression in a static binding
context. `seen` is the list of loan identities already present in the abstract
state. The relation has one constructor per expression form.

Key rules:

- literals and `new-handle` have their obvious types;
- `var` obtains its type from the indexed binding;
- `let` requires a legal binding for the value type and checks the body in the
  extended context;
- `begin` checks both expressions and has the type of the second;
- `if` requires a Boolean condition and equal branch types;
- `move` and `delete` require an `Owned` binding;
- `with-borrow` requires an `Owned` owner, a fresh loan, a body checked with a
  `Borrowed` binding, and a result that does not contain the introduced loan;
- `read` requires a `Borrowed` binding and returns `Unit`.

A `Ref` value cannot be bound by `let` in this milestone. Borrows are lexical and
are accessed through `read`; they do not escape their `with-borrow` body.

## Runtime contexts and configurations

Runtime slots retain the concrete copy value or resource/loan identity. A
configuration is a small-step machine with an explicit continuation stack:

```text
TCont ::= Let TContext TType TExpr
        | Begin TContext TExpr
        | If TContext TExpr TExpr
        | Borrow TContext Resource Loan

TConfig ::= Eval TContext TExpr BState (List TCont)
          | Done TContext TValue BState (List TCont)
```

`TConfigHasType config result` combines expression or value typing, continuation
typing, and runtime-context consistency. `TCtxConsistent` relates owned, moved,
deleted, and borrowed slots to the abstract `BState`.

## Step relation and events

`TStep before events after` is a single small-step transition. Steps emit a
finite list of the existing `BEvent` values:

- allocation, delete, drop, borrow start, borrow end, and borrow read use the
  existing event constructors;
- all other steps emit `nil`;
- continuation return performs the matching borrow end or temporary drop.

`TSteps before events after` is the reflexive-transitive closure with event
append. The event alphabet contains no external-effect constructor, so this
milestone proves safety only for the pure resource subset.

## Theorem statements

The AnTT development must admit the following theorems with non-vacuous
witnesses:

```text
tStepPreservesType:
  TConfigHasType before result ->
  TStep before events after ->
  TConfigHasType after result

tStepsPreserveType:
  TConfigHasType before result ->
  TSteps before events after ->
  TConfigHasType after result

tProgress:
  TConfigHasType config result ->
  TProgress config

tStepTraceSafe:
  TConfigHasType config result ->
  TStep config events next ->
  BorrowTraceSafeFrom config.state events next.state

tStepsTraceSafe:
  TConfigHasType config result ->
  TSteps config events next ->
  BorrowTraceSafeFrom config.state events next.state

tClosedRunSafe:
  TConfigHasType (Eval nil expr bInitial nil) result ->
  TSteps (Eval nil expr bInitial nil) events (Done nil value final nil) ->
  BorrowTraceSafeFrom bInitial events final ×
  NoActiveLoans final.active
```

`tProgress` is a two-constructor predicate: either the configuration is already
`Done`, or a concrete `TStep` exists.

## Safety interpretation

`BorrowTraceSafeFrom` is the existing inductive safety relation. It excludes
invalid and duplicate frees, free-while-borrowed, use-after-free, duplicate or
unknown loans, and reads through inactive loans. Therefore `tStepsTraceSafe`
is the general no-use-after-free and borrow-safety theorem for every typed
execution in this fragment.

`tClosedRunSafe` additionally proves that a closed run has no active loans at
termination. Temporary and scope drops emit only `ev-drop`; no external effect
is represented.

## Rust mirror

`crates/tipo-core/src/proof_core.rs` mirrors the abstract syntax, typing relation,
configurations, and one-step machine. It provides:

- `ProofType`, `ProofValue`, `ProofBinding`, `ProofSlot`, `ProofExpr`,
  `ProofCont`, and `ProofConfig`;
- `has_type(seen, bindings, expr, ty) -> Result<(), ProofTypeError>`;
- `step(config) -> Result<(Vec<BEvent>, ProofConfig), ProofStepError>`;
- `run(config) -> Result<ProofRun, ProofStepError>`;
- `config_has_type`, `ctx_consistent`, and `trace_safe` checks used by tests.

The Rust layer is a tested mirror, not a proved correctness relation. M2.14 does
not claim that the Rust mirror is semantically equivalent to AnTT.

## Non-vacuity and mutation

The milestone includes machine-checked witnesses for:

- a well-typed allocation/move/delete run;
- a well-typed borrow/read run;
- rejection of an ill-typed expression;
- a bad raw event probe that cannot satisfy `BorrowTraceSafeFrom`.

Proof-source mutation must replace each of `tStepPreservesType`, `tProgress`, and
`tStepsTraceSafe` with a false or trivial statement and verify that AnTT rejects
it. Rust behavior mutation must disable the typing guard, progress dispatch, and
trace-safety check independently and observe runtime failures in named tests.
