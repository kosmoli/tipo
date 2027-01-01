# M2.48 trust model

Trusted in M2.48:

- the syntax and operational semantics written under `specs/`;
- the AnTT kernel used to check `proofs/minimal/Lib.antt`;
- the pinned Rust toolchain and AnTT build recorded in `docs/toolchain.md`;
- the Rust standard library and compiler toolchain.

Implemented but not formally trusted:

- name resolution and `BindingId` allocation;
- static type and ownership checking;
- the Resolved AST evaluator and lexical runtime environment;
- the independent trace validator;
- runtime result type validation;
- PureDrop cleanup and terminal reachability checks;
- trace replay and three-way resource consistency;
- Ownership IR lowering and cleanup coverage checking;
- the independent derivation checker and SHA-256 digest commitments;
- authoritative dependency/specification/kernel/axiom bundle resolution;
- resolved-input rechecking at expression certificate entry points;
- the executable closed proof-core certificate checker and its bridge to
  `CommittedProofCoreSafety`;
- the Rust-shaped proof-core certificate DTO, independent checker, canonical
  proof emitter, byte-equality checker, and certificate CLI;
- the proof-core receipt envelope, exact theorem-type normalizer, digest checks,
  facade re-verification, and receipt CLI;
- closed-expression contract parsing and satisfaction checking;
- finite quantified function-contract parsing, witness enumeration, and checking;
- total ordered module-contract parsing, binding, execution, and checking;
- module certificate generation, verification, and erasure;
- the Typed Core-to-ProofExpr bridge and typed proof-core artifact generation;
- module correspondence witness evidence and canonical proof-source generation;
- the independent Rust proof-core oracle and differential test suite;
- Rust LetBody cleanup alignment with `TLetClean`;
- `ProgramCorrect` evidence and `SemanticSafety` projection;
- proof-erasure re-execution and commitment comparison;
- the isolated AnTT facade, pinned checker identity, and receipt comparison;
- structural AnTT receipt binding to program/spec/IR commitments;
- canonical correspondence generation for the nested resource fragment;
- the Rust `proof_core` mirror of the M2.14 typed expression machine;
- the Rust proof-core run recorder and canonical certificate generator;
- borrow-trace safety predicates and canonical trace generation;
- structural borrow-aware lowering to safe traces;
- borrow result liveness and concrete terminal accounting evidence;

The AnTT development also proves the M2.14 typed expression machine:
type preservation, progress, general no-use-after-free and borrow safety, and
closed-run loan balance for the pure resource fragment. M2.15 proves the
proof-core artifact schema and `proofCoreRunSafe` for canonical run
certificates. M2.16 proves finite-domain quantified-contract artifact semantics
through `finiteComplete`, `functionRunSafety`, and
`functionContractSemanticSafety`. M2.17 proves restricted module-certificate
artifact semantics through `moduleEvidenceSound`,
`moduleDeclarationContractSafety`, and `committedModuleArtifactSound`.

Not yet trusted or implemented:

- direct correctness of the Rust checker/evaluator with respect to the AnTT
  specification, including the Rust-shaped certificate DTO/checker/serde and
  receipt-envelope layers;
- SHA-256 correctness/collision resistance and external facade correctness;
- IO/ST effect typing, action ordering, `runST`, regions, and external effects;
- source-to-IR correctness for the full language;
- infinite-domain quantified function contracts;
- full module execution semantics and sequential global-environment correctness;
- plain `FHasType` executability, deriving cleanup readiness from static typing
  alone, unqualified static cleanup preservation, Rust failure correspondence,
  static residual executability/progress, and unrestricted reverse reflection
  for the `F*` layer;
- Lambda/Apply integration with the M2.14 machine, cross-declaration calls, and
  function/module elaboration;
- a proof that the Rust derivation checker implements the AnTT contract;
- macro expander;
- C backend proof erasure or artifact verification;
- full-language canonical correspondence;
- a proof that the Rust encoder or byte-equality checker is correct;
- FFI.

The AnTT development proves the abstract allocation/free machine, total raw
execution, state invariants, the minimal expression-lowering contract,
`CoveredLower + RawRuns -> SemanticSafety`, and the M2.14 typed expression
machine. M2.15 adds `ProofCoreCommitment`, `CommittedProofCoreSafety`, and
`proofCoreRunSafe` for canonical proof-core run certificates. M2.16 adds
`FiniteValueOf`, `AllFinite`, `FunctionContract`, `FunctionRunSafe`, and
`ContractSemanticSafety` for finite quantified function contracts. M2.17 adds
`ModuleCommitment`, `ModuleEvidence`, `CommittedModuleSafety`, and
`ModuleArtifactSafety` for restricted module-certificate artifacts. M2.18
generates canonical typed proof-core and module correspondence evidence but
does not change the proved abstract machines. M2.19 proves soundness of the
AnTT-encoded `tInfer` and primitive `tStepF`; M2.20 completes step reflection
and adds successful run-recorder reflection. M2.21 adds inference
completeness/none-rejection and complete done/stuck/limit run reflection. M2.22
adds the independent `TStepFails` relation and exact stuck-error soundness and
completeness. M2.23 adds conservative effect summaries and proves that every
encoded `TSteps` run emits only events accounted for by its summary. M2.24
removes placeholder environment defaults, resolves authority from real files
and AnTT reports, and re-runs typechecking at expression certificate entry
points. M2.25 adds an executable linked-run certificate checker, proves its
soundness and completeness against `ProofCoreCertificateOK`, and bridges
acceptance to `CommittedProofCoreSafety`. M2.26 mirrors the Rust-shaped vector
certificate in AnTT, proves `rCheckCertificateSound`,
`rCertificateRoundTrip`, `rCheckCertificateCompleteCanonical`, and
`rCheckCertificateCommittedSound`, and wires the Rust DTO/checker/emitter through
the real AnTT facade. M2.27 adds `ProofCoreReceiptClaim`,
`RProofCoreReceipt`, `rCheckReceiptSound`, `rCheckReceiptComplete`,
`rCheckReceiptCompleteCanonical`, and `rCheckReceiptCommittedSound`; acceptance
requires exact claim equality plus M2.26 certificate acceptance. The Rust
receipt envelope is tested against the real facade, while SHA-256, facade
correctness, raw theorem-type decoding, and direct Rust correctness remain
trusted or deferred. M2.28 adds the parallel `F*` semantics for first-order
unary functions and proves `fInferSound`, `fInferComplete`, and
`fEvalTypeSound`. M2.29 repairs owned-handle variable aliasing and proves
`fEvalSafeFrame`/`fEvalSafe` for successful evaluations. M2.30 adds
output-indexed `FExecHasType` and proves `fExecHasTypeRun`/
`fExecHasTypeExecutes`, constructing successful evaluations for every accepted
execution-aware derivation. M2.31 adds the CEK-style `FStep` machine and proves
`fEvalSteps`, `fProgressOfSteps`, and initial `fExecHasTypeProgress`. M2.32 adds
the total `fStepF` interpreter, `fStepFComplete`, `fStepDeterministic`,
`FStepsTerminalDeterministic`, and `fEvalDeterministic`. M2.33 adds
`FKontExec`/`FConfigExec`, `fExecHasTypeConfigExec`,
`fExecHasTypeDoneConfigExec`, `fStepPreservesConfigExec`,
`fStepsPreserveConfigExec`, and `fConfigExecProgress`. M2.34 adds
`fEvalOutputRespect` and `fConfigExecStepsEval`, proving closed typed reverse
reflection from execution-aware residual typing plus a terminal run. M2.35 adds
`FContStackHasType`/`FConfigHasType`, `fKontExecContStackHasType`,
`fConfigExecHasType`, `fHasTypeConfigHasType`, and
`fValueHasTypeDoneConfigHasType`, proving static residual projection and
inhabitation. M2.36 repairs the static stack for pending evaluation and proves
`fStepPreservesConfigHasType` for `FStepNonCleanup` steps plus
`fStepsPreserveConfigExecHasType` for execution-aware runs. M2.37 adds
`FConfigCleanupReady`, `fStepPreservesConfigHasTypeReady`, and
`fStepsPreserveConfigHasTypeReady`, proving full forward preservation when
cleanup readiness is supplied at each step. M2.38 adds `fStepFSound`,
`FComputedSteps`, `fStepsComputed`, `fComputedStepsToStepsExec`,
`fStepFConfigExecStuckTerminal`, and `fConfigExecComputedStepsEval`, proving
typed computed-step soundness, computed/relational run bridges, terminal stuck
characterization, and computed-run `FEval` adequacy. M2.39 repairs the raw
interpreter and proves unrestricted `fStepFSound` and
`fComputedStepsToSteps` for the repaired machine. Plain `FHasType`
executability, deriving cleanup readiness from static typing alone,
unqualified static cleanup preservation, unrestricted `fr-done → FEval`,
structural run-to-derivation correspondence, Rust/frontend run-recorder
correspondence, static residual executability/progress, unrestricted reverse
reflection, and arbitrary raw `fStepF` failure reflection remain deferred.
M2.40 proves structured raw stuck reflection; M2.41 proves the abstract
fuel-indexed run recorder; M2.42 proves typed done-run `FEval` adequacy. M2.43
adds a tested Rust recorder mirror; direct Rust correctness remains unproved.
M2.44 adds a tested structured failure classifier for the current Rust fragment;
legacy diagnostics remain authoritative. M2.45 adds canonical signed integer literals to abstract `F*`. M2.46 adds
total canonical addition and left-to-right `f-add` semantics. M2.47 adds total
canonical subtraction and left-to-right `f-sub` semantics with zero-right and
self-cancellation laws. M2.48 adds total canonical multiplication and
left-to-right `f-mul` semantics with zero/one identities. Arithmetic laws beyond
those contracts, Rust/frontend `i64` correspondence, and parser-range correctness
remain unproved. The Rust `proof_core` mirror is
tested against an independent oracle, not directly verified. The M2.13
derivation,
contract, erasure, structural program receipt-binding,
nested-correspondence, borrow-trace, borrow-lowering, borrow-liveness,
accounting-preservation, and raw-execution checks are executable and tested,
but not proved. The Rust `proof_core` mirror, Rust run recorder, and canonical
certificate generator are also tested, not proved. These checks do not cover
direct Rust correctness, unbounded termination, full-language correspondence,
Lambda/Apply or module execution semantics, infinite-domain contracts, C
backend artifacts, or generated executables.
