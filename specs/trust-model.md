# M0 trust model

Trusted in M0:

- the syntax and operational semantics written under `specs/`;
- the AnTT kernel used to check `proofs/Minimal/Soundness.antt`;
- the Rust standard library and compiler toolchain.

Not yet trusted or implemented:

- source-to-IR lowering for the full language;
- certificate checker;
- macro expander;
- C backend;
- FFI.

The reference interpreter is a model, not a verified compiler backend.
