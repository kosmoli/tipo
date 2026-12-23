# tipo

M0.1 prototype for the tipo language: a minimal Scheme reader, resource
semantics, reference interpreter, and AnTT soundness theorem with a failing raw
semantics.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m0_1.sh
```
