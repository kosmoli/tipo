# M1.0 minimal core

## Expressions

```text
x | n | #t | #f | (unit)
| (new-handle)
| (let ((x e)) body)
| (if e then-e else-e)
| (begin e ...)
| (move x)
| (delete x)
| (with-borrow x y body)
| (read y)
```

Standalone `(borrow x)` is not part of M1.0. Borrowing is lexical and scoped by
`with-borrow`.

## Types

```text
Int | Bool | Unit | Handle | Ref Region
```

M1.0 has no function types. `Ref` is a lexical read-only borrow.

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

## Declaration matching

M1.0 freezes the data model for `declare`/`define`/`contract`, but the executable
prototype only parses expressions. Signature matching is implemented in M1.1.
