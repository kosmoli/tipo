# M0 AnTT proof

`Lib.antt` proves:

```text
WellTyped ops ∧ Runs ops initial final trace → NoDoubleDelete trace
```

The proof is an invariant proof over an abstract resource machine:

- `op-alloc` creates a fresh logical ID and emits `ev-allocate`;
- `op-delete` requires the ID not to occur in the previous delete trace;
- `Runs` composes single-step executions;
- `NoDoubleDeleteFrom` carries the previous delete trace and rejects a second
  delete or any `ev-double-delete` event.

The Rust interpreter in `protos/reference-interpreter` is an executable model of
the same rules. The AnTT theorem does not claim to verify the Rust code, the
source-to-IR lowering, or the C backend.

Machine-check command:

```sh
ANTT_CACHE_DIR="$PWD/../../target/antt-cache-m0" \
  /path/to/antt check --no-cache Lib.antt
```

Verified result:

```text
Lib.antt: 18 declaration(s) admitted, 0 rejected, 0 with holes
```
