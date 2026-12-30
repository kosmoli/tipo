# M2.42 proof interface

## Top-level checker interface

```text
check_certificate(env, program, spec, cert) = true
    -> ProgramCorrect(env, program, spec)
```

`spec` is authoritative input supplied outside the certificate. A certificate
cannot choose or weaken its own specification.

`Env` has no default implementation. `AuthorityBundle::resolve` derives it
from exact dependency manifests, specification files, the AnTT binary/version/
source commit, and the AnTT report axiom projection. Expression certification
uses resolved-input wrappers that re-run typechecking. See
`specs/authority-input.md`.

## Proof-core certificate checker

`specs/checker-soundness.md` defines the restricted closed-run checker:

```text
tCheckCertificateSound :
  tCheckCertificate certificate = b-true → ProofCoreCertificateOK certificate

tCheckCertificateComplete :
  ProofCoreCertificateOK certificate → tCheckCertificate certificate = b-true

tCheckCertificateCommittedSound :
  tCheckCertificate (mk-proof-core-certificate commitment run) = b-true →
  CommittedProofCoreSafety commitment ...

tCheckCertificateCommittedComplete :
  CommittedProofCoreSafety commitment ... →
  tCheckCertificate (proofCoreCertificateOfCommitted certificate) = b-true
```

The checker validates inference, initial/current configurations, flattened
events, every linked step, and tail linking. It covers only closed proof-core
runs from `bInitial`; metadata, digests, effects, contracts, functions, modules,
and Rust correspondence remain separate.

## Rust-shaped certificate correspondence

`specs/rust-certificate-correspondence.md` defines the versioned Rust DTO and
its AnTT mirror. The vector-shaped checker is independent of the linked-run
checker and returns the converted AnTT certificate only after all gates pass.

```text
rCheckCertificateSound :
  rCheckCertificate cert = some antt →
  tCheckCertificate antt = b-true × ProofCoreCertificateOK antt

rCertificateRoundTrip :
  CanonicalRun run →
  rCertificateToAnTT (rCertificateOf (mk-proof-core-certificate commitment run))
    = some (mk-proof-core-certificate commitment run)

rCheckCertificateCompleteCanonical :
  ProofCoreCertificateOK antt →
  rCheckCertificate (rCertificateOf antt) = some antt

rCheckCertificateCommittedSound :
  rCheckCertificate cert = some (mk-proof-core-certificate commitment run) →
  CommittedProofCoreSafety commitment ...
```

The Rust DTO, serde, checker, canonical emitter, byte equality, CLI, and direct
Rust correctness remain tested rather than proved.

## Proof-core receipt claim binding

`specs/proof-core-receipt-binding.md` defines the Rust-shaped receipt claim and
its exact canonical certificate claim.

```text
rCheckReceiptSound :
  rCheckReceipt receipt = some antt → RProofCoreReceiptOK receipt antt

rCheckReceiptComplete :
  RProofCoreReceiptOK receipt antt → rCheckReceipt receipt = some antt

rCheckReceiptCommittedSound :
  rCheckReceipt receipt = some (mk-proof-core-certificate commitment run) →
  Id ProofCoreReceiptClaim (rReceiptClaim receipt) (rCanonicalClaim receipt) ×
  CommittedProofCoreSafety commitment ...

rCheckReceiptCompleteCanonical :
  RProofCoreCertificateOK certificate antt →
  claim = rCanonicalClaim (mk-r-proof-core-receipt certificate claim) →
  rCheckReceipt (mk-r-proof-core-receipt certificate claim) = some antt
```

The Rust receipt envelope additionally verifies canonical source bytes, source
and theorem-type digests, exact theorem name, normalized exact theorem type,
and facade receipt equality. SHA-256, facade correctness, raw string decoding,
and direct Rust correctness remain trusted or tested boundaries.

## First-order unary function semantics

`specs/function-semantics.md` defines the parallel `F*` layer. It does not
extend the M2.14 `T*` machine.

```text
fInferSound :
  fInfer ctx expr = to-some ty → FHasType ctx expr ty

fInferComplete :
  FHasType ctx expr ty → fInfer ctx expr = to-some ty

fEvalTypeSound :
  FHasType bindings expr ty →
  FCtxMatches bindings ctx →
  FEval bindings ctx expr state events ctx' value final →
  FValueHasType value ty
```

The fragment has first-order unary arrows, non-capturing lambdas, first-class
local function values, call-by-value application, and explicit handle-argument
move/fresh-allocation/owned-variable restrictions. Plain `FHasType`
executability, unqualified static cleanup preservation, static residual
executability/progress, unrestricted reverse reflection, Rust mirroring, and
canonical proof emission remain deferred.

## First-order function resource safety

`specs/function-resource-safety.md` defines the M2.29 safety layer. Owned
variable reads move their source slot; copyable slots remain unchanged.

```text
fEvalSafeFrame :
  FCtxConsistent ctx state →
  FCtxConsistent outer state →
  FCtxDisjoint outer ctx →
  FCtxLinear ctx →
  FCtxLinear outer →
  TStateWellFormed state →
  Id (List Loan) state.active nil →
  FEval bindings ctx expr state events ctx' value final →
  FResourceReport state events outer ctx' value final

fEvalSafe :
  FHasType bindings expr ty →
  FCtxMatches bindings ctx →
  FCtxConsistent ctx state →
  FCtxLinear ctx →
  TStateWellFormed state →
  Id (List Loan) state.active nil →
  FEval bindings ctx expr state events ctx' value final →
  FResourceReport state events nil ctx' value final × FValueHasType value ty
```

`FResourceReport` packages trace safety, final well-formedness, context
consistency/linearity, caller-context preservation, disjointness, result
liveness/unalising, and unchanged active loans. Plain `FHasType` executability
remains deferred because static typing does not thread runtime move/delete
state.

## First-order function executability

`specs/function-executability.md` defines the M2.30 execution-aware judgment.
It mirrors `FEval` indices and threads runtime contexts, values, events, and
final states through let, if, and apply.

```text
fExecHasTypeHasType :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FHasType bindings expr ty

fExecHasTypeValueTyped :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FValueHasType value ty

fExecHasTypeRun :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FExecRun bindings ctx ctx' expr state value final events

fExecHasTypeExecutes :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FEval bindings ctx expr state events ctx' value final
```

`FExecClean` plans make let/callee cleanup explicit. `fLetCleanExists` proves
that each accepted plan produces the corresponding `FLetClean` and preserves
tail-context consistency, result liveness, well-formedness, and active loans.
Plain `FHasType` executability remains deferred because static typing does not
thread runtime move/delete state.

## First-order function small-step semantics

`specs/function-small-step.md` defines the M2.31 CEK machine. `FCont` covers
let, if, and apply frames; `FConfig` separates evaluation and value return;
`FStep` mirrors `FEval`; `FSteps` composes eventful runs.

```text
fEvalSteps :
  FEval bindings ctx expr state events ctx' value final →
  FSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil)

fProgressOfSteps :
  FSteps config events final → FTerminal final → FProgress config

fExecHasTypeProgress :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FProgress (fc-eval bindings ctx expr state nil)
```

The raw machine can execute an ill-typed lambda body, while ordinary
`FHasType` inference rejects it. Forward reflection and initial weak progress
are proved; unqualified static cleanup preservation, static residual
executability/progress, and unrestricted reverse reflection remain deferred.

## First-order function determinism

`specs/function-determinism.md` defines the total `fStepF` interpreter and the
M2.32 determinism package.

```text
fStepFComplete :
  FStep config events next →
  Id FStepResult (fStepF config) (fs-step events next)

fStepDeterministic :
  FStep before events1 after1 → FStep before events2 after2 →
  Id (List BEvent) events1 events2 × Id FConfig after1 after2

fStepsTerminalDeterministic :
  FSteps config events1 final1 → FSteps config events2 final2 →
  FTerminal final1 → FTerminal final2 →
  Id (List BEvent) events1 events2 × Id FConfig final1 final2

fEvalDeterministic :
  FEval bindings ctx expr state events1 ctx1 value1 final1 →
  FEval bindings ctx expr state events2 ctx2 value2 final2 →
  Id (List BEvent) events1 events2 × Id (List FSlot) ctx1 ctx2 ×
  Id FValue value1 value2 × Id BState final1 final2
```

Unqualified `FSteps` determinism remains false because zero-step and one-step
nil-event runs coexist. M2.38 proves typed computed-step soundness; M2.39
repairs the raw interpreter and proves unrestricted successful computed-step
reflection. M2.40 adds structured raw stuck soundness and completeness.
M2.41 adds a total fuel-indexed run recorder with exact done/stuck/limit
reflection. M2.42 proves done-run `FEval` adequacy under initial
execution-aware typing. Unrestricted `fr-done → FEval` and Rust run-recorder
correspondence remain deferred.

## First-order function fuel-indexed run recorder

`specs/function-run-recorder.md` defines linked `FRunRecord`, payload-free
`FRunResult`, `FComputedRecordedSteps`, and `FRunFRel`.

```text
fRunFSound :
  Id FRunResult (fRunF fuel config) result →
  FRunFRel fuel config result

fRunFCompleteRecorded :
  FComputedRecordedSteps config final run →
  FTerminal final → Below (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-done run)

fRunFComputedStuck :
  FComputedRecordedSteps config bad run →
  Below (fRunCount run) fuel →
  (FTerminal bad → ⊥) → FStepFails bad →
  Id FRunResult (fRunF fuel config) (fr-stuck run)

fRunFComputedLimit :
  FComputedRecordedSteps config final run →
  Id Nat (fRunCount run) fuel →
  Id FRunResult (fRunF fuel config) (fr-limit run)

fRunFComplete :
  FRunFRel fuel config result →
  Id FRunResult (fRunF fuel config) result
```

Done/stuck require strict `Below`; limit uses exact count equality and has no
terminal premise. Semantic corollaries project recorded runs to `FSteps`,
stuck runs to `FStepFails`, and limit runs to exact count equality.

## First-order function run-recorder adequacy

`specs/function-run-adequacy.md` connects done recorder results to big-step
`FEval` under initial execution-aware typing.

```text
fStepsEndRespect :
  Id FConfig first second → FSteps config events first →
  FSteps config events second

fConfigExecRunFDoneEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  Id FRunResult (fRunF fuel (fc-eval bindings ctx expr state nil))
    (fr-done run) →
  Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state (fRunEvents run) ctx' value final

fConfigExecRunFDoneRelEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FRunFRel fuel (fc-eval bindings ctx expr state nil) (fr-done run) →
  Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state (fRunEvents run) ctx' value final
```

The endpoint equality is explicit. The theorem preserves recorded events and
endpoint context/value/state; it does not reconstruct a structural `FEval`
derivation from an arbitrary run.

## First-order function residual typing

`specs/function-residual-typing.md` defines execution-aware residual judgments
for the CEK machine.

```text
FKontExec :
  List FBinding → List FSlot → FValue → BState →
  List FCont → FType → Type 0

FConfigExec : FConfig → FType → Type 0

fExecHasTypeConfigExec :
  FExecHasType bindings ctx expr state events ctx' value final ty →
  FExecContext bindings ctx state →
  FConfigExec (fc-eval bindings ctx expr state nil) ty

fStepPreservesConfigExec :
  FConfigExec before out → FStep before events after →
  FConfigExec after out

fStepsPreserveConfigExec :
  FConfigExec before out → FSteps before events after →
  FConfigExec after out

fConfigExecProgress :
  FConfigExec config out → FProgress config
```

Cleanup-return preservation uses `fStepFLetBody` / `fStepFApplyReturn` and
`fStepFComplete` to transport arbitrary relational outputs to canonical computed
outputs, avoiding axiom-K-prone cleanup-proof matching.

## First-order function typed reverse reflection

`specs/function-reverse-reflection.md` defines closed typed adequacy.

```text
fEvalOutputRespect :
  Id (List BEvent) events events' → Id (List FSlot) ctx' ctx'' →
  Id FValue value value' → Id BState final final' →
  FEval bindings ctx expr state events ctx' value final →
  FEval bindings ctx expr state events' ctx'' value' final'

fConfigExecStepsEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state events ctx' value final
```

The proof constructs the canonical evaluation with `fExecHasTypeExecutes`,
reflects it with `fEvalSteps`, and uses terminal-run determinism plus
`fDoneConfigInj` to align it with the supplied run. Unrestricted reverse
reflection remains false.

## First-order function static residual typing

`specs/function-static-residual.md` defines a value-indexed static continuation
stack and static configuration typing.

```text
FContStackHasType :
  List FBinding → List FSlot → FValue → List FCont → FType → Type 0

FConfigHasType : FConfig → FType → Type 0

fKontExecContStackHasType :
  FKontExec bindings ctx value state kont out →
  FContStackHasType bindings ctx value kont out

fConfigExecHasType :
  FConfigExec config out → FConfigHasType config out

fHasTypeConfigHasType :
  FHasType bindings expr ty → FCtxMatches bindings ctx →
  FConfigHasType (fc-eval bindings ctx expr state nil) ty

fValueHasTypeDoneConfigHasType :
  FValueHasType value ty → FCtxMatches bindings ctx →
  FConfigHasType (fc-done bindings ctx value state nil) ty
```

The static judgment intentionally accepts some non-executable residuals,
including moved/deleted variable reads and dead handles. It does not support
static progress or executability claims.

## First-order function static preservation

`specs/function-static-preservation.md` repairs the static stack for pending
evaluation and proves non-cleanup static step preservation.

```text
fStepPreservesConfigHasType :
  (step : FStep before events after) → FConfigHasType before out →
  FStepNonCleanup before after events step → FConfigHasType after out

fStepsPreserveConfigExecHasType :
  FConfigExec before out → FSteps before events after →
  FConfigHasType after out
```

`FStepNonCleanup` excludes let-body and apply-return cleanup. Cleanup-bearing
runs are handled by the execution-aware-to-static corollary. Unqualified
static cleanup preservation remains deferred.

## First-order function cleanup readiness

`specs/function-cleanup-readiness.md` makes the cleanup premise explicit.

```text
FConfigCleanupReady : FConfig → FType → Type 0

fStepPreservesConfigHasTypeReady :
  FStep before events after → FConfigHasType before out →
  FConfigCleanupReady before out → FConfigHasType after out

fStepsPreserveConfigHasTypeReady :
  FConfigHasType before out → FStepsCleanupReady before events after out →
  FConfigHasType after out
```

Non-cleanup configuration heads are ready without extra evidence. Let-body
and apply-return cleanup heads carry `FConfigExec`. `FStepsCleanupReady`
carries readiness at every intermediate configuration and can be constructed
from execution-aware typing plus an `FSteps` run.

## First-order function computed-step soundness

`specs/function-computed-step-soundness.md` proves typed soundness of the
deterministic interpreter and bridges computed and relational runs.

```text
fStepFSoundExec :
  Id FStepResult (fStepF config) (fs-step events next) →
  FConfigExec config out → FStep config events next

fComputedStepsToStepsExec :
  FConfigExec before out → FComputedSteps before events after →
  FSteps before events after

fStepFConfigExecStuckTerminal :
  FConfigExec config out → Id FStepResult (fStepF config) fs-stuck →
  FTerminal config

fConfigExecComputedStepsEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FComputedSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state events ctx' value final
```

M2.38 keeps the `FConfigExec` premise because raw function slots and
let-values can compute successful steps without the body evidence required by
`FStep`.

## First-order function raw computed-step soundness

`specs/function-raw-step-soundness.md` repairs the interpreter and proves
unrestricted successful reflection for the repaired machine.

```text
fStepFSound :
  Id FStepResult (fStepF config) (fs-step events next) →
  FStep config events next

fComputedStepsToSteps :
  FComputedSteps before events after → FSteps before events after
```

The raw repairs add function-body/arrow guards at copy and let-value
boundaries, require matching let-body restoration tails, and require singleton
base-binding/context shapes at apply-return. Lambda creation and direct
application remain unrestricted so raw ill-typed lambda-body execution is
preserved.

## First-order function structured stuck reflection

`specs/function-stuck-reflection.md` defines a payload-free failure judgment
indexed by raw `FConfig`.

```text
fStepFStuckSound :
  Id FStepResult (fStepF config) fs-stuck → FStepFails config

fStepFStuckComplete :
  FStepFails config → Id FStepResult (fStepF config) fs-stuck

fStepFFailureOfStuckOfNotTerminal :
  Id FStepResult (fStepF config) fs-stuck →
  (FTerminal config → Bottom) → FStepFailure config

fStepFTerminalOfStuckOfNoFailure :
  Id FStepResult (fStepF config) fs-stuck →
  (FStepFailure config → Bottom) → FTerminal config

fStepFFailureNotStep :
  FStepFailure config → FStep config events next → Bottom
```

`FStepFails` separates terminal `ff-already-done` from 26 nonterminal
`FStepFailure` constructors. Later failures carry earlier successful guard
evidence, preserving executable precedence.

## ProgramCorrect

```text
ProgramCorrect(env, program, spec) :=
    WellTyped(env, program)
  ∧ OwnershipSafe(env, program)
  ∧ BorrowSafe(env, program)
  ∧ EffectSafe(env, program)
  ∧ Satisfies(env, program, spec)
```

## Frozen data shapes

```rust
struct Env {
    dependency_digest: Digest,
    semantics_version: Digest,
    axiom_set: Digest,
    kernel_configuration: Digest,
}

struct AuthorityBundle {
    commitment: Env,
    dependency_files: Vec<FileCommitment>,
    semantics_files: Vec<FileCommitment>,
    kernel: KernelIdentity,
    axioms: AxiomSet,
}

struct Certificate {
    version: u32,
    declaration_id: u64,
    specification_name: String,
    specification_digest: Digest,
    typed_ir_digest: Digest,
    effect_ir_digest: Digest,
    ownership_ir_digest: Digest,
    coverage_digest: Digest,
    env: Env,
    obligations: Vec<ProofObligation>,
    theorem: String,
}

enum ProofObligation {
    WellTyped,
    OwnershipSafe,
    BorrowSafe,
    EffectSafe,
    Satisfies,
}
```

M2.13 defines total raw borrow execution. `bSafeTraceExecutes` proves every
safe trace evaluates to `b-raw-ok`, and `borrowLowerExecutes` derives a raw run
for every structural lowering. Canonical certificates now require that run.
See `specs/borrow-raw-execution.md`.

## M2.14 typed expression interface

`specs/expression-semantics.md` defines `THasType`, `TConfigHasType`, `TStep`,
and `TSteps` for the pure resource expression fragment. The following theorems
are machine-checked:

```text
TConfigHasType before result ->
TStep before events after ->
TConfigHasType after result

TConfigHasType config result ->
TSafeConfig config ->
TReadyConfig config ->
TProgress config

TConfigHasType config result ->
TSafeConfig config ->
TSteps config events next ->
BorrowTraceSafeFrom config.state events next.state
```

`tClosedRunSafe` adds `NoActiveLoans final.active` for closed runs. The Rust
`proof_core` module mirrors the definitions and is tested, but no direct
Rust/AnTT correctness relation is claimed.

## M2.15 proof-core certificate interface

`specs/proof-core-correspondence.md` defines `ProofCoreCommitment`,
`CommittedProofCoreSafety`, and `proofCoreRunSafe`. A canonical Rust certificate
contains concrete initial typing and step derivations; AnTT checks the emitted
source and proves the encoded run safe. `emit-proof-core-proof` and
`check-proof-core` provide the CLI boundary. The artifact relation is proved;
the Rust generator, recorder, and interpreter remain tested.

## M2.16 finite quantified contract interface

`specs/quantified-contracts.md` defines exhaustive unary `Bool`/`Unit`
function contracts. AnTT provides `FiniteValueOf`, `AllFinite`,
`finiteComplete`, `FunctionContract`, `FunctionRun`, `FunctionSatisfies`,
`FunctionRunSafe`, and `ContractSemanticSafety`.

```text
AllFinite ty predicate ->
FiniteValueOf ty value ->
predicate value

FunctionRun body argumentType resultType binding argument s events value sf ctx ->
TStateWellFormed s ->
NoActiveLoans s.active ->
FunctionRunSafe body argumentType resultType binding argument s events value sf

FunctionSatisfies ... ->
FiniteValueOf argumentType argument ->
contractPre contract argument ->
FunctionRun ... ->
TStateWellFormed s ->
NoActiveLoans s.active ->
ContractSemanticSafety ...
```

The artifact semantics is proved. The Rust parser, finite witness enumerator,
function evaluator, contract checker, and certificate pipeline remain tested.

## M2.17 module certificate interface

`specs/module-certificates.md` defines total ordered module contracts and a
separate `ModuleCertificate`. AnTT provides `ModuleDeclaration`,
`ModuleCommitment`, `ModuleContracts`, `ModuleEvidence`, `NoDuplicateDeclIds`,
`CommittedModuleSafety`, `ModuleArtifactSafety`, and
`committedModuleArtifactSound`.

```text
ModuleEvidence declarations contracts ->
AllDeclarationsSatisfied declarations contracts

CommittedModuleSafety commitment declarations contracts bodyContract
  body result events value final ->
ModuleArtifactSafety declarations contracts bodyContract
  body result events value final
```

The restricted artifact relation is proved. Module execution, sequential global
environments, cross-declaration calls, source elaboration, digest correctness,
and the Rust module certificate pipeline remain tested.

## M2.18 canonical artifact correspondence

`specs/full-correspondence.md` defines the authoritative Typed Core-to-ProofExpr
bridge and the module correspondence sidecar. The bridge supports the closed
M2.14 expression fragment and rejects Lambda/Apply, globals, Ref types, and
negative integers.

The module sidecar rebuilds M2.17 `ModuleCorrect`, emits concrete
`FunctionRun`/`FunctionRunSafe`/`ContractSemanticSafety` evidence for every
canonical Bool/Unit witness, and emits `CommittedProofCoreSafety` for closed
declarations and supported bodies. Its final theorem is a canonical product of
the module-certificate digest and all accepted evidence.

```text
tipoModuleRunCorrespondenceSafety :
  List Nat ×
  ContractSemanticSafety ... ×
  CommittedProofCoreSafety ...
```

AnTT checks the concrete evidence. The Rust bridge, witness recorder, proof
emitter, byte-equality checker, module execution semantics, global environments,
cross-declaration calls, and direct Rust correctness remain tested or deferred.

## M2.19–M2.23 checker, evaluator, run, failure, and effect reflection

`specs/checker-evaluator-correctness.md`,
`specs/control-flow-run-reflection.md`,
`specs/failure-inference-completeness.md`, `specs/error-relation.md`, and
`specs/effect-ir.md` define executable AnTT functions `tInfer`, `tStepF`, and
`tRunF`, plus the independent `TStepFails` and `EffectSafe` relations.

```text
tInferSound :
  tInfer ctx expr = to-some ty → THasType ctx expr ty

tInferComplete :
  THasType ctx expr ty → tInfer ctx expr = to-some ty

tInferNoneRejects :
  THasType ctx expr ty → tInfer ctx expr = to-none → bottom

tStepFSound :
  tStepF config = ts-step events next → TStep config events next

tStepFComplete :
  TStep config events next →
  TStateWellFormed (tConfigState config) →
  tStepF config = ts-step events next
```

`tStepF` covers every `TStep` constructor, including control-flow entry and all
continuation returns, with exact saved/current context behavior.

`tipoProofCoreCheckerEvaluatorSound` packages the typing and step results, and
`tipoProofCoreUnitCorrect` is a concrete non-vacuous instance. The independent
Rust oracle differentially tests the real `proof_core` implementation; it is
not a direct Rust correctness proof.

`tRunFSound` relates every computed run result to `TRunFRel`.
`tRunFCompleteRecorded` proves successful recorded-run completeness,
`tRunFComputedStuck` and `tRunFComputedLimit` prove failure-record completeness,
and `tRunFComplete` dispatches over all three constructors.
`tRecordedStepsToSteps` converts recorded steps to the inductive trace relation.

## M2.22 failure relation

```text
tStepFStuckSound :
  tStepF config = ts-stuck error → TStepFails config error

tStepFStuckComplete :
  TStepFails config error → tStepF config = ts-stuck error
```

`TStepFails` is an independent inductive relation with semantic guard evidence
for unbound lookup, slot classification, liveness, allocation/loan freshness,
let/if mismatch, and malformed continuation context. `te-unsupported` has no
constructor. `tipoProofCoreErrorReflection` packages both directions.

## M2.23 effect coverage

```text
tStepsEffectSafe :
  TSteps config events final →
  EffectSafe (effectSummaryOfConfig config) (liftEvents events)

tClosedRunEffectSafe :
  TSteps (tc-eval nil expr bInitial nil) events final →
  EffectSafe (effectSummaryOfExpr expr) (liftEvents events)

effectCommitmentSound :
  CommittedEffectSafety commitment expr result summary effectEvents →
  EffectSafe summary effectEvents
```

`EffectSummary` is a conservative seven-flag may-summary for allocation, move,
delete, drop, borrow start/end, and borrow read. `EffectSafe` accepts only
accounted internal events; `external-event` has no safety constructor. The
proof uses one-step event coverage plus continuation-summary coverage and
induction over `TSteps`.

The Rust `EffectIr` uses the same conservative summary for the current Typed
Core fragment. Expression and module certificates v2 bind its domain-separated
digest, and `SemanticSafety` includes `effect_safe`.

## M0.2 theorem

```text
WellTypedFrom s ops final ->
RawRuns ops s outcome ->
Finished outcome final × NoDuplicateFreeFrom s.deleted (runTrace run)
```

`ResourceSafe trace` is `NoDuplicateFreeFrom nil trace`. `FreeKind` distinguishes
explicit delete from implicit drop, and `rawTotal` gives a raw execution for
every finite operation sequence. The executable model additionally rejects
use-after-free, delete/move/drop-while-borrowed, use-after-move, invalid-read,
and use-after-borrow-end events.

## Raw totality

```text
rawTotal : (ops : Ops) -> (s : State) ->
  (outcome : Outcome) × RawRuns ops s outcome
```

The proof uses decidable Nat equality and list membership. Invalid and duplicate
free operations produce explicit failing outcomes rather than leaving the raw
semantics stuck.

## Expression lowering

```text
Lower ctx e s ops v sf ctx' -> WellTypedFrom s ops sf
CoveredLower ctx e s ops v sf ctx' ->
  WellTypedFrom s ops sf × LiveRVal v sf × Accounted ...
```

`CoveredLower` carries an input and output accounting certificate. Closed
certified lowerings execute successfully, produce live results, and account for
every allocated ID as deleted or returned. `omittedDropNoContract` machine-checks
that an alloc-only lowering of `(let ((h (new-handle))) (unit))` cannot satisfy
the contract.

The contract is proved for a minimal expression language. It does not prove the
Rust lowering, functions, borrows, raw errors, or lowering uniqueness.

## M2.2 derivation checker

The implemented certificate is a digest-and-obligation commitment. The checker
does not trust a submitted Ownership IR; it lowers the authoritative Typed Core
again and compares digests and coverage. See `specs/certificate.md` for the
schema, rejection order, CLI, and current `Satisfies` limitation.

The checker accepts the obligation set `WellTyped`, `OwnershipSafe`,
`BorrowSafe`, `EffectSafe`, `LoweringCovered`, and `Satisfies`. A successful
report binds the external contract and sets `specification_satisfied=true` for
closed expressions and exhaustive finite `Bool`/`Unit` function domains. See
`specs/contracts.md`.

The abstract theorem `programCorrectSemanticSafety` connects `CoveredLower`
and `RawRuns` to `SemanticSafety`, which carries no-duplicate-free evidence,
result liveness, and terminal accounting. See `specs/semantic-safety.md`.

## Scope boundary

The AnTT development proves an abstract allocation/free machine, the minimal
expression-lowering contract, and the M2.14 typed expression machine. M2.4 adds
the abstract `ProgramCorrect -> SemanticSafety` connection and executable proof
erasure. M2.14 proves type preservation, progress, general trace safety, and
closed-run loan balance for its pure resource fragment. M2.15 adds the
proof-core artifact schema and soundness projection for canonical run
certificates. M2.16 adds finite-domain quantified-contract artifact semantics.
M2.17 adds restricted module-certificate artifact semantics. M2.18 adds
canonical typed proof-core and module correspondence proof generation. M2.19
adds AnTT-encoded checker and primitive-evaluator reflection. M2.20 completes
step reflection and adds successful run-recorder reflection. M2.21 adds
inference completeness/none-rejection and complete done/stuck/limit run
reflection. M2.22 adds the independent failure relation and exact stuck-error
reflection. M2.23 adds conservative effect summaries, exact internal-event
coverage, and Effect IR digest binding through certificates and erasure. None
of these results prove the Rust generator, recorder,
interpreter, derivation checker, contract checker, Typed Core-to-ProofExpr
bridge, module execution semantics, C backend erasure, the macro expander, code
generation, the external AnTT facade, or full-language canonical correspondence.
