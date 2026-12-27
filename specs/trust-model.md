# M2.0 trust model

Trusted in M2.0:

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
- trace replay and three-way resource consistency.

Not yet trusted or implemented:

- correctness of the Rust checker/evaluator with respect to the AnTT
  specification;
- source-to-IR correctness for the full language;
- certificate checker;
- macro expander;
- C backend;
- FFI.

The AnTT theorem covers the abstract allocation/free machine, total raw
execution, and state invariants. It does not cover functions, lexical
environments, implicit drop scheduling, the Rust implementation, or generated
executables.
