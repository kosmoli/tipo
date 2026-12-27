# tipo

M2.0 prototype for the tipo language: a minimal Scheme reader, stable name
resolution, Resolved AST, Typed Core with ownership, top-level functions with
independent signatures, lexical resolved evaluation, PureDrop cleanup,
three-way trace/terminal/result validation, total abstract free-operation
semantics, and the abstract resource-machine theorems.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_0.sh
```
