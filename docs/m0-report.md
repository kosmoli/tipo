# M0 completion report

Date: 2026-12-23

## Delivered

- Rust workspace at the repository root.
- Minimal Scheme reader in `crates/tipo-syntax`.
- M0 core AST and parser in `crates/tipo-core`.
- Static resource checker for move, borrow, delete, and read.
- Raw reference semantics with logical resource IDs and error traces.
- CLI prototype `tipo check` and `tipo run`.
- AnTT resource-machine theorem in `proofs/minimal/Lib.antt`.
- One-command verification script `scripts/verify_m0.sh`.

## Verification

Command:

```sh
./scripts/verify_m0.sh
```

Result:

```text
[1/4] rustfmt
[2/4] clippy
[3/4] tests
[4/4] AnTT theorem
Lib.antt: 18 declaration(s) admitted, 0 rejected, 0 with holes
M0_VERIFY=PASS
```

Test counts:

- `tipo-syntax`: 7 reader tests.
- `tipo-core`: 16 resource/parser/trace tests.
- `tipo-reference-interpreter`: 3 CLI tests.
- Total: 26 tests, 0 failures.

AnTT statement:

```text
{ops : Ops} → {final : State} → {trace : Trace} →
WellTyped ops → Runs ops initial final trace → NoDoubleDelete trace
```

## Scope

M0 proves a trace invariant for an abstract resource machine. It does not yet
prove the Rust implementation, source-to-IR lowering, macro expander,
certificate checker, or C backend. Those remain explicit trust boundaries.

## Next milestone

M1 replaces the prototype checker with the pure resource kernel and expands the
formal development beyond the first trace invariant.
