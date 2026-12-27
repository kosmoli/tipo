# tipo

M2.1 prototype for the tipo language: a minimal Scheme reader, stable name
resolution, Resolved AST, Typed Core, explicit Ownership IR with cleanup plans,
coverage checking, total abstract free-operation semantics, and machine-checked
expression-lowering correspondence.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_1.sh
```
