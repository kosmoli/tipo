# M1.4 AnTT proof

`Lib.antt` proves:

```text
WellTypedFrom s ops final →
RawRuns ops s outcome →
Finished outcome final × NoDuplicateFreeFrom s.deleted (runTrace run)
```

`ResourceSafe trace` is defined as `NoDuplicateFreeFrom nil trace`. The
inductive predicate carries the freed-ID set, so a second successful delete or
drop of the same ID cannot construct a proof.

The raw semantics is intentionally total:

- `raw-alloc` creates a fresh logical ID.
- `raw-delete` succeeds only for a live allocated resource.
- `raw-double-stop` and `raw-invalid-stop` construct failing executions.
- `raw-drop` frees a live allocated resource and records `ev-drop`.
- `RawRuns` can therefore end in `ok`, `double-delete`, or `invalid-delete`.

`WellTypedFrom` carries the resource context. It only accepts allocation and
deletion sequences that preserve allocation and liveness.

`WellFormedState` requires no duplicates in `allocated` and `deleted`,
`deleted ⊆ allocated`, and `AllBelow nextId allocated`. `initialWellFormed`
proves the initial state is well-formed. `rawStepPreservesWellFormed` proves
successful raw steps preserve the invariant without an extra premise, and
`wellTypedPreservesWellFormed` proves every well-typed operation sequence
preserves it.

The file also contains machine-checked non-vacuity probes:

- `badRawExecution`: `alloc → delete 0 → delete 0` has a raw failing execution.
- `badTraceNotSafe`: the resulting trace is not `ResourceSafe`.
- `invalidOpsNotWellTyped`: deleting an unallocated ID is ill-typed.
- `badOpsNotWellTyped`: the double-delete sequence is ill-typed.
- `duplicateDeleteNotSafe`: two successful delete events for one ID are not
  `ResourceSafe`.
- `dropTraceSafe`: allocation followed by PureDrop is safe.
- `duplicateDropNotSafe`: two successful drop events for one ID are unsafe.
- `invalidDropOpsNotWellTyped`: dropping an unallocated ID is ill-typed.

The Rust interpreter is an executable model of the same resource rules. This
theorem does not yet prove the Rust checker, source-to-IR lowering, macro
expander, or C backend.

Machine-check command:

```sh
ANTT_CACHE_DIR="$PWD/../../target/antt-cache-m14" \
  /path/to/antt check --no-cache Lib.antt
```

Verified result:

```text
Lib.antt: 63 declaration(s) admitted, 0 rejected, 0 with holes
```
