# M2.1 formalization matrix

| Property | Status | Evidence |
|---|---|---|
| Abstract no double free | Proved | AnTT `NoDuplicateFreeFrom` covers `ev-delete` and `ev-drop` |
| Abstract state well-formedness | Proved | `initialWellFormed`, `rawStepPreservesWellFormed`, `wellTypedPreservesWellFormed` |
| Abstract executability | Proved | `well_typed_executes` |
| Abstract raw totality | Proved | `rawTotal` covers success, invalid free, and duplicate free |
| Concrete bad raw executions | Proved | Double-delete, double-drop, mixed delete/drop, and invalid-drop probes |
| Minimal expression lowering well-typedness | Proved | AnTT `loweringWellTyped` |
| Certified lowering terminal accounting | Proved | AnTT `CoveredLower`, `coveredLowerCorrect`, `closedLoweringCorrect` |
| Missing-Drop rejection | Proved | AnTT `omittedDropNoContract` |
| Rust trace safety | Tested | `validate_trace` state machine and 15 trace tests |
| Rust ownership/borrow safety | Tested | Resource, module, and generated-program tests |
| PureDrop scheduling | Tested | Explicit Ownership IR cleanup plans plus scope/parameter/temporary/raw-error cases |
| Rust lowering coverage | Tested | `check_coverage_expr` and `check_coverage_module` reject missing, duplicate, and misplaced cleanup |
| Terminal reachability | Tested | 4,000 expressions, 904 modules, and 128 handle-return modules |
| Trace/terminal consistency | Tested | `replay_trace` and `validate_execution` compare replayed and runtime liveness |
| Runtime result type validity | Tested | `validate_runtime_value` and module property tests |
| Expression type preservation | Deferred | M2 proof-core work |
| Expression progress | Deferred | M2 proof-core work |
| General no use-after-free | Deferred | Requires expression-level AnTT semantics |
| General borrow safety | Deferred | Requires expression-level AnTT semantics |
| PureDrop has no external effect | Partially tested | Trace model records only `Drop`; no external-effect model yet |
| Checker/evaluator correctness | Deferred | Requires a separate correctness relation |

The AnTT development proves an abstract operation machine and a minimal
expression-lowering contract. It does not prove the Rust resolver, checker,
Ownership IR lowering, coverage checker, evaluator, trace validator,
certificate checker, or backend.
