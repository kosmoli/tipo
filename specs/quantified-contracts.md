# M2.16 finite quantified function contracts

## Purpose

M2.16 extends closed-expression contracts with universal quantification over a
unary function parameter. The first version is deliberately restricted to the
finite domains `Bool` and `Unit`, so the executable checker can enumerate the
entire domain instead of sampling or claiming an unsound proof over infinite
`Int` inputs.

`Int`, `Handle`, `Ref`, function-valued parameters, multi-parameter functions,
modules, recursion, and effects remain deferred.

## Syntax

The existing closed form is unchanged:

```scheme
(contract name
  (require boolean-expression)
  (ensure (result) boolean-expression))
```

A quantified contract adds one root-level `forall` clause:

```scheme
(contract name
  (forall (x Bool|Unit)
    (require boolean-expression)
    (ensure (result) boolean-expression)))
```

Rules:

- exactly one binder and one type symbol are allowed;
- the binder name must not be `result`;
- the binder is in scope in both `require` and `ensure`;
- `result` remains available only in `ensure`;
- `forall` is a root contract clause, not a `ContractExpr` operator;
- all other variables are rejected;
- the expression grammar is unchanged.

## Runtime semantics

A quantified contract applies to a `TypedExpr` whose type is a unary arrow. The
parameter type must equal the declared `Bool` or `Unit` type.

Checking order:

1. validate syntax, binder scope, and function type;
2. evaluate `require` for every witness in canonical order (`#f`, `#t`, or
   `(unit)`), stopping on the first false, non-Boolean, or error result;
3. evaluate the typed expression once and require a function value;
4. for each witness, apply the function in isolated evaluator state, validate
   the resulting execution against the declared result type, bind the witness
   and call result, and evaluate `ensure`;
5. succeed only if every witness passes.

Each call starts from a fresh state. Resource IDs and loan IDs therefore reset
per witness, and no state is shared between quantified calls. The contract
report keeps the function value as `result`.

This is exhaustive universal satisfaction over the declared finite domain. It
is not a claim about `Int` or other infinite/stateful domains.

## Certificate integration

`Contract` gains an optional serialized `parameter` field. Closed contracts use
`None` and retain their exact legacy JSON and specification digest. Quantified
contracts commit to binder name, binder type, `require`, and `ensure` through
the existing `specification_digest`.

The existing certificate schema, `Satisfies` obligation, verification, erasure,
and closed-expression CLI remain unchanged. A quantified contract is accepted
only when its function type and all finite witnesses pass.

## AnTT artifact semantics

AnTT defines:

- `FiniteValueOf` and the complete `Bool`/`Unit` witness lists;
- `FunctionContract A R` with pre/post predicates;
- `FiniteSatisfies` for denotational finite-domain behavior;
- `FunctionRun` and `FunctionBehavior` over the M2.14 typed expression machine;
- `FunctionSatisfies`, a direct per-run quantified contract predicate;
- `FunctionRunSafe` and `ContractSemanticSafety`;
- a completeness theorem converting exhaustive finite witness evidence into
  `FiniteSatisfies`.

The proved object is the artifact relation: accepted per-witness evidence
establishes finite quantified satisfaction and packages it with a safe typed
run. The Rust parser, evaluator, contract checker, and certificate pipeline
remain tested, not proved.

## Non-vacuity and mutation

The milestone includes:

- an identity function on `Bool` with a passing quantified contract;
- a constant function on `Unit`;
- a false `require` witness;
- a false `ensure` witness;
- rejection of `Int` quantification and invalid binder/type combinations;
- digest compatibility for legacy closed contracts and sensitivity for
  quantified contracts;
- AnTT witnesses for finite completeness and function-run safety;
- proof-source mutation of the completeness/safety theorems;
- Rust mutation of binder validation, witness enumeration, and ensure checking.
