# M0 minimal core

## Expressions

```text
x | n | #t | #f | (unit)
| (new-handle)
| (let ((x e)) body)
| (if e then-e else-e)
| (begin e ...)
| (move x)
| (delete x)
| (borrow x)
| (with-borrow x y body)
| (read y)
```

## Types

```text
Int | Bool | Unit | Handle | Ref Region
```

M0 has no function types. `Ref` is a lexical read-only borrow.

## Declaration matching

M0 freezes the data model for `declare`/`define`/`contract`, but the executable
prototype only parses expressions. Signature matching is implemented in M1.
