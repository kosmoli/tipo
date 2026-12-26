# M1.4 resource semantics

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
- delete/move without active loans;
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
the binding is removed. On raw errors, cleanup is best-effort: the original
error is preserved and cleanup errors are appended to the trace.

## Terminal reachability

For a successful checked execution:

```text
LiveResources(final_state) = ReachableResources(result)
```

`Int`, `Bool`, `Unit`, and non-capturing function values reach no resources. A
returned handle reaches exactly its resource. The 904 generated modules assert
this property.

The AnTT proof uses a smaller abstract machine with allocation, successful
deletion, double delete, and invalid delete. `NoDuplicateFreeFrom` carries
the deleted-ID set and rules out repeated successful frees. `WellFormedState`
requires no duplicates in `allocated`/`deleted`, `deleted ⊆ allocated`, and
`AllBelow nextId allocated`. `NoDuplicateFreeFrom` accepts both `ev-delete` and
`ev-drop`, so PureDrop is covered by the abstract free-operation theorem.
`rawStepPreservesWellFormed` proves successful raw steps preserve these
invariants without an extra freshness premise, and
`wellTypedPreservesWellFormed` proves every well-typed operation sequence
preserves the invariant.
