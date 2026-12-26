# tipo

M1.3 prototype for the tipo language: a minimal Scheme reader, stable name
resolution, Resolved AST, Typed Core with ownership, top-level functions with
independent signatures, lexical resolved evaluation, cross-function resource
transfer, runtime type validation, an independent trace validator, AnTT state
invariants, reference interpreter, and the abstract resource-machine theorem.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m1_3.sh
```
