# M1.0 intermediate representations

## Pipeline

```text
Scheme Datum → Surface AST → Resolved AST → Typed Core
```

M1.0 implements these three Rust IRs. It does not yet add functions, closures,
modules, contracts, proof generation, or a backend.

## Surface AST

`Expr` preserves user-facing names and source spans. It is produced by the
Scheme reader and core parser.

## Resolved AST

`ResolvedExpr` replaces every variable reference with a `BindingId`.

Rules:

- `BindingId` values are allocated by a monotonic allocator owned by the name
  resolver.
- The allocator is never rolled back when checking alternative branches.
- `let` resolves its value before the new binder enters scope.
- `with-borrow` resolves its owner before the borrower binder enters scope.
- Shadowing restores the previous name mapping after the inner scope.
- Alpha-equivalent programs receive the same `BindingId` sequence.

## Typed Core

`TypedExpr` carries:

```rust
struct TypedExpr {
    kind: TypedExprKind,
    ty: Type,
    ownership: Ownership,
    span: Span,
}

enum Ownership {
    Copy,
    Owned,
    Borrowed(RegionId),
}
```

Ownership propagates through `if`, `begin`, `let`, and `with-borrow`. The
checker no longer decides whether a Handle is owned by matching Surface AST
constructors.

## Identity separation

| Identity | Stage | Meaning |
|---|---|---|
| `BindingId` | Resolved AST | Lexical binding |
| `RegionId` | Typed Core | Lexical borrow region |
| `ResourceId` | Runtime | Allocated resource instance |
| `LoanId` | Runtime | One borrow generation |

## Frozen invariants

- A `BindingId` is unique within a resolved declaration.
- Variable references point to the nearest enclosing binder.
- Branch-local bindings do not leak into the join state.
- `Handle` values require `Ownership::Owned` when bound by `let`.
- `Ref` values are copyable only inside their borrow region.
- Borrow results cannot escape their region.

## Trust boundary

The AnTT development still proves the abstract allocation/deletion machine.
M1.0 does not prove the resolver, Typed Core, checker, or lowering.
