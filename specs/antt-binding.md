# M2.7 AnTT receipt binding

## Purpose

M2.6 binds an external AnTT receipt to the same authoritative commitments used
by the tipo certificate checker. This is a structural correspondence check: it
proves that a receipt is attached to the expected program, specification, and
IR digests. It does not prove that the AnTT theorem semantically describes the
tipo program.

## Binding

`AnttBinding` contains:

- Typed IR digest;
- Effect IR digest;
- Ownership IR digest;
- specification digest;
- coverage digest;
- expected theorem fragment (`SemanticSafety`);
- the full `AnttReceipt`.

`Certificate::antt_binding` is optional for backward compatibility. A bound
certificate cannot be accepted by the base `check_certificate` or
`verify_erasure` entry points; callers must use the AnTT-aware variants.

## Generation

`generate_certificate_with_antt`:

1. generates the canonical tipo certificate;
2. runs the isolated AnTT facade;
3. requires the printed theorem type to contain `SemanticSafety`;
4. attaches the receipt and program commitments.

## Verification

`check_program_correct_with_antt`:

1. performs all base certificate, coverage, execution, and contract checks;
2. requires a binding;
3. compares every binding digest with authoritative recomputed values;
4. checks theorem name and safety fragment;
5. re-runs the AnTT facade and requires exact receipt equality;
6. marks `ProgramCorrect::antt_binding_verified=true`.

`verify_erasure_with_antt` performs the same binding check before proof erasure
and computational re-execution.

## CLI

```sh
tipo certify program.scm contract.scm \
  --antt-proof proof.antt --theorem programCorrectSemanticSafety

tipo verify program.scm certificate.json contract.scm \
  --antt-proof proof.antt --theorem programCorrectSemanticSafety

tipo verify-erasure program.scm certificate.json contract.scm \
  --antt-proof proof.antt --theorem programCorrectSemanticSafety
```

`--antt-proof` and `--theorem` must be supplied together.

M2.7 adds canonical correspondence mode. Instead of accepting an arbitrary
proof source, the checker regenerates a concrete `CoveredLower` proof from the
authoritative Typed Core and contract, then verifies the receipt against that
exact source. See `specs/program-correspondence.md`.

## Proof boundary

The binding checker is executable and mutation-tested, not proved. Arbitrary
receipt binding remains structural. Canonical correspondence mode proves a
concrete lowering for the supported resource fragment, but the Rust encoder and
byte-equality wiring are still tested rather than proved.

M2.27 adds a separate proof-core receipt claim binding. It proves exact claim
equality and committed safety in AnTT, while the Rust envelope's digest,
normalized type, canonical source, and facade checks remain tested. It does not
make arbitrary program receipt binding semantic.
