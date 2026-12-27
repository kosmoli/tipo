# M2.6 AnTT facade and cache isolation

## Purpose

The facade invokes an external AnTT checker as an untrusted subprocess and
returns a machine-readable receipt. It does not trust checker exit status
alone: it verifies the checker version, optional source commit, declaration
counts, and requested theorem type.

## Configuration

`AnttConfig` contains:

- executable path;
- expected version prefix;
- optional source checkout and expected commit;
- extra environment variables.

The pinned defaults are recorded in `ANTT_EXPECTED_VERSION` and
`ANTT_EXPECTED_COMMIT`.

## Isolation

Each invocation creates a fresh temporary project containing:

```text
antt-project.json
Lib.antt
cache/
```

The facade sets `ANTT_CACHE_DIR` to that invocation's cache directory and runs
`check --no-cache` followed by `type --no-cache`. Temporary projects are removed
after receipt generation. No cache directory is reused across invocations.

## Receipt

`AnttReceipt` commits to:

- proof source SHA-256;
- theorem name and printed type;
- theorem-type SHA-256;
- admitted/rejected/holes counts;
- checker version;
- optional source commit.

`verify_antt_receipt` re-runs the checker and requires exact receipt equality.

## CLI

```sh
ANTT_BIN=/path/to/antt ANTT_SOURCE=/path/to/rattle \
  tipo check-antt proofs/minimal/Lib.antt programCorrectSemanticSafety
```

## Proof boundary

The facade is executable and mutation-tested, not proved. A receipt establishes
that the supplied proof source passed the configured external checker and that
the requested theorem has the printed type. M2.6 can bind that receipt to
program/spec/IR commitments; see `specs/antt-binding.md`. It does not prove that
the theorem corresponds to a tipo program, that the checker is correct, or that
the binding is semantically sound.
