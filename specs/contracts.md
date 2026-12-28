# M2.17 contracts

## Closed-expression syntax

```scheme
(contract name
  (require boolean-expression)
  (ensure (result) boolean-expression))
```

The closed form is unchanged. `require` runs in an empty environment; `ensure`
may reference `result`.

## Finite quantified function syntax

```scheme
(contract name
  (forall (x Bool|Unit)
    (require boolean-expression)
    (ensure (result) boolean-expression)))
```

The binder is in scope in both clauses. Exactly one unary `Bool` or `Unit`
parameter is supported; `Int`, `Handle`, `Ref`, function-valued parameters, and
multi-parameter functions are rejected. `result` remains ensure-only and is a
reserved binder name.

Contract expressions support integer/boolean/unit literals, variables,
`result`, equality, integer ordering, `not`, `and`, and `or`. Unknown operators,
wrong arity, unbound variables, and `result` in `require` are rejected.

## Satisfaction

Closed checking keeps the M2.3 order: validate, evaluate `require`, evaluate the
authoritative program, then evaluate `ensure` with `result`.

Quantified checking validates the unary arrow signature, evaluates `require`
for every finite witness, evaluates the function once, then applies it to every
witness in isolated evaluator state. Each call is execution-validated against
the declared result type before `ensure` is evaluated with the witness and call
result. Canonical witness order is `#f`, `#t` for `Bool`, and `(unit)` for `Unit`.

This is exhaustive universal satisfaction over the declared finite domain, not
sampling and not a claim about infinite `Int` inputs.

## Certificate integration

The certificate stores `specification_name` and `specification_digest`.
`Satisfies` is a required proof obligation. Closed contracts retain their exact
legacy JSON and digest. Quantified contracts commit to binder name/type and both
clauses through the optional serialized `parameter` field.

Quantified function certificates use the existing certificate schema and
`Satisfies` obligation. Function-value evaluation is paired with per-witness
execution validation instead of treating the function value itself as a scalar
runtime result.

## Module contracts

```scheme
(module-contract module-spec-name
  (declaration first-name (contract first-contract ...))
  (declaration second-name (contract second-contract ...))
  (body (contract body-contract ...)))
```

Module contracts are total and ordered: every source declaration has exactly
one attachment in source order, and the body has one closed contract. Arrow
declarations require finite quantified `Bool`/`Unit` contracts; non-arrow
declarations and the body require closed contracts. See
`specs/module-certificates.md` for binding, execution, digest, and erasure
rules.

## CLI

```sh
tipo certify program.scm contract.scm
tipo verify program.scm certificate.json contract.scm
tipo certify-function module.scm contract.scm
tipo verify-function module.scm certificate.json contract.scm
tipo verify-function-erasure module.scm certificate.json contract.scm
tipo certify-module module.scm module-contract.scm
tipo verify-module module.scm certificate.json module-contract.scm
tipo verify-module-erasure module.scm certificate.json module-contract.scm
tipo forge program.scm contract.scm --kind omit-drop
```

## Proof boundary

AnTT proves finite-domain quantified-contract artifact semantics:
`FiniteValueOf`/`AllFinite` completeness, `FunctionRunSafety`, and
`functionContractSemanticSafety`. It also proves restricted module-certificate
artifact semantics through `ModuleEvidence`, `CommittedModuleSafety`, and
`committedModuleArtifactSound`. The Rust parsers, evaluators, contract checkers,
certificate pipelines, and CLIs remain tested, not proved. Infinite-domain
quantification, recursion, full module execution semantics, and richer
specification languages remain deferred.
