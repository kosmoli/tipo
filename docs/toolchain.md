# M2.48 toolchain and reproducibility

## Pinned inputs

- Rattle/AnTT commit: `3237c1496bb7566637d2bacf51c67d8c984d4e56`
- AnTT source hash: `src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52`
- Rust toolchain: `nightly-2026-08-15`
- `rustc`: `1.99.0-nightly (d453bdd8f 2026-08-14)`
- `cargo`: `1.99.0-nightly (eb98b54bc 2026-08-11)`

## Build

The M2.48 checker was built with:

```sh
CARGO_PROFILE_RELEASE_LTO=false \
CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 \
cargo build --release -p antt -p antt-core
```

The repository's Cargo configuration enables overflow checks. The build log for
the `antt` binary showed `-C overflow-checks=on`.

## Verify

Put `antt` on `PATH`, or set `ANTT_BIN` explicitly:

```sh
ANTT_BIN=/path/to/antt ANTT_SOURCE=/path/to/rattle ./scripts/verify_m2_48.sh
```

Resolve and print the authoritative environment bundle with:

```sh
ANTT_BIN=/path/to/antt ANTT_SOURCE=/path/to/rattle \
  cargo run -q -p tipo-reference-interpreter -- authority
```

The pinned Rattle/AnTT checkout and release binary are kept outside scratch
caches at `/home/komo/works/tipo-tools/rattle` on the development machine.
`ANTT_SOURCE` must point to that checkout (or another checkout at the same
commit) when commit verification is desired.

```sh
antt check --no-cache Lib.antt
antt type --no-cache Lib.antt well_typed_raw_sound
antt type --no-cache Lib.antt tClosedRunSafe
antt type --no-cache Lib.antt proofCoreRunSafe
antt type --no-cache Lib.antt finiteComplete
antt type --no-cache Lib.antt functionRunSafety
antt type --no-cache Lib.antt functionContractSemanticSafety
antt type --no-cache Lib.antt finiteWitnessComplete
antt type --no-cache Lib.antt moduleEvidenceSound
antt type --no-cache Lib.antt committedModuleArtifactSound
antt type --no-cache Lib.antt duplicateDeleteNotSafe
antt type --no-cache Lib.antt tInferSound
antt type --no-cache Lib.antt tStepFSound
antt type --no-cache Lib.antt tipoProofCoreCheckerEvaluatorSound
antt type --no-cache Lib.antt tStepFComplete
antt type --no-cache Lib.antt tRunFSound
antt type --no-cache Lib.antt tRunFCompleteRecorded
antt type --no-cache Lib.antt tRecordedStepsToSteps
antt type --no-cache Lib.antt tInferComplete
antt type --no-cache Lib.antt tInferNoneRejects
antt type --no-cache Lib.antt tRunFComputedStuck
antt type --no-cache Lib.antt tRunFComputedLimit
antt type --no-cache Lib.antt tRunFComplete
antt type --no-cache Lib.antt tStepFStuckSound
antt type --no-cache Lib.antt tStepFStuckComplete
antt type --no-cache Lib.antt tipoProofCoreErrorReflection
antt type --no-cache Lib.antt tStepFailsUnsupported
antt type --no-cache Lib.antt tStepsEffectSafe
antt type --no-cache Lib.antt tClosedRunEffectSafe
antt type --no-cache Lib.antt effectCommitmentSound
antt type --no-cache Lib.antt tCheckCertificateSound
antt type --no-cache Lib.antt tCheckCertificateComplete
antt type --no-cache Lib.antt tCheckCertificateCommittedSound
antt type --no-cache Lib.antt tCheckCertificateCommittedComplete
antt type --no-cache Lib.antt rCheckCertificateSound
antt type --no-cache Lib.antt rCertificateRoundTrip
antt type --no-cache Lib.antt rCheckCertificateCompleteCanonical
antt type --no-cache Lib.antt rCheckCertificateCommittedSound
antt type --no-cache Lib.antt rCheckReceiptSound
antt type --no-cache Lib.antt rCheckReceiptComplete
antt type --no-cache Lib.antt rCheckReceiptCompleteCanonical
antt type --no-cache Lib.antt rCheckReceiptCommittedSound
antt type --no-cache Lib.antt fInferSound
antt type --no-cache Lib.antt fInferComplete
antt type --no-cache Lib.antt fEvalTypeSound
antt type --no-cache Lib.antt fEvalSafeFrame
antt type --no-cache Lib.antt fEvalSafe
antt type --no-cache Lib.antt fExecHasTypeHasType
antt type --no-cache Lib.antt fExecHasTypeValueTyped
antt type --no-cache Lib.antt fExecHasTypeRun
antt type --no-cache Lib.antt fExecHasTypeExecutes
antt type --no-cache Lib.antt fEvalSteps
antt type --no-cache Lib.antt fProgressOfSteps
antt type --no-cache Lib.antt fExecHasTypeProgress
antt type --no-cache Lib.antt fStepFComplete
antt type --no-cache Lib.antt fStepDeterministic
antt type --no-cache Lib.antt fStepsTerminalDeterministic
antt type --no-cache Lib.antt fEvalDeterministic
antt type --no-cache Lib.antt fExecHasTypeConfigExec
antt type --no-cache Lib.antt fExecHasTypeDoneConfigExec
antt type --no-cache Lib.antt fStepPreservesConfigExec
antt type --no-cache Lib.antt fStepsPreserveConfigExec
antt type --no-cache Lib.antt fConfigExecProgress
antt type --no-cache Lib.antt fEvalOutputRespect
antt type --no-cache Lib.antt fConfigExecStepsEval
antt type --no-cache Lib.antt fKontExecContStackHasType
antt type --no-cache Lib.antt fConfigExecHasType
antt type --no-cache Lib.antt fHasTypeConfigHasType
antt type --no-cache Lib.antt fValueHasTypeDoneConfigHasType
antt type --no-cache Lib.antt fStepPreservesConfigHasType
antt type --no-cache Lib.antt fStepsPreserveConfigExecHasType
antt type --no-cache Lib.antt fContTypeStackHasValueStack
antt type --no-cache Lib.antt fStepPreservesConfigHasTypeReady
antt type --no-cache Lib.antt fStepsPreserveConfigHasTypeReady
antt type --no-cache Lib.antt fConfigExecCleanupReady
antt type --no-cache Lib.antt fStepFSound
antt type --no-cache Lib.antt fComputedStepsToStepsExec
antt type --no-cache Lib.antt fStepFConfigExecStuckTerminal
antt type --no-cache Lib.antt fConfigExecComputedStepsEval
antt type --no-cache Lib.antt fStepFSound
antt type --no-cache Lib.antt fComputedStepsToSteps
antt type --no-cache Lib.antt fStepFSoundExec
antt type --no-cache Lib.antt fFunctionSlotFComplete
antt type --no-cache Lib.antt fStepFStuckSound
antt type --no-cache Lib.antt fStepFStuckComplete
antt type --no-cache Lib.antt fStepFFailureOfStuckOfNotTerminal
antt type --no-cache Lib.antt fStepFTerminalOfStuckOfNoFailure
antt type --no-cache Lib.antt fStepFFailureNotStep
antt type --no-cache Lib.antt fRunFSound
antt type --no-cache Lib.antt fRunFCompleteRecorded
antt type --no-cache Lib.antt fRunFComputedStuck
antt type --no-cache Lib.antt fRunFComputedLimit
antt type --no-cache Lib.antt fRunFComplete
antt type --no-cache Lib.antt fRunFDoneSteps
antt type --no-cache Lib.antt fStepsEndRespect
antt type --no-cache Lib.antt fConfigExecRunFDoneEval
antt type --no-cache Lib.antt fConfigExecRunFDoneRelEval

Canonical artifact commands:

```sh
tipo emit-typed-proof-core-proof program.scm proofs/minimal/Lib.antt
tipo check-typed-proof-core program.scm proofs/minimal/Lib.antt proof.antt
tipo emit-module-correspondence-proof module.scm contract.scm certificate.json proofs/minimal/Lib.antt
tipo check-module-correspondence module.scm contract.scm certificate.json proofs/minimal/Lib.antt proof.antt
tipo emit-proof-core-certificate request.json proofs/minimal/Lib.antt
tipo check-proof-core-certificate request.json proofs/minimal/Lib.antt proof.antt m226CertificateCorrect
tipo emit-proof-core-receipt request.json proofs/minimal/Lib.antt
tipo check-proof-core-receipt request.json proofs/minimal/Lib.antt receipt.json
```

The Rust workspace is tested with the stable toolchain available on the host.
The AnTT checker must be built with the pinned nightly above.
