# M2.1 trust model

Trusted in M2.1:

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
- Ownership IR lowering and cleanup coverage checking.

Not yet trusted or implemented:

- correctness of the Rust checker/evaluator with respect to the AnTT
  specification;
- source-to-IR correctness for the full language;
- certificate checker;
- macro expander;
- C backend;
- FFI.

The AnTT development proves the abstract allocation/free machine, total raw
execution, state invariants, and a minimal expression-lowering contract. It
does not cover the Rust Ownership IR, functions, lexical environments, implicit
drop scheduling in the implementation, or generated executables.
