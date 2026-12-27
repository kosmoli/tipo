# M2.3 closed-expression contracts

## Syntax

```scheme
(contract name
  (require boolean-expression)
  (ensure (result) boolean-expression))
```

M2.3 supports closed expressions only. `require` runs in an empty environment;
`ensure` may reference `result`. Function-parameter contracts are deferred.

Contract expressions support integer/boolean/unit literals, `result`,
equality, integer ordering, `not`, `and`, and `or`. Unknown operators, wrong
arity, unbound variables, and `result` in `require` are rejected.

## Satisfaction

`check_contract` performs:

1. contract validation;
2. `require` evaluation, which must produce `#t`;
3. authoritative Typed Core evaluation;
4. `ensure` evaluation with `result`, which must produce `#t`.

This is executable satisfaction for a closed expression, not a universal proof
over function inputs.

## Certificate integration

The certificate stores `specification_name` and `specification_digest`.
`Satisfies` is a required proof obligation. The checker recomputes the digest
from the external contract, verifies name and digest equality, and evaluates
the contract after derivation and execution checks.

A successful M2.3 report sets `specification_satisfied=true`.

## CLI

```sh
tipo certify program.scm contract.scm
tipo verify program.scm certificate.json contract.scm
tipo forge program.scm contract.scm --kind omit-drop
```

## Proof boundary

Contract parsing and satisfaction are executable and mutation-tested, not
proved in AnTT. The checker does not yet support quantified function contracts,
module-level contract attachment, or specification languages beyond the closed
expression fragment.
