# M2.2 Ownership IR

## Role

The Ownership IR makes resource cleanup scheduling explicit. `lower.rs` is the
only component that decides where PureDrop and borrow-end actions are inserted;
`eval_ownership.rs` executes those actions without re-deriving cleanup policy
from source syntax.

## Nodes

`OwnedExpr` preserves the source span and lexical `BindingId` of every Typed or
Resolved node. Resource-relevant nodes carry explicit cleanup plans:

- `Let`: scope-exit binding drop.
- `Lambda`: callee-return parameter drop.
- `Begin`: non-tail temporary drops and an error-tail drop.
- `If`: non-boolean condition discard.
- `Apply`: argument discard on callee error and non-callable error.
- `WithBorrow`: explicit `EndBorrow`.
- `OwnedProgram`: module-exit global drops.

`CleanupAction` is one of `DropBinding`, `DiscardResult`, `EndBorrow`, or
`DropGlobal`. Binding drops preserve the returned resource when required.

## Lowering

`lower_typed` and `lower_resolved` share one recursive lowering implementation.
Typed lowering uses `Ownership::Owned` to decide whether a cleanup obligation
exists. Raw lowering conservatively emits guards for all value positions; the
runtime action is a no-op for non-handle values.

Lowering does not renumber `BindingId`. Node identity remains the source span,
and cleanup identity is `(span, reason, binding)`.

## Coverage

`check_coverage_expr` and `check_coverage_module` independently recompute the
expected cleanup obligations from Typed Core and compare them with the cleanup
nodes in the Ownership IR. Coverage requires:

- identical structural node shape and spans;
- exactly one matching cleanup for every obligation;
- no duplicate or orphan cleanup nodes;
- matching cleanup reason and action kind.

Coverage is a structural completeness check, not an ownership-safety proof.

## Evaluation

Public `eval` and `eval_module` lower Resolved AST and execute the Ownership IR.
Checked CLI execution lowers the already-checked Typed Core with `eval_typed` or
`eval_typed_module`, then applies trace replay, runtime type, and terminal
resource validation.

## Certificate binding

M2.2 certificates commit to the Typed IR digest, canonical Ownership IR digest,
and coverage digest. The independent checker recomputes all three from the
authoritative Typed Core; it never trusts a submitted lowering. See
`specs/certificate.md`.

## Proof boundary

The Rust lowering and coverage checker are tested, not proved. The AnTT
`Lower`/`CoveredLower` relation proves a corresponding contract for a minimal
expression language: certified lowerings are well-typed, executable, safe, and
account for every allocated resource as deleted or returned.
