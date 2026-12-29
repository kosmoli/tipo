# M2.14 expression semantics

## Purpose

M2.14 introduces a typed expression machine above the existing abstract resource
and borrow states. The machine is intentionally smaller than the Rust frontend:
it covers the pure resource expression fragment needed to state and prove type
preservation, progress, no-use-after-free, and borrow safety independently of the
Rust resolver, typechecker, lowering, and certificate code.

Function values, function application, closures, modules, effects, quantified
contracts, and backend artifacts are deferred from the M2.14 `T*` machine.
M2.28 adds a parallel `F*` layer for first-order unary functions, but it is not
yet integrated with this machine. Integer values are represented by `Nat`;
negative integers are outside this milestone. These exclusions are part of the
specification, not implicit approximations.

## Abstract syntax

```text
TType ::= Unit | Bool | Int | Handle | Ref

TValue ::= Unit
         | Bool BBool
         | Int Nat
         | Handle Nat

TBinding ::= Unit | Bool | Int | Owned | BorrowedOwner | Moved | Deleted
           | Borrowed

TSlot ::= Unit
        | Bool BBool
        | Int Nat
        | Owned Nat
        | BorrowedOwner Nat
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
        | WithBorrow Owner TExpr
        | Read Nat
```

`Let` carries the static type of its value expression. `WithBorrow` carries the
owner index; the machine allocates the next loan identity on entry. Variables
are de Bruijn indices into a lexical context.

## Typing relation

`THasType bindings expr ty` judges an expression in a static binding
context. The relation has one constructor per expression form.

Key rules:

- literals and `new-handle` have their obvious types;
- `var` obtains its type from the indexed binding;
- `let` requires a legal binding for the value type and checks the body in the
  extended context;
- `begin` checks both expressions and has the type of the second;
- `if` requires a Boolean condition and equal branch types;
- `move` and `delete` require an `Owned` binding;
- `with-borrow` requires an ownable owner (`Owned` or `BorrowedOwner`), marks
  that owner as borrowed for the body, pushes a `Borrowed` binding, and requires
  a result that is not `Ref`;
- `read` requires a `Borrowed` binding and returns `Unit`.

A `Ref` value cannot be bound by `let` in this milestone. Borrows are lexical and
are accessed through `read`; they do not escape their `with-borrow` body. No
expression form produces a `Ref` value in this fragment, and plain variable
reads of borrowed slots are rejected.

## Runtime contexts and configurations

Runtime slots retain the concrete copy value or resource/loan identity. A
configuration is a small-step machine with an explicit continuation stack:

```text
TCont ::= Let TContext TType TExpr
        | LetBody TContext TType TExpr
        | Begin TContext TExpr
        | If TContext TExpr TExpr
        | Borrow TContext TContext Resource Loan

TConfig ::= Eval TContext TExpr BState (List TCont)
          | Done TContext TValue BState (List TCont)
```

`TConfigHasType config result` combines expression or value typing with
continuation typing. `TSafeConfig` carries abstract-state well-formedness and
value liveness; `TReadyConfig` carries runtime-context consistency for progress.
`TCtxConsistent` relates owned, borrowed-owner, moved, deleted, and borrowed
slots to the abstract `BState`. An `Owned` slot additionally requires that no
loan is active on its resource.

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
  TSafeConfig config ->
  TReadyConfig config ->
  TProgress config

tStepTraceSafe:
  TConfigHasType config result ->
  TSafeConfig config ->
  TStep config events next ->
  BorrowTraceSafeFrom config.state events next.state

tStepsTraceSafe:
  TConfigHasType config result ->
  TSafeConfig config ->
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
- `has_type(bindings, expr, ty) -> Result<(), ProofTypeError>`;
- `step(config) -> Result<(Vec<TraceEvent>, ProofConfig), ProofStepError>`;
- `run(config) -> Result<ProofRun, ProofStepError>`;
- `config_has_type`, `ctx_consistent`, and `resource_safe` checks used by tests.

The Rust layer is a tested mirror, not a proved correctness relation. M2.14 does
not claim that the Rust mirror is semantically equivalent to AnTT.

## Non-vacuity and mutation

The milestone includes machine-checked witnesses for:

- a well-typed allocation/delete run;
- a well-typed borrow/read run with balanced loans and a scope drop;
- rejection of an ill-typed expression;
- a bad raw event probe that cannot satisfy `BorrowTraceSafeFrom`.

Proof-source mutation must replace each of `tStepPreservesType`, `tProgress`, and
`tStepsTraceSafe` with a false or trivial statement and verify that AnTT rejects
it. Rust behavior mutation must disable the typing guard, progress dispatch, and
trace-safety check independently and observe runtime failures in named tests.
