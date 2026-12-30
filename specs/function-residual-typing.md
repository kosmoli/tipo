# M2.33 first-order function residual typing

## Purpose

M2.33 adds execution-aware typing for residual `FConfig` configurations and
continuation stacks. It keeps the operational `FCont`, `FConfig`, `FStep`, and
`FSteps` proof-free and unchanged.

Plain static `FHasType` is insufficient for residual configurations because a
statically valid body may still read a moved or deleted slot. The residual
judgment therefore carries `FExecHasType` evidence for the current expression or
pending continuation phase, plus the runtime context/liveness/aliasing evidence
needed to construct the next phase.

## Judgments

```text
data FKontExec :
  List FBinding → List FSlot → FValue → BState →
  List FCont → FType → Type 0

data FConfigExec : FConfig → FType → Type 0
```

`FKontExec bindings ctx value state kont out` means that the current done
configuration is execution-ready and that `kont` consumes `value` and eventually
produces `out`.

Continuation constructors cover:

- nil terminal return;
- let value and let body/cleanup;
- selected true/false if branches;
- apply function, apply argument, and callee return/caller restoration.

`FConfigExec` has evaluation and done constructors. Evaluation carries an
`FExecHasType` derivation for the current expression and a residual continuation
proof for its result.

## Theorems

```text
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

`fConfigExecProgress` proves that every typed nonterminal residual configuration
has a step, and every typed terminal configuration is terminal.

## Proof method

- Initial evaluation inhabitation uses `fExecHasTypeRun`, `fExecRunContext`, and
  the run report's final context/liveness/unalias evidence.
- Primitive steps reuse the continuation proof unchanged.
- Let/if/apply entry steps decompose the current `FExecHasType` derivation and
  construct the matching continuation evidence from the sub-evaluation's
  output context.
- Let-value and apply-argument steps construct the extended body context with
  `fExecContextCons` or `fExecContextSingleton`.
- Cleanup returns use `fStepFLetBody` / `fStepFApplyReturn` and
  `fStepFComplete` to identify the arbitrary relational step output with the
  canonical computed output, then transport the continuation proof. This
  avoids matching two cleanup proofs and therefore avoids axiom-K obligations.
- Progress inverts the current execution evidence or continuation constructor.

## Non-vacuity

Required probes:

- initial and terminal configurations for unit, int, allocation, identity,
  let-drop, handle-variable application, and handle return;
- residual let, if, apply-function, apply-argument, and callee-return frames;
- moved/deleted variable rejection paired with inhabited plain-static typing;
- wrong-type done value rejection;
- dead terminal handle rejection;
- ill-typed lambda-body rejection, paired with a raw small-step prefix that
  reaches the ill-typed apply-argument residual.

## Proof boundary

Proved in M2.33: execution-aware residual configuration/continuation typing,
initial inhabitation, one-step and multi-step preservation, and residual
progress.

Deferred: unqualified static cleanup preservation, static residual
executability/progress, unrestricted reverse reflection,
unrestricted raw computed-step soundness and structured stuck/error reflection, raw error unwind, terminal
accounting/leak freedom, Rust mirror correctness, Typed Core/source translation,
canonical proof emission, certificates, closures, globals, modules, recursion,
higher-order functions, borrows/Ref, effects, and negative integers.
