# tipo

M2.2 prototype for the tipo language: a minimal Scheme reader, stable name
resolution, Typed Core, explicit Ownership IR, cleanup coverage, untrusted
certificate generation, independent derivation checking, and machine-checked
expression-lowering correspondence.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_2.sh
```
