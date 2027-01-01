# tipo

M2.48 prototype for the tipo language: a minimal Scheme reader, Typed Core,
explicit Ownership IR, cleanup coverage, untrusted certificate generation,
independent derivation checking, closed-expression contracts, finite quantified
function contracts, total ordered module contracts and module certificates,
canonical Typed Core-to-proof-core artifacts, canonical module correspondence
proof sources, semantic-safety derivation, proof-erasure verification, an
isolated AnTT checking facade, AnTT receipt binding, canonical nested resource
correspondence, borrow-trace correspondence, borrow-aware expression lowering,
borrow result liveness, general borrow-lowering accounting preservation, total
raw borrow execution, a typed expression machine with proved type preservation,
progress, trace safety, and closed-run loan balance, canonical proof-carrying
certificates for Rust proof-core runs, AnTT finite-domain quantified-contract
artifact semantics, restricted AnTT module-certificate artifact semantics, and
machine-checked reflection for the proof-core expression checker and primitive
single-step evaluator, complete control-flow/continuation step reflection, and
a total fuel-indexed run recorder with successful-run reflection, inference
completeness/none-rejection, complete done/stuck/limit run reflection, and an
inductive proof-core failure relation with exact stuck-error reflection, a
conservative Effect IR with digest-bound certificates, authoritative
environment/input closure, a proved executable proof-core certificate checker,
and a Rust-shaped proof-core certificate format with proved AnTT reflection.
It also binds persisted AnTT receipts to exact proof-core certificate claims,
adds a parallel first-order unary-function semantics layer, proves resource
safety for successful function evaluations, proves executability for the
execution-aware function fragment, proves forward small-step reflection and
initial weak progress, proves one-step, terminal-run, and big-step output
determinism, and proves execution-aware residual typing with step/run
preservation and residual progress, proves typed reverse reflection from
execution-aware residual typing plus a terminal run, and proves static residual
typing by projection from execution-aware evidence, and proves non-cleanup
static step preservation plus execution-aware-run-to-static preservation, and
adds explicit cleanup readiness for full forward preservation of ready steps
and ready runs, and proves typed soundness of the deterministic computed step
interpreter with computed/relational run bridges. M2.39 repairs the raw
interpreter and proves unrestricted successful computed-step reflection. M2.40
adds structured raw stuck reflection. M2.41 adds a total fuel-indexed run
recorder with exact done/stuck/limit reflection and linked event records.
M2.42 proves done-run `FEval` adequacy under initial execution-aware typing.
M2.43 adds the tested Rust `proof_core` run-recorder mirror with payload-free
done/stuck/limit outcomes and exact boundary coverage. M2.44 adds a tested
structured failure classifier while preserving legacy `ProofStepError`
diagnostics byte-for-byte. M2.45 adds canonical signed integer literals to the
abstract `F*` semantics. M2.46 adds total canonical integer addition with
left-to-right evaluation and structured non-integer failures. M2.47 adds total
canonical integer subtraction with the same evaluation and failure discipline.
M2.48 adds total canonical integer multiplication with zero and one identities.

See `specs/`, `docs/adr/decisions.md`, and `docs/toolchain.md` for the frozen
contract and reproducible verification setup.

Run the full verification with:

```sh
ANTT_BIN=/path/to/antt ./scripts/verify_m2_48.sh
```
