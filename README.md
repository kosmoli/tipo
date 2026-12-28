# tipo

M2.9 prototype for the tipo language: a minimal Scheme reader, Typed Core,
explicit Ownership IR, cleanup coverage, untrusted certificate generation,
independent derivation checking, closed-expression contracts, semantic-safety
derivation, proof-erasure verification, an isolated AnTT checking facade,
AnTT receipt binding, canonical nested resource correspondence, and borrow-trace
correspondence.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_9.sh
```
