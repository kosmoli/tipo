# M1.2 resource semantics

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
- `DoubleDelete(ResourceId)`
- `InvalidDelete(ResourceId)`
- `UseAfterFree(ResourceId)`
- `DeleteWhileBorrowed(ResourceId)`
- `MoveWhileBorrowed(ResourceId)`
- `UseAfterMove(ResourceId)`
- `InvalidRead(ResourceId)`
- `UseAfterBorrowEnd { resource, loan }`

`ResourceSafe(trace)` holds iff `validate_trace(trace)` succeeds. The validator
is an independent state machine that checks:

- allocation freshness and resource liveness;
- delete/move without active loans;
- loan existence, resource ownership, and borrow matching;
- read only while the loan is active;
- no active loan remains at the end of the trace;
- no explicit error event occurs.

`no_double_delete` remains a smaller compatibility predicate, but it is not the
acceptance criterion.

The AnTT proof uses a smaller abstract machine with allocation, successful
deletion, double delete, and invalid delete. `NoDuplicateDeleteFrom` carries
the deleted-ID set and rules out repeated successful deletes. `WellFormedState`
requires no duplicates in `allocated`/`deleted` and `deleted ⊆ allocated`.
`rawStepPreservesWellFormed` proves successful raw steps preserve these
invariants; allocation additionally requires the next ID to be fresh.
