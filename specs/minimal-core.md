# M2.1 minimal core

## Expressions

```text
x | n | #t | #f | (unit)
| (new-handle)
| (lambda (x) body)
| (f arg)
| (let ((x e)) body)
| (if e then-e else-e)
| (begin e ...)
| (move x)
| (delete x)
| (with-borrow x y body)
| (read y)
```

Standalone `(borrow x)` is not part of M1.1. Borrowing is lexical and scoped by
`with-borrow`.

## Types

```text
Int | Bool | Unit | Handle | Ref Region | (-> Param Result)
```

M1.1 has single-parameter function types. `Ref` is a lexical read-only borrow.

## Static rules

- Plain variable binding copies only `Int`, `Bool`, `Unit`, and `Ref`.
- `Handle` requires `new-handle` or an explicit `move`.
- `move` and `delete` are rejected while a borrow is active.
- A borrow result may not contain the region introduced by `with-borrow`.
- `let` restores the previous binding after its body, including shadowing.
- Static bindings use stable `BindingId` values; names are lookup keys only.
- `BindingId` allocation happens in the resolver and is monotonic across branches.
- Borrow counts are keyed by `BindingId` and zero-count entries are removed.
- `if` checks both branches from the same resource state and conservatively
  requires identical outer resource states at the join.
- `Typed Core` carries `Type` and `Ownership`; ownership propagates through
  compound expressions instead of matching Surface AST constructors.
- Top-level functions use independent `declare` signatures.
- Top-level affine resources are rejected; only functions and copy values may
  be declared globally.
- `Handle` parameters consume owned arguments; `Handle` results are owned.
- Function bodies may call previous top-level declarations.
- Recursion and closure capture are rejected.
- The evaluator executes an explicit Ownership IR with cleanup plans.
- Owned handles are implicitly dropped at scope exit, callee return, and
  temporary discard; moved, deleted, and returned handles are preserved.
- Raw error paths discard owned temporaries that cannot become the result.
- Checked execution requires trace replay, runtime type, and terminal liveness
  agreement.

## Declaration matching

M1.3 implements independent `declare` signatures for top-level functions. The
executable prototype supports one module and rejects duplicate declarations or
declarations after the module body. Contracts and proof generation remain out
of scope.

## M2.14 typed expression semantics

`specs/expression-semantics.md` defines a smaller typed expression machine for
proof development. It covers literals, allocation, variables, `let`, `begin`,
`if`, `move`, `delete`, lexical `with-borrow`, and `read`. Function values and
application remain outside this milestone.

The typing relation distinguishes `Owned` from `BorrowedOwner`; entering a
borrow marks the owner as borrowed for the body, so `move` and `delete` are
ill-typed until the borrow returns. The small-step machine carries explicit
continuations and emits the existing resource/borrow events. AnTT proves type
preservation, progress, trace safety, and closed-run loan balance. The Rust
`proof_core` module is a tested mirror only.
