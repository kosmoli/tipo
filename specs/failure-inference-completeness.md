# M2.21 failure and inference completeness

## Purpose

M2.21 closes two completeness gaps in the proof-core reflection:

- every inductive `THasType` derivation is accepted by executable `tInfer`;
- every `TRunFRel` result is reproduced by total fuel-indexed `tRunF`, including
  stuck and limit records.

It does not define the independent error relation added in M2.22 or prove
direct Rust correctness.

## Inference completeness

```text
tInferComplete :
  THasType ctx expr ty →
  tInfer ctx expr = to-some ty

tInferNoneRejects :
  THasType ctx expr ty →
  tInfer ctx expr = to-none →
  bottom
```

The proof uses forward reflection lemmas for binding lookup, readability,
ownability, owned/borrowed bindings, let bindings, type equality, and borrow
escape. None-rejection follows by composing completeness with the impossible
`to-some`/`to-none` equality.

## Run failure completeness

```text
tRunFComputedStuck :
  TComputedRecordedSteps config bad run →
  Below (tRunCount run) fuel →
  (TTerminal bad → bottom) →
  tStepF bad = ts-stuck error →
  tRunF fuel config = tr-stuck error run

tRunFComputedLimit :
  TComputedRecordedSteps config bad run →
  tRunCount run = fuel →
  tRunF fuel config = tr-limit run

tRunFComplete :
  TRunFRel fuel config result →
  tRunF fuel config = result
```

`Below` remains strict for done/stuck records. Limit uses exact count equality
and intentionally has no terminal premise: a run that reaches terminal on the
last permitted transition still returns `tr-limit`.

## Executable boundary coverage

Rust characterization tests pin:

- 1023 successful transitions followed by the 1024th terminal check succeed;
- 1024 transitions without a final terminal check return `StepLimit`;
- an initial `Done` with empty continuation succeeds with one recorded config;
- an immediate stuck step returns its exact error;
- a stuck step on the 1024th permitted iteration returns the stuck error, not
  `StepLimit`.

AnTT probes cover every inference constructor, index-sensitive lookup/borrow
cases, none-rejection, immediate stuck, nonterminal limit, terminal limit, and
round trips for all three `TRunResult` constructors.

## Proof boundary

AnTT proves completeness of the encoded inference and run-recorder functions.
The Rust implementation remains tested by the independent oracle.

The independent error relation and exact error reflection are proved separately
in `specs/error-relation.md`.

Deferred:

- unbounded termination;
- direct correctness of Rust source or its representation;
- Typed Core/frontend correspondence;
- Lambda/Apply, modules, effects, and backend artifacts.
