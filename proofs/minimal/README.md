# M2.42 AnTT proof

`Lib.antt` proves:

```text
WellTypedFrom s ops final →
RawRuns ops s outcome →
Finished outcome final × NoDuplicateFreeFrom s.deleted (runTrace run)
```

`ResourceSafe trace` is defined as `NoDuplicateFreeFrom nil trace`. The
inductive predicate carries the freed-ID set, so a second successful delete or
drop of the same ID cannot construct a proof.

The raw semantics is intentionally total:

- `raw-alloc` creates a fresh logical ID.
- `raw-free` frees a live allocated resource and records `ev-delete` or
  `ev-drop` according to `FreeKind`.
- `raw-double-stop` and `raw-invalid-stop` construct failing executions for
  both explicit delete and implicit drop.
- `RawRuns` can therefore end in `ok`, `double-free`, or `invalid-free`.

`WellTypedFrom` carries the resource context. It only accepts allocation and
free sequences that preserve allocation and liveness.

`WellFormedState` requires no duplicates in `allocated` and `deleted`,
`deleted ⊆ allocated`, and `AllBelow nextId allocated`. `initialWellFormed`
proves the initial state is well-formed. `rawStepPreservesWellFormed` proves
successful raw steps preserve the invariant without an extra premise, and
`wellTypedPreservesWellFormed` proves every well-typed operation sequence
preserves it.

The file also contains machine-checked non-vacuity probes:

- `badRawExecution`: `alloc → delete 0 → delete 0` has a raw failing execution.
- `badTraceNotSafe`: the resulting trace is not `ResourceSafe`.
- `invalidOpsNotWellTyped`: deleting an unallocated ID is ill-typed.
- `badOpsNotWellTyped`: the double-delete sequence is ill-typed.
- `duplicateDeleteNotSafe`: two successful delete events for one ID are not
  `ResourceSafe`.
- `dropTraceSafe`: allocation followed by PureDrop is safe.
- `duplicateDropNotSafe`: two successful drop events for one ID are unsafe.
- `invalidDropOpsNotWellTyped`: dropping an unallocated ID is ill-typed.
- `badDropTraceNotSafe`: a repeated implicit drop is not safe.
- `mixedFreeTraceNotSafe`: delete followed by drop of the same ID is unsafe.
- `rawTotal`: every finite operation sequence has a raw execution.
- `loweringWellTyped`: every `Lower` certificate yields well-typed abstract ops.
- `coveredLowerCorrect`: every `CoveredLower` yields well-typed ops, a live
  result, and terminal accounting.
- `closedLoweringCorrect`: closed certified lowerings execute successfully.
- `omittedDropNoContract`: an alloc-only lowering of a dropped let is rejected.
- `coveredMoveLowering`, `coveredDeleteLowering`, and
  `coveredBeginDropLowering`: positive coverage probes.
- `programCorrectSemanticSafety`: `CoveredLower` plus `RawRuns` yields
  no-duplicate-free evidence, result liveness, and terminal accounting.
- `ProgramCommitment` / `CommittedSemanticSafety`: schema for canonical
  program-specific correspondence theorems.
- `BorrowTraceSafeFrom` / `borrowTraceSafeSound` / `CommittedBorrowSemanticSafety`:
  trace-level borrow safety and canonical borrow correspondence.
- `BExpr` / `BorrowLower` / `borrowLowerTraceSafe` /
  `CommittedBorrowLowerSemanticSafety`: structural borrow-aware lowering to
  safe traces.
- `BLiveRVal` / `borrowLowerResultLive` / `BAccounted`: borrow result liveness
  and concrete terminal accounting evidence.
- `BAccountedComplete` / `borrowLowerAccounted`: general borrow-lowering
  accounting preservation.
- `BRawOutcome` / `BRawStep` / `BRawEval` / `bRawTotal`: total raw borrow
  execution.
- `bSafeTraceExecutes` / `borrowLowerExecutes`: safe-trace and lowering
  executability.
- `THasType` / `TConfigHasType` / `TStep` / `TSteps`: typed expression machine.
- `tStepPreservesType` / `tStepsPreserveType`: type preservation.
- `tProgress`: progress for typed, safe, ready configurations.
- `tStepTraceSafe` / `tStepsTraceSafe`: general no-use-after-free and borrow
  safety for the pure resource fragment.
- `tClosedRunSafe`: closed runs have no active loans at termination.
- `ProofCoreCommitment` / `CommittedProofCoreSafety` / `proofCoreRunSafe`:
  canonical proof-core run certificates and their soundness projection.
- `FiniteValueOf` / `AllFinite` / `finiteComplete`: exhaustive Bool/Unit
  quantification.
- `FunctionContract` / `FunctionRunSafe` / `functionContractSemanticSafety`:
  finite quantified function-contract artifacts.
- `ModuleCommitment` / `ModuleEvidence` / `committedModuleArtifactSound`:
  restricted module-certificate artifacts.
- Canonical generated proofs add typed proof-core runs and module correspondence
  products over `FunctionRunSafe`, `ContractSemanticSafety`, and
  `CommittedProofCoreSafety`.
- `tInfer` / `tInferSound` / `tInferComplete` / `tInferNoneRejects` prove
  executable expression-checker soundness and completeness.
- `tStepF` / `tStepFSound` / `tStepFComplete` prove complete single-step
  evaluator reflection, with state well-formedness required for completeness.
- `tRunF` / `tRunFSound` / `tRunFCompleteRecorded` / `tRunFComputedStuck` /
  `tRunFComputedLimit` / `tRunFComplete` prove total fuel-indexed run recording
  and complete done/stuck/limit reflection.
- `TStepFails` / `tStepFStuckSound` / `tStepFStuckComplete` define the independent
  failure relation and prove exact stuck-error reflection.
- `EffectSummary` / `EffectSafe` / `tStepsEffectSafe` / `tClosedRunEffectSafe`
  prove conservative internal-event coverage for proof-core runs.
- `tCheckCertificateSound` / `tCheckCertificateComplete` prove the executable
  linked-run certificate checker reflects its inductive acceptance relation.
- `tCheckCertificateCommittedSound` / `tCheckCertificateCommittedComplete`
  bridge checked certificates and existing `CommittedProofCoreSafety` artifacts.
- `rCheckCertificateSound` / `rCertificateRoundTrip` /
  `rCheckCertificateCompleteCanonical` / `rCheckCertificateCommittedSound`
  prove the Rust-shaped vector certificate checker, canonical conversion, and
  safety bridge.
- `rCheckReceiptSound` / `rCheckReceiptComplete` /
  `rCheckReceiptCompleteCanonical` / `rCheckReceiptCommittedSound` prove exact
  receipt claim equality, checker reflection, canonical completeness, and the
  safety bridge.
- `fInferSound` / `fInferComplete` / `fEvalTypeSound` prove the parallel
  first-order unary-function typing, executable inference reflection, and
  big-step type soundness.
- `fEvalSafeFrame` / `fEvalSafe` prove framed resource safety for successful
  `FEval` runs, including context consistency/linearity, caller preservation,
  result liveness/unalising, and unchanged active loans.
- `fExecHasTypeHasType` / `fExecHasTypeValueTyped` project execution-aware typing
  to static typing and runtime value typing.
- `fExecHasTypeRun` / `fExecHasTypeExecutes` construct a successful `FEval` run
  for every accepted execution-aware derivation.
- `fEvalSteps` reflects every `FEval` run into the CEK-style `FStep` machine.
- `fProgressOfSteps` / `fExecHasTypeProgress` prove initial execution-typed
  weak progress.
- `fStepFComplete` proves the deterministic interpreter accepts every `FStep`.
- `fStepDeterministic`, `fStepsTerminalDeterministic`, and
  `fEvalDeterministic` prove output determinism.
- `FKontExec` / `FConfigExec` type residual configurations with
  execution-aware evidence.
- `fExecHasTypeConfigExec`, `fStepPreservesConfigExec`,
  `fStepsPreserveConfigExec`, and `fConfigExecProgress` prove residual
  inhabitation, preservation, and progress.
- `fEvalOutputRespect` and `fConfigExecStepsEval` prove typed reverse reflection
  from an execution-aware initial configuration and a closed terminal run.
- `FContStackHasType` / `FConfigHasType` provide static residual typing.
- `fKontExecContStackHasType`, `fConfigExecHasType`,
  `fHasTypeConfigHasType`, and `fValueHasTypeDoneConfigHasType` prove the
  execution-aware-to-static projection and static inhabitation.
- `fStepPreservesConfigHasType` proves static preservation for
  `FStepNonCleanup` steps; `fStepPreservesConfigExecHasType` and
  `fStepsPreserveConfigExecHasType` lift execution-aware runs to static typing.
- `FConfigCleanupReady` makes cleanup readiness explicit;
  `fStepPreservesConfigHasTypeReady` and `fStepsPreserveConfigHasTypeReady`
  prove full forward preservation for ready steps and ready runs.
- `fStepFSound` reflects typed computed steps to relational `FStep`;
  `FComputedSteps`, `fStepsComputed`, and `fComputedStepsToStepsExec` bridge
  computed and relational runs, while `fConfigExecComputedStepsEval` recovers
  `FEval` from a typed computed terminal run.
- M2.39 repairs raw function-slot/let-value and cleanup-shape guards, renames
  the typed theorem to `fStepFSoundExec`, and proves unrestricted
  `fStepFSound` plus `fComputedStepsToSteps` for the repaired interpreter.

- M2.40 adds `FStepFailure`/`FStepFails` and proves unconditional
  `fStepFStuckSound`/`fStepFStuckComplete`, terminal separation, failure/step
  exclusion, and progress no-stuck for the repaired interpreter.

- M2.41 adds `FRunRecord`, payload-free `FRunResult`, total `fRunF`, and
  `FRunFRel`; it proves `fRunFSound`, done/stuck/limit completeness,
  `fRunFComplete`, recorded-run `FSteps`, stuck `FStepFails`, and exact limit
  count, with zero/one/two-fuel and 1023/1024 boundary probes.

- M2.42 adds `fStepsEndRespect`, `fConfigExecRunFDoneEval`, and
  `fConfigExecRunFDoneRelEval`; it proves exact done-run `FEval` adequacy under
  initial `FConfigExec`, preserving recorded events and endpoint
  context/value/state.

The Rust interpreter is an executable model of the same resource rules. The
M2.42 facade checks this file in a fresh temporary project and returns a receipt
for the requested theorem. M2.18 can generate canonical
`tipoCovered`/`tipoSemanticSafety` proofs for nested resource control flow,
`tipoBorrowSemanticSafety` proofs for borrow traces, and
`tipoBorrowLowerSemanticSafety` proofs for structural borrow lowering with
result liveness, general accounting preservation, and raw-run evidence. The AnTT
development proves a minimal expression-lowering contract, the abstract
`ProgramCorrect -> SemanticSafety` connection, trace-level borrow safety,
structural borrow-lowering trace safety, borrow result liveness, general
borrow-lowering accounting preservation, total raw borrow execution, and the
M2.14 typed expression machine. The Rust `proof_core` mirror and its canonical
certificate generator are tested, not proved. M2.15 proves the artifact schema:
accepted certificates establish initial/final typing, a concrete `TSteps` run,
trace safety, and terminal loan balance for the encoded run. These checks do not
prove the Rust resolver, checker, Ownership IR lowering, coverage checker,
derivation checker, contract checker, proof-erasure checker, external facade,
full-language correspondence, macro expander, or C backend.
M2.16 proves finite-domain quantified-contract artifact semantics; the Rust
contract parser, witness enumerator, function evaluator, and certificate
pipeline remain tested. M2.17 proves restricted module-certificate artifact
semantics; module execution, sequential globals, cross-declaration calls, and
the Rust module certificate pipeline remain tested. M2.18 generates canonical
typed proof-core and module correspondence proofs; the Rust bridge, witness
recorder, proof emitter, and byte-equality checker remain tested. M2.19 proves
reflection of the AnTT-encoded `tInfer` and `tStepF`; the Rust `proof_core`
implementation is tested against an independent oracle, not directly verified.
M2.20 adds full step completeness and successful run-recorder reflection. M2.21
adds inference completeness/none-rejection and complete done/stuck/limit run
reflection. M2.22 adds the independent `TStepFails` relation and exact stuck-error
soundness/completeness. M2.23 adds conservative effect summaries and exact
internal-event coverage. M2.24 adds authoritative environment bundles and
resolved-input rechecking without changing the AnTT proof source; direct Rust
correctness remains deferred. M2.28 adds a parallel `F*` semantics for
first-order unary functions, with non-capturing Lambda/Apply, executable
inference reflection, and big-step type soundness. M2.29 repairs owned-handle
variable aliasing with copy/move rules and proves framed resource safety for
successful evaluations. M2.30 adds output-indexed execution-aware typing and
proves that every accepted derivation constructs a successful `FEval` run.
M2.31 adds a CEK-style small-step machine, forward `FEval`/`FSteps` reflection,
and initial execution-typed weak progress. M2.32 adds the total `fStepF`
interpreter and proves one-step, terminal-run, and big-step output determinism.
M2.33 adds execution-aware residual configuration/continuation typing and proves
initial inhabitation, step/run preservation, and residual progress. M2.34 adds
typed reverse reflection from execution-aware residual typing plus a closed
terminal run. M2.35 adds static residual configuration/continuation typing and
its projection from execution-aware evidence. M2.36 repairs the static stack
for pending evaluation and proves non-cleanup static step preservation plus
execution-aware-run-to-static preservation. M2.37 adds explicit cleanup
readiness and full forward preservation for ready steps/runs. M2.38 proves
typed computed-step soundness, computed/relational run bridges, terminal stuck
characterization, and computed-run `FEval` adequacy. M2.39 repairs the raw
interpreter and proves unrestricted successful computed-step/run reflection.
M2.40 adds structured raw stuck soundness/completeness, terminal separation,
and failure/step exclusion. Plain `FHasType` executability remains deferred
because static typing does not thread runtime move/delete state; deriving
cleanup readiness from static typing alone, unqualified static cleanup
preservation, static residual executability/progress, unrestricted reverse
reflection, and Rust failure correspondence also remain deferred.
The Rust `proof_core` mirror,

Machine-check command:

```sh
ANTT_BIN=/path/to/antt ANTT_SOURCE=/path/to/rattle \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt programCorrectSemanticSafety
```

Verified result:

```text
Lib.antt: 2491 declaration(s) admitted, 0 rejected, 0 with holes
```
