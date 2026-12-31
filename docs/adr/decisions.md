# Architecture decision records

This file summarizes the ADRs frozen before M0 implementation.

| ADR | Decision |
|---|---|
| ADR-001 | Program Core and Proof Core are separate layers. |
| ADR-002 | Affine ownership is the first resource discipline. |
| ADR-003 | Macros cannot rewrite contracts or signatures. |
| ADR-004 | Runtime cubical transport is out of scope for v1. |
| ADR-005 | The compiler implementation language is Rust. |
| ADR-006 | The surface language is pure by default with explicit IO/ST effects. |
| ADR-007 | Memory management uses region/arena plus affine heap, not tracing GC. |
| ADR-008 | tipo is an independent Rust implementation, not a Carp fork. |
| ADR-009 | Carp algorithms, tests, and C bindings are reference assets only. |
| ADR-010 | `ProgramCorrect` and certificate soundness are required. |
| ADR-011 | `runST` may eliminate only fully encapsulated local state. |
| ADR-012 | M4 `STRef` accepts only `Copy` contents. |
| ADR-013 | M0 includes an executable semantics prototype and an AnTT theorem. |
| ADR-014 | M0 uses a function-free abstract resource model with logical IDs. |
| ADR-015 | Abstract semantics and resource-constrained semantics are separate. |
| ADR-016 | IO/ST action usage is derived from captured resources. |
| ADR-017 | The surface language is a restricted R7RS-small Scheme profile. |
| ADR-018 | Type signatures use independent `declare` forms. |
| ADR-019 | M0.1 raw semantics must construct failing executions. |
| ADR-020 | M0.1 borrowing is lexical `with-borrow`; standalone `borrow` is excluded. |
| ADR-021 | M0.1 acceptance uses `ResourceSafe`, not only `NoDoubleDelete`. |
| ADR-022 | M0.1 `if` joins conservatively require identical outer resource states. |
| ADR-023 | Static resource identity uses `BindingId`, not variable names. |
| ADR-024 | Dynamic borrows carry `LoanId`; expired loans are rejected. |
| ADR-025 | AnTT `ResourceSafe` uses `NoDuplicateDeleteFrom` with a deleted-ID set. |
| ADR-026 | The compiler pipeline separates Surface AST, Resolved AST, and Typed Core. |
| ADR-027 | `BindingId` allocation belongs to name resolution and is monotonic across branches. |
| ADR-028 | `Typed Core` carries `Ownership`; Handle ownership is not inferred from Surface AST shape. |
| ADR-029 | M1.1 modules pair independent `declare` signatures with `define` values. |
| ADR-030 | `Handle` function parameters consume owned arguments and `Handle` results are owned. |
| ADR-031 | M1.1 rejects recursion and closure capture. |
| ADR-032 | `ResourceSafe` uses an independent trace-validation state machine. |
| ADR-033 | AnTT `WellFormedState` tracks no-duplicates and deleted-subset invariants. |
| ADR-034 | Bounded generation is deduplicated and checked for alpha-invariance. |
| ADR-035 | M1.3 rejects top-level affine resources. |
| ADR-036 | The evaluator executes Resolved AST with lexical `BindingId` frames. |
| ADR-037 | `LoanId` values are unique across the complete trace history. |
| ADR-038 | AnTT `WellFormedState` includes `AllBelow nextId allocated`. |
| ADR-039 | Owned handles use PureDrop at scope exit, callee return, and temporary discard. |
| ADR-040 | Checked execution requires terminal live resources to equal result-reachable resources. |
| ADR-041 | Raw and checked CLI execution are separate modes. |
| ADR-042 | AnTT models explicit drop as a free operation tracked by `NoDuplicateFreeFrom`. |
| ADR-043 | Raw error paths discard owned temporaries that cannot become the result. |
| ADR-044 | Checked execution requires trace replay, terminal state, and result reachability to agree. |
| ADR-045 | Every finite abstract operation sequence has a total raw execution. |
| ADR-046 | The 4,000-expression and 128 handle-return module suites use full execution validation. |
| ADR-047 | PureDrop scheduling is represented explicitly in Ownership IR cleanup plans. |
| ADR-048 | Cleanup coverage is recomputed from Typed Core and compared bijectively with IR cleanup nodes. |
| ADR-049 | AnTT `CoveredLower` certificates require terminal accounting for every allocated resource. |
| ADR-050 | The Rust Ownership IR and coverage checker remain tested, not proved. |
| ADR-051 | Certificates commit to digests and obligations; the checker recomputes canonical artifacts from authoritative Typed Core. |
| ADR-052 | The untrusted generator is never consulted by the independent checker. |
| ADR-053 | M2.2 binds an external specification digest but does not yet claim specification satisfaction. |
| ADR-054 | Certificate CLI coverage is expression-only; module certificates are deferred. |
| ADR-055 | M2.3 contracts support closed expressions with require/ensure and a result variable. |
| ADR-056 | Satisfies is a required certificate obligation evaluated from the external contract. |
| ADR-057 | Contract satisfaction is executable and tested, not a quantified function proof. |
| ADR-058 | ProgramCorrect retains authoritative computational evidence after independent checking. |
| ADR-059 | Proof erasure removes certificate and obligation fields, then re-executes and compares all computational commitments. |
| ADR-060 | The abstract CoveredLower + RawRuns → SemanticSafety connection is proved; the Rust projection remains tested. |
| ADR-061 | Every AnTT facade invocation uses a fresh temporary project and cache directory. |
| ADR-062 | AnTT receipts commit to proof source, theorem type, counts, checker version, and optional source commit. |
| ADR-063 | M2.5 deferred receipt binding; superseded by ADR-064 and ADR-065. |
| ADR-064 | AnttBinding commits to Typed IR, Ownership IR, specification, coverage, theorem fragment, and the full receipt. |
| ADR-065 | Bound certificates require AnTT-aware verification; base verify and erasure reject them. |
| ADR-066 | Structural receipt binding is tested, not a proof of semantic receipt-to-program correspondence. |
| ADR-067 | M2.7 supported six resource-fragment shapes; superseded by the recursive encoder in ADR-070 and ADR-071. |
| ADR-068 | Canonical proof sources are regenerated byte-for-byte from authoritative Typed Core and contract. |
| ADR-069 | Generated tipoCovered and tipoSemanticSafety proofs are checked by AnTT; the Rust encoder remains tested. |
| ADR-070 | The canonical encoder tracks lexical bindings, resource slots, allocation order, deletion order, and next resource ID recursively. |
| ADR-071 | Nested let/begin, shadowing, and indexed move/delete are supported; borrows, conditionals, functions, modules, and effects are rejected. |
| ADR-072 | Borrow correspondence is trace-level and does not modify the proved resource State/Lower relation. |
| ADR-073 | BorrowTraceSafeFrom validates active loans, fresh loan IDs, matched ends, and no free while borrowed. |
| ADR-074 | Computational digests use canonical sorted state serialization to avoid HashMap-order drift. |
| ADR-075 | Borrow-aware lowering uses a separate BExpr/BorrowLower relation and does not modify the resource State/Lower proof. |
| ADR-076 | M2.10 proved BorrowLower trace safety and closed loans; result liveness/accounting were deferred then and are superseded by ADR-077 and ADR-078. |
| ADR-077 | borrowLowerResultLive proves result liveness for every structural borrow lowering. |
| ADR-078 | M2.11 supplied concrete BAccounted evidence only; superseded by the general preservation theorem in ADR-080. |
| ADR-079 | BAccountedComplete is equivalent to BAccounted and simplifies preservation proofs. |
| ADR-080 | borrowLowerAccounted proves general accounting preservation for all structural borrow lowerings. |
| ADR-081 | BLetValue ties bl-let bindings to owned handle results, eliminating impossible accounting cases. |
| ADR-082 | Raw borrow execution is a total BRawStep/BRawEval function with explicit failure outcomes. |
| ADR-083 | bSafeTraceExecutes and borrowLowerExecutes prove safe traces and structural lowerings execute to b-raw-ok. |
| ADR-084 | Borrow end uses removeLoanId consistently in trace safety, lowering, and raw execution. |
| ADR-085 | M2.14 uses a separate typed expression machine for the pure resource fragment; functions, modules, and effects remain deferred. |
| ADR-086 | Entering a borrow marks the owner as BorrowedOwner, preventing move/delete while allowing nested borrows of the same resource. |
| ADR-087 | The Rust proof_core module is a tested mirror of the M2.14 AnTT definitions, not a proved correctness relation. |
| ADR-088 | M2.15 uses proof-carrying run certificates: Rust emits concrete typing/step derivations and AnTT proves the encoded artifact safe. |
| ADR-089 | Proof-core commitments bind expression, result type, events, final value, and final state with an explicit index-equality witness. |
| ADR-090 | Rust proof-core history vectors use cons order to match AnTT allocated/deleted/active/seen updates. |
| ADR-091 | Quantified function contracts v1 quantify only over finite Bool/Unit domains and exhaustively enumerate every witness. |
| ADR-092 | Function contracts remain separate from module certificates; the CLI accepts exactly one module declaration. |
| ADR-093 | Finite quantified-contract artifacts are proved in AnTT while the Rust parser, evaluator, checker, and certificate pipeline remain tested. |
| ADR-094 | Module contracts are total and ordered: one attachment per declaration in source order plus one closed body contract. |
| ADR-095 | Module certificates use a separate versioned schema and bind named typed modules, Ownership IR, coverage, specification, and computational outcomes. |
| ADR-096 | Declaration contracts execute against authoritative declaration prefixes so earlier globals remain visible and later declarations are excluded. |
| ADR-097 | AnTT module evidence proves a restricted artifact relation, not module execution, sequential globals, cross-declaration calls, or Rust module correctness. |
| ADR-098 | M2.18 is canonical artifact correspondence, not an unqualified full-language semantics claim. |
| ADR-099 | The Typed Core-to-ProofExpr bridge supports the closed M2.14 fragment and explicitly rejects Lambda/Apply, globals, Ref types, and negative integers. |
| ADR-100 | Module correspondence emits concrete per-witness and closed-run evidence; it does not derive universal FunctionSatisfies or module execution semantics. |
| ADR-101 | Canonical artifact proof sources require byte-identical regeneration and real AnTT admission; the Rust bridge and emitter remain tested. |
| ADR-102 | M2.19 proves soundness of AnTT-encoded `tInfer` and primitive `tStepF`, not direct correctness of Rust source. |
| ADR-103 | Primitive step reflection covers literals, allocation, variable lookup, move, delete, and read; control-flow entry and continuations are explicitly unsupported. |
| ADR-104 | The Rust proof-core mirror is tested against an independent oracle with exact error, event, context, state, and history comparisons. |
| ADR-105 | M2.19 deferred general primitive completeness, continuation reflection, full run reflection, and direct Rust correctness; M2.20 addresses the first three, while direct Rust correctness remains deferred. |
| ADR-106 | M2.20 separates saved and current continuation contexts in `TStep` instead of rejecting valid resource histories with equality guards. |
| ADR-107 | `tStepF` covers every `TStep` constructor; completeness retains the Rust duplicate-loan guard and therefore requires `TStateWellFormed`. |
| ADR-108 | The run recorder is total by structural recursion on fuel and preserves Rust's terminal-check order and exact 1024-step boundary. |
| ADR-109 | M2.20 proved run soundness for done, stuck, and limit plus successful recorded-run completeness; M2.21 completes the remaining stuck/limit cases. |
| ADR-110 | Rust LetBody cleanup rejects `BorrowedOwner` to match `TLetClean`; valid typed runs are unchanged. |
| ADR-111 | M2.21 proves `tInferComplete` and derives `tInferNoneRejects` by contradiction from completeness. |
| ADR-112 | Run completeness preserves strict `Below` for done/stuck and exact count equality for limit; limit has no terminal premise. |
| ADR-113 | `tRunFComplete` dispatches over all `TRunFRel` constructors, completing done/stuck/limit reflection. |
| ADR-114 | Rust boundary tests pin 1023-transition success, 1024-transition limit, initial-Done success, and stuck precedence on the last permitted iteration. |
| ADR-115 | M2.22 introduces independent `TStepFails` semantics and proves exact stuck-error reflection in both directions. |
| ADR-116 | Failure reflection is unconditional over raw configurations; `te-unsupported` has no relation constructor, and guard order and zero payloads are preserved. |
| ADR-117 | M2.23 uses a conservative seven-flag effect summary for the closed internal resource-event fragment; IO/ST semantics remain deferred. |
| ADR-118 | Expression and module certificates move to v2 and bind a domain-separated Effect IR digest through checking, AnTT binding, semantic safety, and erasure. |
| ADR-119 | M2.24 keeps `Env` as the v2 commitment DTO but removes its default; production authority is resolved from exact dependency/specification files and the AnTT binary/report. |
| ADR-120 | Expression certificate CLI entry points re-run typechecking from resolved input; typed-level APIs remain trusted-input helpers and erasure never recovers authority from the certificate. |
| ADR-121 | M2.25 checks closed proof-core certificates through a linked `TRunRecord`, with explicit inference, endpoint, flattened-event, per-step, and tail-link gates. |
| ADR-122 | The AnTT certificate checker is proved sound and complete against `ProofCoreCertificateOK` and bridged to `CommittedProofCoreSafety`; Rust serde, metadata, effects, contracts, functions, and modules remain outside that theorem. |
| ADR-123 | M2.26 introduces a versioned Rust-shaped proof-core certificate with vector `steps`/`step_events`, an independent Rust checker, canonical AnTT emission, and certificate CLI commands. |
| ADR-124 | The Rust-shaped checker is proved sound to M2.25, canonically round-trip complete for `CanonicalRun`, and safe through `CommittedProofCoreSafety`; direct Rust DTO/checker/serde correctness remains deferred. |
| ADR-125 | M2.27 introduces `ProofCoreReceiptClaim` and `RProofCoreReceipt`; `rCheckReceipt` requires exact claim equality plus M2.26 certificate acceptance. |
| ADR-126 | Receipt acceptance preserves exact claim equality and committed safety. The Rust envelope verifies canonical source, source/type digests, exact theorem name, normalized exact type, and facade receipt equality; SHA-256, facade, decoding, and direct Rust correctness remain trusted or deferred. |
| ADR-127 | M2.28 adds a parallel first-order unary-function `F*` semantics instead of extending the M2.14 `T*` machine; non-capturing Lambda/Apply, executable inference reflection, and big-step type soundness are proved. |
| ADR-128 | `F*` resource safety and executability are deferred until owned-variable moves are modelled explicitly; the current relation permits aliasing and cannot support a sound general context-consistency preservation theorem. |
| ADR-129 | M2.29 splits owned variable reads into copy and move rules, adds context linearity/disjointness/unaliasing invariants, and proves framed resource safety for successful `FEval` runs through `fEvalSafeFrame` and typed `fEvalSafe`. |
| ADR-130 | Plain `FHasType` executability remains deferred because static typing does not thread runtime move/delete state; a future execution-aware typing judgment is required before claiming every well-typed term executes. |
| ADR-131 | M2.30 adds output-indexed `FExecHasType`, `FExecClean` plans, `FExecContext`, and `FExecRun`; `fExecHasTypeRun` constructs successful `FEval` derivations and `fExecHasTypeExecutes` projects the evaluation evidence. |
| ADR-132 | Executability is proved for the execution-aware fragment only. Plain `FHasType` remains unchanged and non-executable for moved/deleted-slot and effectful-context counterexamples. |
| ADR-133 | M2.31 adds a static-binding CEK machine with `FCont`, `FConfig`, `FStep`, `FSteps`, `FTerminal`, and `FProgress`; `fEvalSteps` proves forward reflection from `FEval`, and `fExecHasTypeProgress` proves initial execution-typed weak progress. |
| ADR-134 | One-step/terminal-run/big-step determinism, residual configuration typing, step type preservation, reverse reflection, and executable `FStepF` remain deferred; the raw machine may execute ill-typed lambda bodies while static inference rejects them. |
| ADR-135 | M2.32 resolves cleanup-proof uniqueness without axiom K by relating `FLetClean` to canonical computational outputs and proving determinism through the total `fStepF` interpreter plus `fStepFComplete`. |
| ADR-136 | `fStepDeterministic`, `fStepsTerminalDeterministic`, and `fEvalDeterministic` are proved; unqualified `FSteps` determinism remains false, and arbitrary `fStepF` soundness/failure reflection remains deferred. |
| ADR-137 | M2.33 adds external execution-aware residual judgments `FKontExec` and `FConfigExec`, keeping operational configurations proof-free and reusing `FExecHasType`/`FExecClean` evidence for each continuation phase. |
| ADR-138 | Residual cleanup preservation uses computed `fStepF` outputs plus `fStepFComplete` rather than matching two `FLetClean` proofs, avoiding axiom-K obligations; static residual projection and typed reverse reflection remain deferred. |
| ADR-139 | M2.34 proves closed typed reverse reflection by constructing the canonical `FEval` from `FExecHasType`, reflecting it to `FSteps`, and aligning it with the supplied terminal run through determinism and `fDoneConfigInj`. |
| ADR-140 | `fConfigExecStepsEval` requires execution-aware source typing and a closed terminal endpoint; unrestricted reverse reflection remains false, and the theorem does not claim structural run-to-derivation correspondence. |
| ADR-141 | M2.35 uses a value-indexed `FContStackHasType` so static projection matches the evidence retained by `FKontExec`; a type-indexed stack would require strengthening `fke-apply-func` with function-value/base-result evidence. |
| ADR-142 | `FConfigHasType` is a deliberate weakening: moved/deleted variable reads and dead handles remain statically accepted, so static residual executability/progress and unrestricted reverse reflection stay deferred. |
| ADR-143 | M2.36 uses a type-indexed pending stack for evaluation and type-indexed tails for done frames, so push steps do not require future result values; apply-function frames also commit to the actual function value and body. |
| ADR-144 | Static preservation is proved for `FStepNonCleanup` steps and for execution-aware runs; unqualified static cleanup preservation stays deferred because static restoration frames lack the execution invariants needed to canonicalize arbitrary cleanup proofs. |
| ADR-145 | M2.37 introduces `FConfigCleanupReady`: non-cleanup heads are trivially ready, while let-body/apply-return cleanup heads carry `FConfigExec`; readiness is an explicit premise, not a consequence of static typing. |
| ADR-146 | Full forward preservation is proved for ready steps and `FStepsCleanupReady` runs by boolean dispatch to M2.36 non-cleanup preservation or the execution-aware cleanup corollary, avoiding new dependent cleanup matching. |
| ADR-147 | M2.38 keeps the raw deterministic interpreter unchanged and proves computed-step soundness only under `FConfigExec`; unrestricted raw soundness is false for ill-typed function slots/values. |
| ADR-148 | Equality-indexed `FComputedSteps` bridges computed and relational runs under execution-aware typing; `fs-stuck` is characterized as terminal only inside that typed scope, not as a raw failure relation. |
| ADR-149 | M2.39 repairs raw `fStepF` only where relational `FStep` demands evidence: function-slot copy, function let-value, let-body restoration tails, and apply-return singleton base/context shapes. Lambda creation and direct application remain unrestricted. |
| ADR-150 | The repaired interpreter has unrestricted successful computed-step reflection (`fStepFSound`) and computed-run reflection (`fComputedStepsToSteps`); structured stuck/error reflection and termination remain separate. |
| ADR-151 | M2.40 keeps payload-free `fs-stuck` and defines `FStepFailure`/`FStepFails` indexed only by raw `FConfig`, with terminal stuck wrapped separately as `ff-already-done`. |
| ADR-152 | Structured stuck reflection is unconditional and preserves guard precedence through carried evidence; later-failure constructors include earlier successful checks, and terminal/failure corollaries derive from the two reflection theorems. |
| ADR-153 | M2.41 keeps `FRunResult` payload-free and uses a linked `FRunRecord`; done/stuck require strict `Below`, while limit uses exact count equality and has no terminal premise. |
| ADR-154 | The run recorder is an abstract `F*` contract: it proves totality and exact done/stuck/limit reflection but does not prove Rust/frontend correspondence, unbounded termination, or a universal 1024-step success bound. |
| ADR-155 | M2.42 keeps the endpoint equality explicit and composes recorded `FSteps` with `fConfigExecStepsEval`; it proves typed done-run adequacy without claiming unrestricted reverse reflection or structural run-to-derivation correspondence. |
| ADR-156 | M2.43 keeps the Rust recorder payload-free and routes legacy `run` through the same detailed loop; the mirror is tested against an independent oracle and absolute boundary fixtures, while direct Rust/AnTT correctness remains deferred. |
| ADR-157 | M2.44 adds an additive structured classifier over the current Rust fragment; legacy `step`/`run` semantics and diagnostics remain authoritative and unchanged, and the classifier is labelled a tested partial/overlap mirror rather than a 26-constructor equivalence proof. |
| ADR-158 | M2.45 uses canonical `FInt = fi-pos Nat | fi-negsuc Nat` for abstract `F*` integer literals; existing semantic clauses remain structurally unchanged, while arithmetic, Rust `T*` signed integers, frontend `i64` correspondence, and parser-range correctness stay deferred. |
| ADR-159 | M2.46 adds total canonical `FInt` addition by structural Nat addition and mixed-sign cancellation; `f-add` evaluates left-to-right through two continuation frames, with non-integer return failures and no overflow or machine-integer claim. |
