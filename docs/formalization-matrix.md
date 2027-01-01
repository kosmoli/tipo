# M2.48 formalization matrix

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
| Abstract ProgramCorrect → SemanticSafety | Proved | AnTT `programCorrectSemanticSafety` |
| Rust trace safety | Tested | `validate_trace` state machine and 15 trace tests |
| Rust ownership/borrow safety | Tested | Resource, module, and generated-program tests |
| PureDrop scheduling | Tested | Explicit Ownership IR cleanup plans plus scope/parameter/temporary/raw-error cases |
| Rust lowering coverage | Tested | `check_coverage_expr` and `check_coverage_module` reject missing, duplicate, and misplaced cleanup |
| Independent derivation checker | Tested | Certificate forgery suite rejects omitted drop, tampered lowering, forged coverage, environment, obligation, and specification changes |
| Certificate JSON round-trip | Tested | Serialized certificates verify identically after decoding |
| Closed-expression contract parsing | Tested | Valid contracts accepted; malformed, unknown, unbound, and require-result forms rejected |
| Closed-expression satisfaction | Tested | `require`/`ensure` evaluation and certificate `Satisfies` obligation |
| Finite quantified contract parsing | Tested | Bool/Unit binder scope, arity/type rejection, reserved result, and legacy JSON/digest compatibility |
| Finite quantified satisfaction | Tested | Exhaustive Bool/Unit witnesses, isolated function calls, execution validation, and certificate/erasure round trip |
| Finite quantified contract artifacts | Proved + tested | AnTT `finiteComplete`, `functionRunSafety`, and `functionContractSemanticSafety`; concrete Bool/Unit witnesses |
| Module contract parsing and binding | Tested | Total ordered attachments, exact name/order checks, contract-kind checks, and canonical module specification digest |
| Module contract execution | Tested | Prefix declaration execution with globals, isolated finite witness calls, full body execution, and per-outcome validation |
| Module certificate and erasure | Tested | Separate versioned schema, named module/Ownership/coverage/computational digests, tamper rejection, and full recheck |
| Module certificate artifacts | Proved + tested | AnTT `ModuleEvidence`, `CommittedModuleSafety`, and `committedModuleArtifactSound`; concrete Bool/Unit module witness |
| Typed Core-to-ProofExpr bridge | Tested | Lexical de Bruijn translation for the closed M2.14 fragment; Lambda/Apply/globals/Ref/negative Int rejected |
| Typed proof-core artifact generation | Proved + tested | Canonical `tipoProofRunCorrect` generated from authoritative Typed Core and checked by real AnTT |
| Module correspondence artifacts | Proved + tested | Per-witness `ContractSemanticSafety`, closed declaration/body `CommittedProofCoreSafety`, and canonical product theorem checked by real AnTT |
| Proof-core expression checker reflection | Proved + tested | AnTT `tInferSound`, `tInferComplete`, and `tInferNoneRejects`; independent Rust oracle differential tests |
| Proof-core single-step evaluator reflection | Proved + tested | AnTT `tStepFSound` and `tStepFComplete`; completeness requires `TStateWellFormed` |
| Proof-core run recorder reflection | Proved + tested | `tRunFSound`, `tRunFCompleteRecorded`, `tRunFComputedStuck`, `tRunFComputedLimit`, and `tRunFComplete` cover done/stuck/limit |
| Proof-core failure relation | Proved + tested | `TStepFails`, `tStepFStuckSound`, and `tStepFStuckComplete` prove exact stuck-error reflection over raw configurations |
| Effect IR and event coverage | Proved + tested | `EffectSummary`, `EffectSafe`, `tStepsEffectSafe`, and `tClosedRunEffectSafe`; Rust inference/digest/coverage tests |
| Certificate v2 effect binding | Tested | Expression/module certificates, reports, AnTT bindings, and erasure carry `effect_ir_digest`; theorem labels are validated |
| Authority bundle and resolved input | Tested | Real dependency/specification/kernel/axiom commitments; expression CLI re-runs typechecking from resolved input; erasure requires explicit environment |
| Proof-core certificate checker | Proved + tested | `tCheckCertificateSound`/`Complete` reflect `ProofCoreCertificateOK`; committed-safety bridge and delete/borrow completeness probes |
| Rust-shaped certificate correspondence | Proved + tested | `rCheckCertificateSound`, `rCertificateRoundTrip`, `rCheckCertificateCompleteCanonical`, and `rCheckCertificateCommittedSound`; Rust DTO/checker/emitter/CLI tested with real AnTT admission |
| Proof-core receipt claim binding | Proved + tested | `rCheckReceiptSound`, `rCheckReceiptComplete`, `rCheckReceiptCompleteCanonical`, and `rCheckReceiptCommittedSound`; Rust receipt envelope verifies exact claim/type, digests, canonical source, and facade receipt equality |
| First-order unary function semantics | Proved (typing/type soundness) | Parallel `F*` layer with non-capturing Lambda/Apply, `fInferSound`, `fInferComplete`, and `fEvalTypeSound`; plain `FHasType` executability, unqualified static cleanup preservation, static residual executability/progress, and unrestricted reverse reflection deferred |
| First-order function resource safety | Proved (successful `FEval`) | Owned-variable copy/move repair, `FCtxLinear`/`FCtxDisjoint`/`FValueUnalias`, `fEvalSafeFrame`, and typed `fEvalSafe`; plain `FHasType` executability deferred |
| First-order function executability | Proved (execution-aware fragment) | Output-indexed `FExecHasType`, `FExecClean` plans, `fLetCleanExists`, `fExecHasTypeHasType`, `fExecHasTypeValueTyped`, `fExecHasTypeRun`, and `fExecHasTypeExecutes`; plain `FHasType` executability deferred |
| First-order function small-step semantics | Proved (forward reflection/initial progress) | CEK-style `FCont`/`FConfig`/`FStep`/`FSteps`, `fEvalSteps`, `fProgressOfSteps`, and `fExecHasTypeProgress`; unqualified static cleanup preservation, static residual executability/progress, and unrestricted reverse reflection deferred |
| First-order function determinism | Proved (output determinism) | Total `fStepF`, `fStepFComplete`, `fStepDeterministic`, `fStepsTerminalDeterministic`, and `fEvalDeterministic`; Rust failure correspondence deferred |
| First-order function residual typing | Proved (execution-aware preservation/progress) | `FKontExec`/`FConfigExec`, `fExecHasTypeConfigExec`, `fExecHasTypeDoneConfigExec`, `fStepPreservesConfigExec`, `fStepsPreserveConfigExec`, and `fConfigExecProgress`; unqualified static cleanup preservation, static executability/progress, and unrestricted reverse reflection deferred |
| First-order function typed reverse reflection | Proved (closed typed adequacy) | `fEvalOutputRespect` and `fConfigExecStepsEval` reconstruct output-exact `FEval` from `FConfigExec` plus a terminal run; unrestricted reverse reflection remains false |
| First-order function static residual typing | Proved (projection/inhabitation) | Value-indexed `FContStackHasType`/`FConfigHasType`, `fKontExecContStackHasType`, `fConfigExecHasType`, `fHasTypeConfigHasType`, and `fValueHasTypeDoneConfigHasType`; static executability/progress deferred |
| First-order function static preservation | Proved (non-cleanup step / execution-aware run) | `fStepPreservesConfigHasType` with `FStepNonCleanup`, plus `fStepPreservesConfigExecHasType` and `fStepsPreserveConfigExecHasType`; unqualified static cleanup preservation deferred |
| First-order function cleanup readiness | Proved (ready step / ready run) | `FConfigCleanupReady`, `fConfigExecCleanupReady`, `fStepPreservesConfigHasTypeReady`, `FStepsCleanupReady`, and `fStepsPreserveConfigHasTypeReady`; deriving readiness from static typing alone deferred |
| First-order function computed-step soundness | Proved (typed/ready scope) | `fStepFSoundExec`, `FComputedSteps`, `fStepsComputed`, `fComputedStepsToStepsExec`, `fStepFConfigExecStuckTerminal`, and `fConfigExecComputedStepsEval`; raw stuck reflection proved separately in M2.40 |
| First-order function raw computed-step soundness | Proved (repaired interpreter) | `fFunctionSlotF`, raw function/cleanup-shape guards, `fStepFSound`, and `fComputedStepsToSteps`; Rust failure correspondence deferred |
| First-order function structured stuck reflection | Proved (raw configuration scope) | `FStepFailure`/`FStepFails`, `fStepFStuckSound`, `fStepFStuckComplete`, terminal separation, failure/step exclusion, and progress no-stuck; Rust/frontend failure correspondence deferred |
| First-order function fuel-indexed run recorder | Proved (abstract recorder) | `FRunRecord`, payload-free `FRunResult`, total `fRunF`, `FRunFRel`, `fRunFSound`, done/stuck/limit completeness, recorded `FSteps`, stuck `FStepFails`, exact limit count, and 1023/1024 boundary probes; Rust run-recorder correspondence deferred |
| First-order function run-recorder adequacy | Proved (typed done runs) | `fStepsEndRespect`, `fConfigExecRunFDoneEval`, and `fConfigExecRunFDoneRelEval` preserve recorded events and endpoint context/value/state under initial `FConfigExec`; unrestricted `fr-done → FEval`, stuck/limit adequacy, structural derivation correspondence, and Rust/frontend correspondence deferred |
| Rust function run recorder | Tested (mirror) | `ProofRunRecord`, payload-free `ProofRunResult`, `run_f`, shared legacy `run` loop, independent oracle, serde controls, 1023/1024 boundaries, and 17 Rust mutations; direct Rust/AnTT correctness remains deferred |
| Rust structured failure classifier | Tested (partial mirror) | `ProofStepResult`, `ProofStepFails`, `ProofStepFailure`, `step_f`/`step_fails`, exact guard precedence and payloads, terminal separation, legacy diagnostic parity, and 15 Rust mutations; exhaustive 26-constructor correspondence and direct Rust/AnTT correctness remain deferred |
| F* signed integer literals | Proved (abstract F*) | Canonical `FInt = fi-pos Nat | fi-negsuc Nat`, migrated integer payloads, `fIntEqB` soundness/reflexivity, unchanged typing/eval/step/failure/recorder/adequacy behavior, and 12 proof mutations; other arithmetic operators, Rust `proof_core` signed integers, frontend `i64` correspondence, and parser-range correctness remain deferred |
| F* integer addition | Proved (abstract F*) | Total canonical `fNatAdd`/`fIntAddPosNeg`/`fIntAdd`, zero identities and commutativity, left-to-right `f-add` big-step/CEK semantics, structured non-int failures, unchanged residual/readiness/reflection/recorder theorems, and 15 proof mutations; associativity/order/cancellation, other operators, Rust/frontend `i64`, and parser-range correctness remain deferred |
| F* integer subtraction | Proved (abstract F*) | Total canonical `fIntSubNat`/`fIntSub`, zero-right and self-cancellation laws, left-to-right `f-sub` big-step/CEK semantics, structured non-int failures, unchanged residual/readiness/reflection/recorder theorems, and 17 proof mutations; associativity/order/general cancellation/anti-commutativity, other operators, Rust/frontend `i64`, and parser-range correctness remain deferred |
| F* integer multiplication | Proved (abstract F*) | Total canonical `fNatMul`/`fIntMul`, zero/one identities, left-to-right `f-mul` big-step/CEK semantics, structured non-int failures, unchanged residual/readiness/reflection/recorder theorems, and 20 proof mutations; commutativity/associativity/distributivity/order/general cancellation/anti-commutativity, other operators, Rust/frontend `i64`, and parser-range correctness remain deferred |
| Rust ProgramCorrect → SemanticSafety | Tested | Evidence projection over trace/type/terminal/contract/effect checks |
| Proof erasure | Tested | Re-execution requires identical commitments, trace, result, and terminal state |
| AnTT facade identity and counts | Tested | Version/source commit checks plus admitted/rejected/holes parsing |
| AnTT cache isolation | Tested | Repeated invocations use distinct cache directories |
| AnTT receipt verification | Tested | Re-running the facade must reproduce the exact receipt |
| AnTT receipt binding | Tested | Binding digests must match authoritative Typed/Effect/Ownership/spec/coverage commitments |
| Bound-certificate facade bypass rejection | Tested | Base verify and erasure reject certificates carrying an AnTT binding |
| Canonical resource-fragment correspondence | Proved + tested | Generated `tipoCovered`/`tipoSemanticSafety` checked by AnTT; Rust regeneration tested |
| Nested let/begin correspondence | Proved + tested | Recursive context/state encoder; nested cleanup, shadowing, indexed move/delete, and accounting checked by AnTT |
| Borrow trace safety | Proved + tested | AnTT `BorrowTraceSafeFrom`, `borrowTraceSafeSound`, and canonical trace proofs |
| Borrow certificate and erasure | Tested | `tipoBorrowSemanticSafety` receipt binding and computational re-execution |
| Borrow-aware expression lowering | Proved + tested | Structural `BorrowLower` and `borrowLowerTraceSafe`; canonical lowering proofs checked by AnTT |
| Borrow lowering result liveness | Proved + tested | `borrowLowerResultLive` for all structural lowerings |
| Borrow lowering terminal accounting | Proved + tested | `borrowLowerAccounted` for all structural lowerings; concrete evidence retained as cross-check |
| Canonical proof-source tampering rejection | Tested | Byte-identical regeneration required before facade verification |
| Terminal reachability | Tested | 4,000 expressions, 904 modules, and 128 handle-return modules |
| Trace/terminal consistency | Tested | `replay_trace` and `validate_execution` compare replayed and runtime liveness |
| Runtime result type validity | Tested | `validate_runtime_value` and module property tests |
| Expression type preservation | Proved | AnTT `tStepPreservesType` and `tStepsPreserveType` for the M2.14 typed expression machine |
| Expression progress | Proved | AnTT `tProgress` with `TConfigHasType`, `TSafeConfig`, and `TReadyConfig` |
| General no use-after-free | Proved | AnTT `tStepsTraceSafe` over `BorrowTraceSafeFrom` for every typed execution in the M2.14 fragment |
| General borrow safety | Proved | AnTT `tStepsTraceSafe`; `tClosedRunSafe` adds `NoActiveLoans final.active` |
| PureDrop has no external effect | Proved for pure resource subset | M2.14 event alphabet contains only resource/borrow events; external effects are deferred |
| Rust proof-core mirror | Tested | `proof_core_tests` covers typing, stepping, scope drops, moves, conditionals, nested borrows, and trace safety |
| Proof-core run artifact relation | Proved + tested | AnTT `CommittedProofCoreSafety` / `proofCoreRunSafe`; canonical typing/step certificates checked by real AnTT |
| Rust proof-core certificate generator | Tested | Byte-identical regeneration, tamper rejection, CLI round trip, and real-checker admission |
| Infinite-domain quantified function contracts | Deferred | Int/Handle/Ref quantification requires a proof or decision procedure |
| Full module execution semantics | Deferred | Sequential globals, cross-declaration calls, and source elaboration are not proved in AnTT |
| C backend proof erasure | Deferred | No C backend artifact exists yet |
| Borrow raw executability | Proved + tested | Total `BRawStep`/`BRawEval`; `bSafeTraceExecutes` and `borrowLowerExecutes` |
| General borrow-lowering accounting preservation | Proved + tested | `BAccountedComplete` equivalence and `borrowLowerAccounted` |
| Direct Rust checker/evaluator correctness | Deferred | AnTT proves encoded `tInfer`/`tStepF`/`tRunF`; Rust is tested against an independent oracle |
| Lambda/Apply and module execution semantics | Deferred | Function values, global environments, cross-declaration calls, and source elaboration are not modelled in AnTT |
| AnTT receipt-to-program correspondence | Partial | Proof-core receipt claim binding is proved; full source/program semantic correspondence remains deferred |

The AnTT development proves an abstract operation machine, a minimal
expression-lowering contract, the abstract
`ProgramCorrect -> SemanticSafety` connection, and the M2.14 typed expression
machine. M2.14 adds type preservation, progress, general trace safety, and
closed-run loan balance for the pure resource fragment. M2.15 proves the
proof-core artifact schema and soundness projection for canonical run
certificates. M2.16 proves finite-domain quantified-contract artifact semantics.
M2.17 proves restricted module-certificate artifact semantics. M2.18 generates
canonical typed proof-core and module correspondence evidence. M2.19 proves
soundness of AnTT-encoded `tInfer` and primitive `tStepF`. M2.20 completes step
reflection and adds successful run-recorder reflection. M2.21 adds inference
completeness/none-rejection and complete done/stuck/limit run reflection. M2.22
adds the independent `TStepFails` relation and exact stuck-error soundness and
completeness. M2.23 adds conservative effect summaries, proves exact
internal-event coverage for every encoded `TSteps` run, and binds Effect IR
digests through certificate v2 and erasure. M2.24 removes placeholder
environment defaults, resolves authority from real files and AnTT reports, and
re-runs typechecking at expression certificate entry points. M2.25 adds the
executable closed proof-core certificate checker, its soundness/completeness
reflection, and the committed-safety bridge. M2.26 adds the Rust-shaped vector
certificate DTO/checker, canonical proof emitter and CLI, and proves checker
soundness, canonical round-trip completeness, and the committed-safety bridge in
AnTT. M2.27 adds exact proof-core receipt claim binding, proving that receipt
acceptance preserves claim equality and committed safety; the Rust receipt
envelope, exact type normalizer, digest checks, and facade re-verification are
tested. M2.28 adds a parallel first-order unary-function `F*` layer and proves
inference reflection and big-step type soundness. M2.29 repairs owned-handle
variable aliasing and proves framed resource safety for successful `FEval` runs.
M2.30 adds output-indexed execution-aware typing and proves successful `FEval`
construction for every accepted derivation. M2.31 adds a CEK-style small-step
machine, forward `FEval`/`FSteps` reflection, and initial execution-typed weak
progress. M2.32 adds the total `fStepF` interpreter and proves one-step,
terminal-run, and big-step output determinism. M2.33 adds execution-aware
residual configuration/continuation typing and proves initial inhabitation,
step/run preservation, and residual progress. M2.34 adds closed typed reverse
reflection from execution-aware residual typing plus a terminal run. M2.35 adds
static residual configuration/continuation typing and its projection from
execution-aware evidence. M2.36 repairs the static stack for pending evaluation
and proves non-cleanup static step preservation plus
execution-aware-run-to-static preservation. M2.37 adds explicit cleanup
readiness and full forward preservation for ready steps and ready runs. M2.38
proves typed computed-step soundness, computed/relational run bridges,
terminal stuck characterization, and computed-run `FEval` adequacy. M2.39
repairs the raw interpreter and proves unrestricted successful computed-step
and computed-run reflection. M2.40 adds structured raw stuck
soundness/completeness, terminal separation, and failure/step exclusion. M2.41
adds the abstract fuel-indexed run recorder with exact done/stuck/limit
reflection and linked event records. M2.42 adds typed done-run `FEval` adequacy.
M2.47 adds total canonical integer subtraction and left-to-right `f-sub`
semantics with zero-right and self-cancellation laws. M2.48 adds total canonical
integer multiplication and left-to-right `f-mul` semantics with zero/one
identities.
The Rust `proof_core` mirror, Rust recorder,
generator, Typed Core bridge, and module proof emitter are tested, not proved.
M2.13 adds canonical nested resource
correspondence, borrow-trace safety, structural borrow lowering, borrow result
liveness, general accounting preservation, and total raw borrow execution, but
does not prove the Rust resolver, checker, Ownership IR lowering, coverage
checker, derivation checker, contract checker, erasure checker, external facade,
direct Rust correctness, IO/ST effect semantics, unbounded termination,
full-language correspondence, Lambda/Apply or module execution semantics,
infinite-domain contracts, or backend.
