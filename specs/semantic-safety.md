# M2.4 semantic safety and proof erasure

## ProgramCorrect

`ProgramCorrect` is the evidence returned by the independent checker after it
has verified:

- certificate version, environment, specification name/digest, and obligations;
- Typed IR and canonical Ownership IR digests;
- cleanup coverage;
- execution trace replay, runtime type, and terminal resource consistency;
- closed-expression contract satisfaction.

It contains the authoritative Typed Core, Ownership IR, evaluation outcome,
validated trace, contract report, and certificate report.

## SemanticSafety

`derive_semantic_safety` projects five properties from `ProgramCorrect`:

- `trace_safe`;
- `runtime_type_safe`;
- `terminal_resources_match`;
- `specification_satisfied`;
- `effect_safe`.

`SemanticSafety::all()` is their conjunction. This projection is executable and
tested; it is not itself a proof.

## Proof erasure

`ErasedProgram` contains only computational commitments:

- Typed IR digest;
- Effect IR digest;
- Ownership IR digest;
- specification digest;
- evaluation-outcome digest.

It contains no certificate, theorem label, proof obligation, or derivation
field. `verify_erasure` requires an explicit environment commitment, checks the
certificate, erases the proof-layer evidence, re-executes the authoritative
input, recomputes every commitment, and requires trace, result, and terminal
state equality.

## CLI

```sh
tipo verify-erasure program.scm certificate.json contract.scm
```

## AnTT connection

The abstract theorem `programCorrectSemanticSafety` has the form:

```text
CoveredLower ctx e s ops v sf ctx' ->
RawRuns ops s outcome ->
SemanticSafety ops s v sf (append Nat (ownedIds ctx') (escape v))
```

`SemanticSafety` carries no-duplicate-free evidence, result liveness, and
terminal accounting. This proves the abstract connection for the minimal
expression language.

## Proof boundary

The Rust `ProgramCorrect` projection and erasure checker are tested, not
proved. M2.4 does not prove that the Rust checker implements the AnTT contract,
does not erase or verify C backend artifacts, and does not extend closed
expression contracts to quantified function specifications.
