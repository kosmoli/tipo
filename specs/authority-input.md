# M2.24 authoritative input and environment closure

## Purpose

M2.24 removes placeholder environment identity and hidden default authority
from the certificate pipeline. It also makes expression certification cross an
authoritative resolved-input boundary that re-runs typechecking.

Certificate schema v2 and its JSON shape remain unchanged. `Env` remains the
four-digest commitment DTO, but it no longer has a `Default` implementation.

## Authority bundle

```rust
pub struct AuthorityBundle {
    pub commitment: Env,
    pub dependency_files: Vec<FileCommitment>,
    pub semantics_files: Vec<FileCommitment>,
    pub kernel: KernelIdentity,
    pub axioms: AxiomSet,
}
```

`AuthorityBundle::resolve(root, antt_config)` computes:

- dependency commitment from exact bytes of `Cargo.lock`, root `Cargo.toml`, and
  sorted `crates/*/Cargo.toml` plus `protos/*/Cargo.toml`;
- semantics commitment from sorted `specs/*.md` bytes;
- kernel identity from the AnTT executable SHA-256, `antt --version`, report
  `kernel_build`, and optional verified `ANTT_SOURCE` commit;
- axiom commitment from sorted unique `axioms` and `axioms_reached` in
  `antt report --no-cache Lib.antt`.

The resolver requires an accepted report, zero own/module holes, clean trust,
no declared or unaccepted axioms, and matching version/report identity.
`axioms_reached` is retained for audit even when empty declarations are omitted
by the report.

All digests are domain-separated. The dependency digest is a manifest
commitment, not a reproducible-build claim. The semantics digest commits to
specification files, not to a proof that Rust implements them.

`Env::fixture()` is explicitly test-only by name and is never used by production
code or the CLI.

## Authoritative expression input

New wrappers cross the resolved boundary:

```rust
generate_certificate_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
) -> Result<Certificate, CertificateError>;

check_certificate_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<CertificateReport, CertificateError>;

verify_erasure_resolved(
    resolved: &ResolvedExpr,
    env: &Env,
    contract: &Contract,
    certificate: &Certificate,
) -> Result<ErasureReport, CertificateError>;
```

Each wrapper calls `check_resolved` and delegates to the existing typed-level
checker. Typed-level APIs remain available as low-level trusted-input helpers.
The certificate continues to commit to canonical Typed IR; M2.24 does not claim
a separate resolved-input digest or resolver/typechecker correctness.

Expression erasure wrappers now require an explicit `&Env`; they never recover
authority from the certificate being checked.

## CLI

A new `authority` command resolves and prints the bundle JSON. Every
certificate-related command resolves the bundle from the current project root
and `ANTT_BIN`/`ANTT_SOURCE`; there is no implicit default environment.

Expression certify/verify/erase use resolved wrappers. Function certification
extracts the resolved declaration value from the authoritative module. Module
certificates already rebuild from surface modules and continue to do so.

## Verification boundary

Tested: authority file hashing, report projection, kernel identity, axiom
capture, certificate/erasure environment matching, resolved-input rechecking,
and CLI wiring.

Deferred: reproducible builds, resolver/typechecker correctness, full source
elaboration, a separate resolved-input digest, semantic receipt-to-program
correspondence, and direct Rust correctness.
