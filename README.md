# tipo

M1.0 prototype for the tipo language: a minimal Scheme reader, stable name
resolution, Resolved AST, Typed Core with ownership, reference interpreter, and
the M0.2 AnTT resource theorem.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m1_0.sh
```
