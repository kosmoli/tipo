# M1.4 formalization matrix

| Property | Status | Evidence |
|---|---|---|
| Abstract no double free | Proved | AnTT `NoDuplicateFreeFrom` covers `ev-delete` and `ev-drop` |
| Abstract state well-formedness | Proved | `initialWellFormed`, `rawStepPreservesWellFormed`, `wellTypedPreservesWellFormed` |
| Abstract executability | Proved | `well_typed_executes` |
| Concrete bad raw executions | Proved | Double-delete execution and ill-typed operation probes |
| Rust trace safety | Tested | `validate_trace` state machine and 15 trace tests |
| Rust ownership/borrow safety | Tested | Resource, module, and generated-program tests |
| PureDrop scheduling | Tested | Scope, parameter, temporary, moved, deleted, returned, and raw-error cases |
| Terminal reachability | Tested | 904 generated modules assert live = reachable |
| Runtime result type validity | Tested | `validate_runtime_value` and module property tests |
| Expression type preservation | Deferred | M2 proof-core work |
| Expression progress | Deferred | M2 proof-core work |
| General no use-after-free | Deferred | Requires expression-level AnTT semantics |
| General borrow safety | Deferred | Requires expression-level AnTT semantics |
| PureDrop has no external effect | Partially tested | Trace model records only `Drop`; no external-effect model yet |
| Checker/evaluator correctness | Deferred | Requires a separate correctness relation |

The AnTT development proves an abstract operation machine. It does not prove
the Rust resolver, checker, evaluator, implicit drop scheduler, trace validator,
lowering, certificate checker, or backend.
