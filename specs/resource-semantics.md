# M0.2 resource semantics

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

`ResourceSafe(trace)` holds iff:

- no resource ID has more than one `Delete` event;
- no error event from the list above occurs.

The AnTT proof uses a smaller abstract machine with allocation, successful
deletion, double delete, and invalid delete. `NoDuplicateDeleteFrom` carries
the deleted-ID set and rules out repeated successful deletes. The Rust model
additionally covers move, borrow, and read errors, including expired loans.
