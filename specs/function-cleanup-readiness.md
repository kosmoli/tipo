# M2.37 first-order function cleanup readiness

## Purpose

M2.37 adds an explicit cleanup-readiness predicate and proves full forward
static type preservation for ready configurations and ready runs.

M2.36 proved non-cleanup static step preservation and an
execution-aware-run-to-static corollary. It deliberately did not claim
unqualified static cleanup preservation. M2.37 makes the missing premise
explicit instead of hiding it inside the typing judgment.

## Readiness judgment

```text
data FConfigCleanupReady : FConfig → FType → Type 0
```

Evaluation, terminal done, and done configurations headed by let, if,
apply-function, or apply-argument are ready without extra evidence. Done
configurations headed by let-body or apply-return carry `FConfigExec` for the
whole configuration.

```text
fConfigCleanupReadyLetBodyInv :
  FConfigCleanupReady config out → FConfigExec config out

fConfigCleanupReadyApplyReturnInv :
  FConfigCleanupReady config out → FConfigExec config out
```

The inversions apply to the corresponding cleanup-headed configurations.

## Preservation

```text
fStepPreservesConfigHasTypeReady :
  (step : FStep before events after) →
  FConfigHasType before out → FConfigCleanupReady before out →
  FConfigHasType after out
```

A boolean dispatcher reuses `fStepPreservesConfigHasType` for non-cleanup
steps and `fStepPreservesConfigExecHasType` for cleanup steps. No new theorem
dependent-matches a cleanup proof against a static typing proof.

```text
data FStepsCleanupReady :
  FConfig → List BEvent → FConfig → FType → Type 0

fStepsPreserveConfigHasTypeReady :
  FConfigHasType before out → FStepsCleanupReady before events after out →
  FConfigHasType after out
```

`FStepsCleanupReady` carries readiness at every intermediate configuration.
It can be constructed from execution-aware typing and an `FSteps` run:

```text
fStepsCleanupReadyOfExec :
  FConfigExec before out → FSteps before events after →
  FStepsCleanupReady before events after out
```

## Non-vacuity

Required probes:

- execution-aware let-body and apply-return frames project to readiness;
- non-cleanup configurations are ready without execution evidence;
- cleanup readiness supports exact drop/keep step outputs and caller/outer
  context restoration;
- full step preservation covers cleanup and non-cleanup constructors;
- ready-run preservation covers identity, let-drop, and nested cleanup;
- static cleanup typing without readiness remains accepted, demonstrating
  that readiness is an explicit extra premise;
- readiness does not imply unrestricted executability of the tail.

## Proof boundary

Proved in M2.37: cleanup-readiness projection/inversion, full step preservation
under readiness, and ready-run preservation.

Deferred: deriving cleanup readiness from static typing alone, unqualified
static cleanup preservation, static residual executability/progress,
termination, liveness, cleanup/resource safety beyond the reused
execution-aware theorems, event accounting, reverse reflection from static
typing, structural run-to-derivation correspondence, unrestricted raw computed-step soundness and structured stuck/error reflection, Rust mirror correctness, Typed Core/source
translation, canonical proof emission, certificates, closures, globals,
modules, recursion, higher-order functions, borrows/Ref, effects, and negative
integers.
