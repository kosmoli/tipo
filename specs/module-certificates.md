# M2.17 module certificates

## Purpose

M2.17 attaches contracts to an entire module and issues a separate module
certificate. The certificate commits to the authoritative surface module, the
freshly typed named module, canonical Ownership IR, module coverage, the
complete module contract, and the full module execution outcome.

The module contract is total and ordered: every source declaration has exactly
one contract in source order, and the module body has exactly one closed
contract. Untargeted declarations are not allowed in v1.

## Surface syntax

```scheme
(module-contract module-spec-name
  (declaration first-name
    (contract first-contract ...))
  (declaration second-name
    (contract second-contract ...))
  (body
    (contract body-contract ...)))
```

Each embedded contract uses the unchanged M2.16 grammar. Declaration targets
must match the module's top-level declaration names and order exactly. Lambda
parameters and `let` locals are not valid targets.

Attachment rules:

- exactly one `declaration` attachment per source declaration;
- exactly one `body` attachment;
- no duplicate declaration targets;
- arrow declarations require a finite quantified `Bool`/`Unit` unary contract;
- non-arrow declarations require a closed contract;
- the body contract is closed;
- at least one source declaration is required.

The source `Module` remains unchanged; the contract file is external and cannot
be selected or weakened by the certificate.

## Binding and execution

Every generate, verify, and erase operation starts from the authoritative
surface `Module`, calls `check_module` again, and rebinds each ordered target to
the fresh `TypedModuleDecl.binder`. No submitted `BindingId`, typed module,
Ownership IR, call log, or contract report is trusted.

For declaration `i`, the checker executes exactly declarations `0..=i` and
returns declaration `i` as the body of that prefix module. This preserves the
lexical global environment and excludes later declarations. Finite witness
calls clone only that prefix's global values; frames, resource IDs, loan IDs,
ownership, loans, and moved bindings start fresh.

The full module is executed once for body-contract checking and for the
certificate's computational digest. Every declaration outcome, finite witness
call, and the full module outcome is independently trace-replayed, runtime-type
checked, and checked for three-way terminal resource consistency.

## Digests

Existing `Contract` serialization and `specification_digest` remain
byte-compatible. New domain-separated digests are used for module artifacts:

- `module_specification_digest`: ordered module contract name, declaration
  target names, embedded contract digests, and body contract digest;
- `named_typed_module_digest`: source declaration name, fresh binder, type, and
  typed value in source order, plus the typed body;
- `effect_ir_digest`: conservative union of declaration and body effect
  summaries;
- `ownership_module_digest`: canonical `OwnedProgram`;
- `coverage_digest`: existing module coverage report digest;
- `computational_digest`: existing canonical full-module outcome digest.

Source declaration order is semantic. Changing whitespace or comments does not
change the module specification digest; reordering declaration attachments does.
Renaming or reordering source declarations changes the named typed module
digest.

## Module certificate

`ModuleCertificate` is separate from the expression `Certificate`:

```text
version
specification_name
specification_digest
typed_ir_digest
effect_ir_digest
ownership_ir_digest
coverage_digest
computational_digest
env
obligations
theorem
```

The obligation set is the existing required set, including `Satisfies`. M2.23
moves the module certificate to version 2 and the theorem label to
`ModuleDerivationCorrect/2`. The checker regenerates every commitment from
source and the external module contract, compares all fields, and only then
returns `ModuleCorrect`.

Erasure retains only module, specification, Effect IR, Ownership IR, coverage,
and computational digests. It repeats the complete pipeline with fresh binding
and requires identical digests, body trace/result/terminal state, and
declaration contract outcomes.

## CLI

```sh
tipo certify-module module.scm module-contract.scm
tipo verify-module module.scm certificate.json module-contract.scm
tipo verify-module-erasure module.scm certificate.json module-contract.scm
```

Existing expression and one-declaration function certificate commands remain
unchanged.

## AnTT artifact boundary

AnTT adds a restricted module artifact layer:

- ordered `ModuleDeclaration` records with unique IDs;
- `ModuleCommitment` binding the declaration list, contract list, and a
  proof-core body commitment;
- aligned `ModuleContracts` and `ModuleEvidence`;
- finite-domain evidence plus `FunctionSatisfies` for each declaration;
- `CommittedModuleSafety` equality-binding the commitment and carrying body-run
  and body-contract evidence;
- `ModuleArtifactSafety` and `committedModuleArtifactSound`.

This proves the restricted artifact relation, not module execution, sequential
global environments, cross-declaration calls, source elaboration, digest
correctness, or the Rust module certificate pipeline. Those remain tested.

## Non-goals

- selective or partial declaration coverage;
- closed contracts on arrow declarations;
- quantified body contracts;
- recursive functions, closures, effects, and top-level affine resources;
- AnTT receipt binding for module certificates;
- full module execution semantics or direct Rust correctness.
