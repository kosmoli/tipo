# M0.1 trust model

Trusted in M0.1:

- the syntax and operational semantics written under `specs/`;
- the AnTT kernel used to check `proofs/minimal/Lib.antt`;
- the pinned Rust toolchain and AnTT build recorded in `docs/toolchain.md`;
- the Rust standard library and compiler toolchain.

Not yet trusted or implemented:

- correctness of the Rust checker with respect to the AnTT specification;
- source-to-IR lowering for the full language;
- certificate checker;
- macro expander;
- C backend;
- FFI.

The reference interpreter and static checker are executable models. The AnTT
theorem currently covers the abstract allocation/deletion machine, not the
Rust implementation or generated executable.
