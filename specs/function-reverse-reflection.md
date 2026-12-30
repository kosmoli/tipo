# M2.34 first-order function typed reverse reflection

## Purpose

M2.34 proves typed reverse reflection for the first-order `F*` fragment. Given
an execution-aware typed initial configuration and a closed terminal small-step
run, it reconstructs a big-step `FEval` with exactly the run's events and
terminal outputs.

Unrestricted `FSteps → FEval` remains false: the raw machine can execute an
ill-typed lambda body. The theorem therefore requires `FConfigExec` evidence.

## Theorem

```text
fConfigExecStepsEval :
  FConfigExec (fc-eval bindings ctx expr state nil) ty →
  FSteps (fc-eval bindings ctx expr state nil) events
    (fc-done bindings ctx' value final nil) →
  FEval bindings ctx expr state events ctx' value final
```

Terminality is encoded by the `fc-done ... nil` endpoint. No redundant
`FTerminal` premise is needed.

## Proof method

1. Invert the initial `FConfigExec` to obtain `FExecContext` and `FExecHasType`.
2. Construct the canonical big-step evaluation with `fExecHasTypeExecutes`.
3. Reflect it to `FSteps` with `fEvalSteps`.
4. Compare the canonical and supplied terminal runs with
   `fStepsTerminalDeterministic`.
5. Project the final-configuration equality with `fDoneConfigInj`.
6. Transport the canonical `FEval` along event, context, value, and final-state
   equalities with `fEvalOutputRespect`.

This is an adequacy theorem: the `FEval` witness comes from existing
executability, while determinism proves that it has exactly the raw run's
observable output. It does not claim that the derivation structurally mirrors
the supplied step sequence.

## Non-vacuity

Required probes:

- unit, bool, int, allocation, identity application;
- let-drop and handle return;
- both if branches;
- handle-variable application with caller move and callee drop;
- raw ill-typed lambda-body run paired with initial `FConfigExec` rejection;
- typed terminal value for an ill-typed dead branch, showing that terminal
  typing alone is insufficient.

## Proof boundary

Proved in M2.34: closed typed reverse reflection from execution-aware residual
typing plus a terminal run.

Deferred: unrestricted reverse reflection, static residual executability/progress,
structural run-to-derivation correspondence, unrestricted raw computed-step soundness and structured stuck/error reflection, raw error unwind, terminal accounting/leak
freedom, Rust mirror correctness, Typed Core/source translation, canonical proof
emission, certificates, closures, globals, modules, recursion, higher-order
functions, borrows/Ref, effects, and negative integers.
