# M2.0 intermediate representations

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

## Module IR

M1.1 adds a module layer:

```text
Module { declarations, body }
ModuleDecl { name, ty: TypeExpr, value: Expr }
ResolvedModuleDecl { binder: BindingId, ty: TypeExpr, value: ResolvedExpr }
TypedModuleDecl { binder: BindingId, ty: Type, value: TypedExpr }
```

Top-level declarations are resolved sequentially. A function cannot refer to
itself, so recursion is rejected. Later declarations may call earlier ones.

## Functions

Surface syntax:

```scheme
(declare id (-> Int Int))
(define id (lambda (x) x))
(id 42)
```

`Type::Arrow { params, result }` is the Typed Core function type. M1.1 supports
one parameter per function.

Ownership transfer rules:

- `Handle` parameters consume an owned argument.
- Copy parameters copy their argument.
- A `Handle` result is owned by the caller.
- Function values are copyable, but closures are not supported.

## Frozen invariants

- A `BindingId` is unique within a resolved declaration.
- Variable references point to the nearest enclosing binder.
- Branch-local bindings do not leak into the join state.
- `Handle` values require `Ownership::Owned` when bound by `let`.
- `Ref` values are copyable only inside their borrow region.
- Borrow results cannot escape their region.
- A function body may reference its parameter and previous top-level
  declarations, but not outer lexical bindings.

## Runtime environment

M1.3 executes `ResolvedExpr` and `ResolvedModule` directly. Runtime locals are
stored in frames keyed by `BindingId`; globals are a separate map. Function calls
replace the caller frame stack with a fresh callee frame, so caller locals are
never visible. Function values carry their resolved body and declared type.

Top-level affine resources are rejected by the checker. The raw evaluator can
still execute them, preserving its role as an independent semantics.

## Cleanup and terminal state

The evaluator drops owned handles at lexical scope exit, callee return, and
intermediate temporary discard. Returned handles are excluded from cleanup.
Raw error paths also discard owned temporaries that cannot become the result.
`live_resources` and `reachable_resources` expose the terminal liveness
property, and `validate_execution` independently replays the trace before
checking runtime type and three-way resource consistency.

## Trust boundary

The AnTT development still proves the abstract allocation/deletion machine.
M2.0 does not prove the resolver, Typed Core, checker, or lowering.
