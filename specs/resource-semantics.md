# M2.1 resource semantics

Resources are abstract handles with logical allocation IDs. A handle is
`Owned`, `Moved`, or `Deleted`. A read-only borrow is active only inside the
lexical scope of `with-borrow`.

The raw semantics records errors in the trace; it does not preemptively reject
invalid resource operations. This makes `ResourceSafe(trace)` a non-vacuous
property.

Required trace events:

- `Allocate(ResourceId)`
- `Move(ResourceId)`
- `BorrowStart { resource, loan }`
- `BorrowEnd { resource, loan }`
- `ReadBorrow { resource, loan }`
- `Delete(ResourceId)`
- `Drop(ResourceId)` (PureDrop)
- `DoubleDelete(ResourceId)`
- `InvalidDelete(ResourceId)`
- `UseAfterFree(ResourceId)`
- `DeleteWhileBorrowed(ResourceId)`
- `DropWhileBorrowed(ResourceId)`
- `MoveWhileBorrowed(ResourceId)`
- `UseAfterMove(ResourceId)`
- `InvalidRead(ResourceId)`
- `UseAfterBorrowEnd { resource, loan }`

`ResourceSafe(trace)` holds iff `validate_trace(trace)` succeeds. The validator
is an independent state machine that checks:

- allocation freshness and resource liveness;
- delete/drop/move without active loans;
- loan existence, resource ownership, borrow matching, and historical LoanId
  uniqueness;
- read only while the loan is active;
- no active loan remains at the end of the trace;
- no explicit error event occurs.

`no_double_delete` remains a smaller compatibility predicate, but it is not the
acceptance criterion. `validate_runtime_value` separately checks that a returned
value matches its static type and that returned handles/borrows are still live.

## PureDrop

Owned handles are implicitly dropped when:

- a local binding leaves scope;
- a function parameter leaves the callee frame;
- an intermediate temporary result is discarded;
- a raw error unwinds an exiting scope.

Moved, deleted, and returned handles are not dropped. `Drop` is recorded before
the binding is removed. On raw errors, evaluation continues where possible to
collect diagnostics, but every owned temporary that cannot become the returned
value is discarded. This includes the final value of an erroring `begin`, a
non-boolean `if` condition, and an argument whose callee is not callable. The
original error is preserved and cleanup errors are appended to the trace.

The Ownership IR makes each cleanup site explicit. `lower.rs` emits
`DropBinding`, `DiscardResult`, `EndBorrow`, and `DropGlobal` nodes, and
`check_coverage_*` recomputes the expected obligations from Typed Core.

## Terminal reachability

For a successful checked execution:

```text
LiveResources(final_state) = ReachableResources(result)
```

`Int`, `Bool`, `Unit`, and non-capturing function values reach no resources. A
returned handle reaches exactly its resource. The 4,000 generated expressions,
904 generated modules, and 128 generated handle-return modules assert this
property.

## Trace/terminal consistency

Checked execution replays the trace independently and requires:

```text
Live(Replay(T)) = Live(Sf) = Reachable(v)
```

`replay_trace` returns a `ValidatedTrace` containing allocated IDs, freed IDs,
and active loans. `validate_execution` compares replayed liveness with the
interpreter's terminal state before accepting the result.

The AnTT proof uses a smaller abstract machine with allocation and a unified
`free FreeKind Nat` operation. `FreeKind` distinguishes explicit delete from
implicit drop while sharing liveness checks and failure rules.
`NoDuplicateFreeFrom` carries the freed-ID set and rules out repeated successful
frees. `WellFormedState` requires no duplicates in `allocated`/`deleted`,
`deleted ⊆ allocated`, and `AllBelow nextId allocated`. `rawTotal` proves every
finite operation sequence has a raw execution, including invalid and duplicate
free failures. The M2.1 `Lower` relation adds expression-level allocation,
move, delete, temporary discard, and scope cleanup; `CoveredLower` requires a
terminal accounting certificate.
`rawStepPreservesWellFormed` proves successful raw steps preserve these
invariants without an extra freshness premise, and
`wellTypedPreservesWellFormed` proves every well-typed operation sequence
preserves the invariant.
