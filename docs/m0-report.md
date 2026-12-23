# M0 completion report (superseded)

Date: 2026-12-23

Status: **M0 did not pass formal review.** The initial implementation admitted
unsafe programs and the AnTT theorem did not connect `WellTyped` to resource
safety. See `docs/m0.1-report.md` for the corrected implementation and evidence.

## Initial deliverables

- Rust workspace at the repository root.
- Minimal Scheme reader in `crates/tipo-syntax`.
- M0 core AST and parser in `crates/tipo-core`.
- Static resource checker for move, borrow, delete, and read.
- Raw reference semantics with logical resource IDs and error traces.
- CLI prototype `tipo check` and `tipo run`.
- Initial AnTT resource-machine theorem in `proofs/minimal/Lib.antt`.

## Initial verification (not sufficient)

The initial script reported:

```text
Lib.antt: 18 declaration(s) admitted, 0 rejected, 0 with holes
M0_VERIFY=PASS
```

Review found that the theorem's `WellTyped` premise was unused, the raw semantics
could not express failure, and the Rust checker accepted double-delete,
borrow-escape, and scope-leak programs. The initial report is retained only as
history and must not be used as current acceptance evidence.
