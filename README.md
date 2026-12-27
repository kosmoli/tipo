# tipo

M2.4 prototype for the tipo language: a minimal Scheme reader, Typed Core,
explicit Ownership IR, cleanup coverage, untrusted certificate generation,
independent derivation checking, closed-expression contracts, semantic-safety
derivation, and proof-erasure verification.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_4.sh
```
