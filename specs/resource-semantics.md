# M0 resource semantics

Resources are abstract handles with logical allocation IDs. A handle is
`Owned`, `Moved`, or `Deleted`. A read-only borrow is active only inside the
lexical scope of `with-borrow`.

The raw semantics records errors in the trace; it does not preemptively reject
invalid resource operations. This is required so `NoDoubleDelete(trace)` is a
non-vacuous theorem.

Required trace events:

- `Allocate(ResourceId)`
- `Move(ResourceId)`
- `BorrowStart(ResourceId)`
- `BorrowEnd(ResourceId)`
- `ReadBorrow(ResourceId)`
- `Delete(ResourceId)`
- `DoubleDelete(ResourceId)`
- `UseAfterFree(ResourceId)`
- `DeleteWhileBorrowed(ResourceId)`
- `UseAfterMove(ResourceId)`

`NoDoubleDelete(trace)` holds iff no resource ID has more than one `Delete`
event and no `DoubleDelete` event occurs.
