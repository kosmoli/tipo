# tipo

M2.16 prototype for the tipo language: a minimal Scheme reader, Typed Core,
explicit Ownership IR, cleanup coverage, untrusted certificate generation,
independent derivation checking, closed-expression contracts, finite quantified
function contracts, semantic-safety derivation, proof-erasure verification,
an isolated AnTT checking facade, AnTT receipt binding, canonical nested
resource correspondence, borrow-trace correspondence, borrow-aware expression
lowering, borrow result liveness, general borrow-lowering accounting
preservation, total raw borrow execution, a typed expression machine with
proved type preservation, progress, trace safety, and closed-run loan balance,
canonical proof-carrying certificates for Rust proof-core runs, and AnTT
finite-domain quantified-contract artifact semantics.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_16.sh
```
