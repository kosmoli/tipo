# M2.2 trust model

Trusted in M2.2:

- the syntax and operational semantics written under `specs/`;
- the AnTT kernel used to check `proofs/minimal/Lib.antt`;
- the pinned Rust toolchain and AnTT build recorded in `docs/toolchain.md`;
- the Rust standard library and compiler toolchain.

Implemented but not formally trusted:

- name resolution and `BindingId` allocation;
- static type and ownership checking;
- the Resolved AST evaluator and lexical runtime environment;
- the independent trace validator;
- runtime result type validation;
- PureDrop cleanup and terminal reachability checks;
- trace replay and three-way resource consistency;
- Ownership IR lowering and cleanup coverage checking;
- the independent derivation checker and SHA-256 digest commitments.

Not yet trusted or implemented:

- correctness of the Rust checker/evaluator with respect to the AnTT
  specification;
- source-to-IR correctness for the full language;
- specification parsing and `Satisfies` checking;
- module certificates;
- a proof that the Rust derivation checker implements the AnTT contract;
- macro expander;
- C backend;
- FFI.

The AnTT development proves the abstract allocation/free machine, total raw
execution, state invariants, and a minimal expression-lowering contract. The
M2.2 derivation checker is executable and tested, but not proved. It does not
cover specification satisfaction, module certificates, functions, borrows at
the certificate level, or generated executables.
