# M2.18 canonical artifact correspondence

## Purpose

M2.18 makes canonical correspondence reachable from authoritative Typed Core
and module certificates. It adds a typed-expression bridge to the M2.14
proof-core machine and a module sidecar that emits concrete AnTT evidence for
finite function-contract witnesses and closed body runs.

This is canonical **artifact** correspondence. It does not add Lambda/Apply,
global environments, or module execution to the AnTT expression machine, and
it does not prove the Rust bridge, encoder, interpreter, or certificate
pipeline.

## Typed-expression bridge

`typed_to_proof_expr` translates a closed `TypedExpr` into `ProofExpr` using a
lexical `BindingId`-to-de-Bruijn environment:

- `Int` is supported for non-negative values only;
- `Bool`, `Unit`, `NewHandle`, scalar `Var`, general `Let`, `Begin`, `If`,
  `Move`, `Delete`, `WithBorrow`, and `Read` are supported;
- non-empty `Begin` is right-folded into binary `t-begin`; empty `Begin`
  becomes `t-unit`;
- `Let` values are translated before pushing the binder;
- `WithBorrow` pushes the synthetic borrower and shifts the owner index;
- `Lambda`, `Apply`, free globals, `Ref` types, and negative integers are
  rejected explicitly. M2.28's parallel `F*` layer models first-order unary
  Lambda/Apply separately; this bridge still does not translate it.

The bridge reuses `run_proof_core`, `encode_proof_core_run`, and the canonical
`tipoProofRunCorrect` emitter. The theorem proves the encoded run, not the
translation.

## Module correspondence sidecar

The sidecar starts from an authoritative M2.17 `ModuleCertificate` and rebuilds
`ModuleCorrect`. It never accepts a submitted typed module, call log, or
contract report.

Supported module artifacts:

- every arrow declaration has a finite `Bool`/`Unit` quantified contract;
- every contracted function body is closed and translatable to `ProofExpr`;
- non-arrow declarations are closed and translatable to `ProofExpr`;
- contract predicates are limited to `#t` and equality between a parameter or
  result and a literal/parameter;
- the module body is included as closed proof-core evidence when translatable;
- otherwise the body is committed only through the M2.17 module certificate
  digest and no body-run claim is emitted.

For each canonical witness, the sidecar emits:

```text
FunctionRun
FunctionRunSafe
ContractSemanticSafety
```

For each closed declaration and supported body, it emits
`CommittedProofCoreSafety`.

The final theorem is a canonical product of the module-certificate digest and
all accepted evidence:

```text
tipoModuleRunCorrespondenceSafety :
  List Nat ×
  ContractSemanticSafety ... ×
  CommittedProofCoreSafety ...
```

The digest is data, not a proof. The product theorem checks the supplied
concrete evidence; it does not prove universal `FunctionSatisfies`, sequential
global execution, cross-declaration calls, or module semantics.

## Canonical source and verification

Proof source is regenerated deterministically from authoritative inputs and
must match byte-for-byte before the isolated AnTT facade is invoked. The
module certificate digest, declaration order, witness order, contract shape,
and every proof term are committed by the generated source.

CLI additions:

```sh
tipo emit-typed-proof-core-proof program.scm base.antt
tipo check-typed-proof-core program.scm base.antt proof.antt
tipo emit-module-correspondence-proof module.scm module-contract.scm certificate.json base.antt
tipo check-module-correspondence module.scm module-contract.scm certificate.json base.antt proof.antt
```

Existing resource, borrow, proof-core, function, and module certificate
commands remain unchanged.

## Proof boundary

AnTT checks the concrete encoded evidence. The Rust Typed Core-to-ProofExpr
bridge, witness evidence recorder, module sidecar, byte-equality check, CLI,
and receipt wiring remain tested, not proved.

Deferred:

- Lambda/Apply and first-class function semantics in AnTT;
- global environments, cross-declaration calls, and module execution;
- negative integers and region-preserving borrow aliases;
- arbitrary contract predicates and infinite-domain satisfaction;
- raw fault totality, external effects, and backend artifacts;
- direct correctness of the Rust parser, resolver, checker, lowering,
  evaluator, or certificate pipeline.
