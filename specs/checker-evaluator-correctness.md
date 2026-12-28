# M2.19 proof-core checker/primitive-evaluator correctness

## Purpose

M2.19 proves a machine-checked correctness relation for the executable proof-core
mirror's expression typing and single-step evaluation. It does not formalize
Rust source or the full Typed Core frontend.

The relation is:

- `tInfer` is an AnTT executable transcription of the Rust `proof_core::infer`
  algorithm;
- `tStepF` is an AnTT total transcription of `proof_core::step`;
- `tInfer` is sound and complete with respect to `THasType`;
- `tStepF` is sound with respect to `TStep` for the primitive evaluator forms;
- primitive completeness is exercised by concrete reflection probes, while the
  general primitive-completeness theorem remains deferred;
- an independent Rust oracle differentially tests the real `proof_core`
  implementation against separately written semantics.

## Fragment

The fragment is the closed M2.14 expression language:

- `Unit`, `Bool`, Nat-valued `Int`, `NewHandle`;
- `Var`, `Let`, binary `Begin`, `If`;
- `Move`, `Delete`, `WithBorrow`, `Read`.

Lambda/Apply, globals, modules, effects, negative integers, open runs, and
unbounded termination are outside this milestone.

## Executable AnTT definitions

`TOption A` provides total lookup and inference results.

`tInfer : List TBinding → TExpr → TOption TType` mirrors the Rust inference
rules, including readable variables, let annotation checks, branch type equality,
owned move/delete, borrowed-owner marking, and borrow escape rejection.

`TStepResult` is either `ts-step events next` or `ts-stuck error`.
`tStepF : TConfig → TStepResult` is total. Its successful cases cover the
primitive evaluator forms: literals, allocation, variable lookup, move, delete,
and read. Control-flow entry and all continuation returns are represented as
`ts-stuck te-unsupported`; they are not claimed by the reflection theorem.

## Theorems

Expression typing:

```text
tInfer ctx expr = to-some ty  ->  THasType ctx expr ty
THasType ctx expr ty          ->  tInfer ctx expr = to-some ty
tInfer ctx expr = to-none     ->  THasType ctx expr ty -> bottom
```

Primitive single-step evaluation:

```text
tStepF c = ts-step events next       ->  TStep c events next
```

General primitive completeness and continuation reflection are deferred.

Concrete reflection probes cover a unit step, a bad delete, a valid delete, and
a borrow/read step. Proof-source mutations replace the reflection theorems with
wrong conclusions and require AnTT rejection.

## Rust differential oracle

The Rust oracle imports only public datatype and error definitions. It does not
call production `infer`, `config_has_type`, `step`, `run`, trace validation, or
bridge helpers.

The differential suite compares exact results, including error payloads, event
order, context order, state history order, and continuation order. It includes:

- typing KATs for every constructor and guard;
- single-step KATs for every evaluator and continuation branch;
- malformed contexts and guard-order cases;
- deterministic bounded generation of expressions and configurations;
- exact `ProofRun` history and step-limit boundary tests;
- mutation guards for lookup, typing comparisons, event emission, cleanup, and
  history recording.

## Proof boundary

AnTT proves correctness of the AnTT-encoded executable functions relative to
the existing inductive semantics. The Rust `proof_core` implementation is
tested against an independent oracle, not directly verified.

The following remain deferred:

- direct correctness of Rust source, `u64`/`Vec` representation, or memory behavior;
- `config_has_type` and continuation-stack reflection;
- general primitive-step completeness and all control-flow/continuation step
  reflection;
- full `run` recorder reflection and unbounded termination;
- Typed Core resolver/checker/lowering/evaluator correspondence;
- raw fault totality, terminal accounting, modules, effects, and backend artifacts.
