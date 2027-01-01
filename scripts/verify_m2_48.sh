#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANTT_BIN="${ANTT_BIN:-antt}"
ANTT_SOURCE="${ANTT_SOURCE:-}"
EXPECTED_ANTT_VERSION="antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
EXPECTED_ANTT_COMMIT="3237c1496bb7566637d2bacf51c67d8c984d4e56"

cd "$ROOT"

echo "[1/106] rustfmt"
cargo fmt --all -- --check

echo "[2/106] clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/106] tests"
cargo test --workspace

if ! command -v "$ANTT_BIN" >/dev/null 2>&1; then
  echo "ANTT_BIN_NOT_FOUND=$ANTT_BIN" >&2
  echo "Set ANTT_BIN to an executable built from the pinned Rattle/AnTT commit." >&2
  exit 2
fi

echo "[4/106] AnTT identity"
ANTT_VERSION="$($ANTT_BIN --version)"
if [[ "$ANTT_VERSION" != "$EXPECTED_ANTT_VERSION"* ]]; then
  echo "ANTT_VERSION_MISMATCH" >&2
  echo "expected: $EXPECTED_ANTT_VERSION" >&2
  echo "actual:   $ANTT_VERSION" >&2
  exit 3
fi
if [[ -n "$ANTT_SOURCE" ]]; then
  ANTT_COMMIT="$(git -C "$ANTT_SOURCE" rev-parse HEAD)"
  if [[ "$ANTT_COMMIT" != "$EXPECTED_ANTT_COMMIT" ]]; then
    echo "ANTT_COMMIT_MISMATCH" >&2
    echo "expected: $EXPECTED_ANTT_COMMIT" >&2
    echo "actual:   $ANTT_COMMIT" >&2
    exit 3
  fi
fi

echo "[5/106] AnTT theorems, facade, and correspondence shapes"
CACHE_DIR="$(mktemp -d "$ROOT/target/antt-cache.XXXXXX")"
(
  cd "$ROOT/proofs/minimal"
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" check --no-cache Lib.antt
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt loweringWellTyped
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt coveredLowerCorrect
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt closedLoweringCorrect
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt omittedDropNoContract
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt programCorrectSemanticSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt borrowLowerAccounted
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt bRawTotal
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt bSafeTraceExecutes
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt borrowLowerExecutes
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepPreservesType
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepsPreserveType
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tProgress
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepTraceSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepsTraceSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tClosedRunSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tDeleteClosedSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tBorrowClosedSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tIllTypedDelete
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tBadReadNotSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt proofCoreRunSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoDeleteProofCoreSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoBorrowProofCoreSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoIllTypedDeleteNoProofCoreSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoBadReadNoProofCoreSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt finiteComplete
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt functionRunSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt functionContractSemanticSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt boolIdentityContractSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt unitConstantContractSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt falsePostNoSatisfies
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt finiteWitnessComplete
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt moduleEvidenceSound
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt moduleDeclarationContractSafety
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt committedModuleArtifactSound
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt boolUnitModuleArtifactSafe
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt duplicateDeclIdsNotUnique
)
FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt programCorrectSemanticSafety)"
printf '%s\n' "$FACADE_JSON"
python3 - "$FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2815, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "programCorrectSemanticSafety", receipt
assert "SemanticSafety" in receipt["theorem_type"], receipt
assert receipt["source_commit"] == "3237c1496bb7566637d2bacf51c67d8c984d4e56", receipt
print("ANTT_FACADE_RECEIPT=PASS")
PY

M215_FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt tClosedRunSafe)"
printf '%s\n' "$M215_FACADE_JSON"
python3 - "$M215_FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2815, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "tClosedRunSafe", receipt
assert "BorrowTraceSafeFrom" in receipt["theorem_type"], receipt
assert "NoActiveLoans" in receipt["theorem_type"], receipt
print("M2_27_FACADE_RECEIPT=PASS")
PY

M227_CORE_FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt proofCoreRunSafe)"
printf '%s\n' "$M227_CORE_FACADE_JSON"
python3 - "$M227_CORE_FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2815, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "proofCoreRunSafe", receipt
assert "CommittedProofCoreSafety" in receipt["theorem_type"], receipt
assert "BorrowTraceSafeFrom" in receipt["theorem_type"], receipt
assert "NoActiveLoans" in receipt["theorem_type"], receipt
print("M2_27_CORE_FACADE_RECEIPT=PASS")
PY

M227_CONTRACT_FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt functionContractSemanticSafety)"
printf '%s\n' "$M227_CONTRACT_FACADE_JSON"
python3 - "$M227_CONTRACT_FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2815, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "functionContractSemanticSafety", receipt
assert "FunctionSatisfies" in receipt["theorem_type"], receipt
assert "ContractSemanticSafety" in receipt["theorem_type"], receipt
print("M2_27_CONTRACT_FACADE_RECEIPT=PASS")
PY

M227_MODULE_FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt committedModuleArtifactSound)"
printf '%s\n' "$M227_MODULE_FACADE_JSON"
python3 - "$M227_MODULE_FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2815, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "committedModuleArtifactSound", receipt
assert "CommittedModuleSafety" in receipt["theorem_type"], receipt
assert "ModuleArtifactSafety" in receipt["theorem_type"], receipt
print("M2_27_MODULE_FACADE_RECEIPT=PASS")
PY

SHAPE_DIR="$(mktemp -d "$ROOT/target/m227-shapes.XXXXXX")"
trap 'rm -rf "$SHAPE_DIR"' EXIT
printf '(unit)' > "$SHAPE_DIR/unit.scm"
printf '(new-handle)' > "$SHAPE_DIR/new.scm"
printf '(let ((h (new-handle))) (move h))' > "$SHAPE_DIR/move.scm"
printf '(let ((h (new-handle))) (delete h))' > "$SHAPE_DIR/delete.scm"
printf '(begin (new-handle) (unit))' > "$SHAPE_DIR/begin.scm"
printf '(let ((h1 (new-handle))) (let ((h2 (new-handle))) (unit)))' > "$SHAPE_DIR/nested-let.scm"
printf '(let ((h1 (new-handle))) (let ((h2 (new-handle))) (move h1)))' > "$SHAPE_DIR/nested-return.scm"
printf '(let ((h (new-handle))) (let ((h (new-handle))) (move h)))' > "$SHAPE_DIR/shadow.scm"
printf '(begin (new-handle) (let ((h (new-handle))) (move h)) (unit))' > "$SHAPE_DIR/nested-begin.scm"
printf '(let ((h (new-handle))) (begin (let ((x (new-handle))) (delete x)) (move h)))' > "$SHAPE_DIR/begin-delete.scm"
printf '(contract unit-result (require #t) (ensure (result) (= result (unit))))' > "$SHAPE_DIR/unit-contract.scm"
printf '(contract handle-result (require #t) (ensure (result) (= result result)))' > "$SHAPE_DIR/handle-contract.scm"
for shape in unit new move delete begin nested-let nested-return shadow nested-begin begin-delete; do
  contract="$SHAPE_DIR/unit-contract.scm"
  if [[ "$shape" == "new" || "$shape" == "move" || "$shape" == "nested-return" || "$shape" == "shadow" || "$shape" == "begin-delete" ]]; then
    contract="$SHAPE_DIR/handle-contract.scm"
  fi
  cargo run -q -p tipo-reference-interpreter -- \
    emit-correspondence-proof "$SHAPE_DIR/$shape.scm" "$contract" \
    proofs/minimal/Lib.antt > "$SHAPE_DIR/$shape.antt"
  receipt="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
    cargo run -q -p tipo-reference-interpreter -- \
    check-antt "$SHAPE_DIR/$shape.antt" tipoSemanticSafety)"
  python3 - "$shape" "$receipt" <<'PY'
import json
import sys

shape = sys.argv[1]
receipt = json.loads(sys.argv[2])
assert receipt["admitted"] == 2824, (shape, receipt)
assert receipt["rejected"] == 0, (shape, receipt)
assert receipt["holes"] == 0, (shape, receipt)
assert receipt["theorem_name"] == "tipoSemanticSafety", (shape, receipt)
print(f"CORRESPONDENCE_SHAPE_{shape.upper()}=PASS")
PY
done

printf '(let ((h (new-handle))) (with-borrow h b (read b)))' > "$SHAPE_DIR/borrow-simple.scm"
printf '(let ((h (new-handle))) (with-borrow h b1 (with-borrow h b2 (read b2))))' > "$SHAPE_DIR/borrow-nested.scm"
printf '(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (delete x))))' > "$SHAPE_DIR/borrow-inner-delete.scm"
for shape in borrow-simple borrow-nested borrow-inner-delete; do
  cargo run -q -p tipo-reference-interpreter -- \
    emit-borrow-correspondence-proof "$SHAPE_DIR/$shape.scm" "$SHAPE_DIR/unit-contract.scm" \
    proofs/minimal/Lib.antt > "$SHAPE_DIR/$shape.antt"
  receipt="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
    cargo run -q -p tipo-reference-interpreter -- \
    check-antt "$SHAPE_DIR/$shape.antt" tipoBorrowSemanticSafety)"
  python3 - "$shape" "$receipt" <<'PY'
import json
import sys

shape = sys.argv[1]
receipt = json.loads(sys.argv[2])
assert receipt["admitted"] == 2820, (shape, receipt)
assert receipt["rejected"] == 0, (shape, receipt)
assert receipt["holes"] == 0, (shape, receipt)
assert receipt["theorem_name"] == "tipoBorrowSemanticSafety", (shape, receipt)
print(f"BORROW_CORRESPONDENCE_SHAPE_{shape.upper()}=PASS")
PY
done

for shape in borrow-simple borrow-nested borrow-inner-delete; do
  cargo run -q -p tipo-reference-interpreter -- \
    emit-borrow-lowering-proof "$SHAPE_DIR/$shape.scm" "$SHAPE_DIR/unit-contract.scm" \
    proofs/minimal/Lib.antt > "$SHAPE_DIR/$shape-lowering.antt"
  receipt="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
    cargo run -q -p tipo-reference-interpreter -- \
    check-antt "$SHAPE_DIR/$shape-lowering.antt" tipoBorrowLowerSemanticSafety)"
  python3 - "$shape" "$receipt" <<'PY'
import json
import sys

shape = sys.argv[1]
receipt = json.loads(sys.argv[2])
assert receipt["admitted"] == 2826, (shape, receipt)
assert receipt["rejected"] == 0, (shape, receipt)
assert receipt["holes"] == 0, (shape, receipt)
assert receipt["theorem_name"] == "tipoBorrowLowerSemanticSafety", (shape, receipt)
print(f"BORROW_LOWERING_SHAPE_{shape.upper()}=PASS")
PY
done

printf '(let ((h (new-handle))) (with-borrow h b (let ((x (new-handle))) (move x))))' > "$SHAPE_DIR/borrow-handle.scm"
printf '(contract handle-result (require #t) (ensure (result) (= result result)))' > "$SHAPE_DIR/handle-contract.scm"
cargo run -q -p tipo-reference-interpreter -- \
  emit-borrow-lowering-proof "$SHAPE_DIR/borrow-handle.scm" "$SHAPE_DIR/handle-contract.scm" \
  proofs/minimal/Lib.antt > "$SHAPE_DIR/borrow-handle.antt"
receipt="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt "$SHAPE_DIR/borrow-handle.antt" tipoBorrowLowerSemanticSafety)"
python3 - "$receipt" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2826, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "tipoBorrowLowerSemanticSafety", receipt
print("BORROW_LOWERING_SHAPE_BORROW-HANDLE=PASS")
PY

echo "[6/106] canonical correspondence certificate and erasure"
CERT_JSON="$(mktemp "$ROOT/target/m227-certificate.XXXXXX.json")"
VERIFY_JSON="$(mktemp "$ROOT/target/m227-verify.XXXXXX.json")"
ERASE_JSON="$(mktemp "$ROOT/target/m227-erasure.XXXXXX.json")"
GENERATED_PROOF="$(mktemp "$ROOT/target/m227-proof.XXXXXX.antt")"
BORROW_CERT_JSON="$(mktemp "$ROOT/target/m227-borrow-certificate.XXXXXX.json")"
BORROW_VERIFY_JSON="$(mktemp "$ROOT/target/m227-borrow-verify.XXXXXX.json")"
BORROW_ERASE_JSON="$(mktemp "$ROOT/target/m227-borrow-erasure.XXXXXX.json")"
BORROW_GENERATED_PROOF="$(mktemp "$ROOT/target/m227-borrow-proof.XXXXXX.antt")"
LOWER_CERT_JSON="$(mktemp "$ROOT/target/m227-lower-certificate.XXXXXX.json")"
LOWER_VERIFY_JSON="$(mktemp "$ROOT/target/m227-lower-verify.XXXXXX.json")"
LOWER_ERASE_JSON="$(mktemp "$ROOT/target/m227-lower-erasure.XXXXXX.json")"
LOWER_GENERATED_PROOF="$(mktemp "$ROOT/target/m227-lower-proof.XXXXXX.antt")"
trap 'rm -rf "$SHAPE_DIR"; rm -f "$CERT_JSON" "$VERIFY_JSON" "$ERASE_JSON" "$GENERATED_PROOF" "$BORROW_CERT_JSON" "$BORROW_VERIFY_JSON" "$BORROW_ERASE_JSON" "$BORROW_GENERATED_PROOF" "$LOWER_CERT_JSON" "$LOWER_VERIFY_JSON" "$LOWER_ERASE_JSON" "$LOWER_GENERATED_PROOF"' EXIT
cargo run -q -p tipo-reference-interpreter -- \
  emit-correspondence-proof examples/m2.8/program.scm examples/m2.8/contract.scm \
  proofs/minimal/Lib.antt > "$GENERATED_PROOF"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  certify examples/m2.8/program.scm examples/m2.8/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoSemanticSafety > "$CERT_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify examples/m2.8/program.scm "$CERT_JSON" examples/m2.8/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoSemanticSafety > "$VERIFY_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify-erasure examples/m2.8/program.scm "$CERT_JSON" examples/m2.8/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoSemanticSafety > "$ERASE_JSON"
python3 - "$CERT_JSON" "$VERIFY_JSON" "$ERASE_JSON" "$GENERATED_PROOF" <<'PY'
import hashlib
import json
import sys

cert = json.load(open(sys.argv[1]))
verify = json.load(open(sys.argv[2]))
erase = json.load(open(sys.argv[3]))
proof = open(sys.argv[4], "rb").read()
binding = cert["antt_binding"]
assert cert["version"] == 2
assert cert["theorem"] == "DerivationCorrect/2"
assert list(binding["receipt"]["source_digest"]) == list(hashlib.sha256(proof).digest())
assert binding["typed_ir_digest"] == cert["typed_ir_digest"] == verify["typed_ir_digest"]
assert binding["effect_ir_digest"] == cert["effect_ir_digest"] == verify["effect_ir_digest"]
assert erase["erased"]["effect_ir_digest"] == cert["effect_ir_digest"]
assert binding["ownership_ir_digest"] == cert["ownership_ir_digest"] == verify["ownership_ir_digest"]
assert binding["specification_digest"] == cert["specification_digest"]
assert binding["coverage_digest"] == cert["coverage_digest"] == verify["coverage_digest"]
assert binding["receipt"]["admitted"] == 2824
assert binding["receipt"]["rejected"] == 0
assert binding["receipt"]["holes"] == 0
assert verify["specification_satisfied"] is True
assert erase["trace_equal"] is True
assert erase["result_equal"] is True
assert erase["terminal_state_equal"] is True
assert all(erase["semantic_safety"].values())
print("CANONICAL_CORRESPONDENCE_ROUND_TRIP=PASS")
PY

cargo run -q -p tipo-reference-interpreter -- \
  emit-borrow-correspondence-proof examples/m2.9/program.scm examples/m2.9/contract.scm \
  proofs/minimal/Lib.antt > "$BORROW_GENERATED_PROOF"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  certify examples/m2.9/program.scm examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowSemanticSafety > "$BORROW_CERT_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify examples/m2.9/program.scm "$BORROW_CERT_JSON" examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowSemanticSafety > "$BORROW_VERIFY_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify-erasure examples/m2.9/program.scm "$BORROW_CERT_JSON" examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowSemanticSafety > "$BORROW_ERASE_JSON"
python3 - "$BORROW_CERT_JSON" "$BORROW_VERIFY_JSON" "$BORROW_ERASE_JSON" "$BORROW_GENERATED_PROOF" <<'PY'
import hashlib
import json
import sys

cert = json.load(open(sys.argv[1]))
verify = json.load(open(sys.argv[2]))
erase = json.load(open(sys.argv[3]))
proof = open(sys.argv[4], "rb").read()
binding = cert["antt_binding"]
assert cert["version"] == 2
assert cert["theorem"] == "DerivationCorrect/2"
assert list(binding["receipt"]["source_digest"]) == list(hashlib.sha256(proof).digest())
assert binding["typed_ir_digest"] == cert["typed_ir_digest"] == verify["typed_ir_digest"]
assert binding["effect_ir_digest"] == cert["effect_ir_digest"] == verify["effect_ir_digest"]
assert erase["erased"]["effect_ir_digest"] == cert["effect_ir_digest"]
assert binding["ownership_ir_digest"] == cert["ownership_ir_digest"] == verify["ownership_ir_digest"]
assert binding["specification_digest"] == cert["specification_digest"]
assert binding["coverage_digest"] == cert["coverage_digest"] == verify["coverage_digest"]
assert binding["receipt"]["admitted"] == 2820
assert binding["receipt"]["rejected"] == 0
assert binding["receipt"]["holes"] == 0
assert verify["specification_satisfied"] is True
assert erase["trace_equal"] is True
assert erase["result_equal"] is True
assert erase["terminal_state_equal"] is True
assert all(erase["semantic_safety"].values())
print("BORROW_CORRESPONDENCE_ROUND_TRIP=PASS")
PY

cargo run -q -p tipo-reference-interpreter -- \
  emit-borrow-lowering-proof examples/m2.9/program.scm examples/m2.9/contract.scm \
  proofs/minimal/Lib.antt > "$LOWER_GENERATED_PROOF"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  certify examples/m2.9/program.scm examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowLowerSemanticSafety > "$LOWER_CERT_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify examples/m2.9/program.scm "$LOWER_CERT_JSON" examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowLowerSemanticSafety > "$LOWER_VERIFY_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify-erasure examples/m2.9/program.scm "$LOWER_CERT_JSON" examples/m2.9/contract.scm \
  --correspondence --base-proof proofs/minimal/Lib.antt \
  --theorem tipoBorrowLowerSemanticSafety > "$LOWER_ERASE_JSON"
python3 - "$LOWER_CERT_JSON" "$LOWER_VERIFY_JSON" "$LOWER_ERASE_JSON" "$LOWER_GENERATED_PROOF" <<'PY'
import hashlib
import json
import sys

cert = json.load(open(sys.argv[1]))
verify = json.load(open(sys.argv[2]))
erase = json.load(open(sys.argv[3]))
proof = open(sys.argv[4], "rb").read()
binding = cert["antt_binding"]
assert cert["version"] == 2
assert cert["theorem"] == "DerivationCorrect/2"
assert list(binding["receipt"]["source_digest"]) == list(hashlib.sha256(proof).digest())
assert binding["typed_ir_digest"] == cert["typed_ir_digest"] == verify["typed_ir_digest"]
assert binding["effect_ir_digest"] == cert["effect_ir_digest"] == verify["effect_ir_digest"]
assert erase["erased"]["effect_ir_digest"] == cert["effect_ir_digest"]
assert binding["ownership_ir_digest"] == cert["ownership_ir_digest"] == verify["ownership_ir_digest"]
assert binding["specification_digest"] == cert["specification_digest"]
assert binding["coverage_digest"] == cert["coverage_digest"] == verify["coverage_digest"]
assert binding["receipt"]["admitted"] == 2826
assert binding["receipt"]["rejected"] == 0
assert binding["receipt"]["holes"] == 0
assert verify["specification_satisfied"] is True
assert erase["trace_equal"] is True
assert erase["result_equal"] is True
assert erase["terminal_state_equal"] is True
assert all(erase["semantic_safety"].values())
print("BORROW_LOWERING_ROUND_TRIP=PASS")
PY

echo "[7/106] proof-core CLI certificate round trip"
CORE_DIR="$ROOT/target/m227-cli"
mkdir -p "$CORE_DIR"
printf '%s\n' '{"expr":{"Let":{"ty":"Handle","value":"NewHandle","body":{"Delete":0}}},"result_type":"Unit"}' > "$CORE_DIR/request.json"
cargo run -q -p tipo-reference-interpreter -- \
  emit-proof-core-proof "$CORE_DIR/request.json" proofs/minimal/Lib.antt > "$CORE_DIR/Proof.antt"
CORE_RECEIPT="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-proof-core "$CORE_DIR/request.json" "$CORE_DIR/Proof.antt" \
  proofs/minimal/Lib.antt tipoProofRunCorrect)"
printf '%s\n' "$CORE_RECEIPT"
python3 - "$CORE_RECEIPT" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2830, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "tipoProofRunCorrect", receipt
assert "TConfigHasType" in receipt["theorem_type"], receipt
assert "TSteps" in receipt["theorem_type"], receipt
assert "BorrowTraceSafeFrom" in receipt["theorem_type"], receipt
assert "NoActiveLoans" in receipt["theorem_type"], receipt
print("M2_27_PROOF_CORE_CLI=PASS")
PY

cargo run -q -p tipo-reference-interpreter -- \
  emit-proof-core-certificate "$CORE_DIR/request.json" proofs/minimal/Lib.antt > "$CORE_DIR/Certificate.antt"
CORE_CERT_RECEIPT="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-proof-core-certificate "$CORE_DIR/request.json" "$CORE_DIR/Certificate.antt" \
  proofs/minimal/Lib.antt m226CertificateCorrect)"
printf '%s\n' "$CORE_CERT_RECEIPT"
python3 - "$CORE_CERT_RECEIPT" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] > 1371, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "m226CertificateCorrect", receipt
assert "CommittedProofCoreSafety" in receipt["theorem_type"], receipt
print("M2_27_PROOF_CORE_CERTIFICATE_CLI=PASS")
PY

cargo run -q -p tipo-reference-interpreter -- \
  emit-proof-core-receipt "$CORE_DIR/request.json" proofs/minimal/Lib.antt > "$CORE_DIR/Receipt.json"
CORE_BOUND_RECEIPT="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-proof-core-receipt "$CORE_DIR/request.json" proofs/minimal/Lib.antt "$CORE_DIR/Receipt.json")"
printf '%s\n' "$CORE_BOUND_RECEIPT"
python3 - "$CORE_BOUND_RECEIPT" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] > 1371, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "m226CertificateCorrect", receipt
assert "CommittedProofCoreSafety" in receipt["theorem_type"], receipt
print("M2_27_PROOF_CORE_RECEIPT_CLI=PASS")
PY

echo "[8/106] quantified function contract CLI round trip"
CONTRACT_DIR="$ROOT/target/m227-contract-cli"
mkdir -p "$CONTRACT_DIR"
printf '%s\n' '(declare id (-> Bool Bool)) (define id (lambda (x) x)) (unit)' > "$CONTRACT_DIR/function.scm"
printf '%s\n' '(contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))' > "$CONTRACT_DIR/contract.scm"
cargo run -q -p tipo-reference-interpreter -- \
  certify-function "$CONTRACT_DIR/function.scm" "$CONTRACT_DIR/contract.scm" > "$CONTRACT_DIR/certificate.json"
cargo run -q -p tipo-reference-interpreter -- \
  verify-function "$CONTRACT_DIR/function.scm" "$CONTRACT_DIR/certificate.json" \
  "$CONTRACT_DIR/contract.scm" > "$CONTRACT_DIR/verify.json"
cargo run -q -p tipo-reference-interpreter -- \
  verify-function-erasure "$CONTRACT_DIR/function.scm" "$CONTRACT_DIR/certificate.json" \
  "$CONTRACT_DIR/contract.scm" > "$CONTRACT_DIR/erase.json"
python3 - "$CONTRACT_DIR/verify.json" "$CONTRACT_DIR/erase.json" <<'PY'
import json
import sys

verify = json.load(open(sys.argv[1]))
erase = json.load(open(sys.argv[2]))
assert verify["specification_bound"] is True
assert verify["specification_satisfied"] is True
assert erase["trace_equal"] is True
assert erase["result_equal"] is True
assert erase["terminal_state_equal"] is True
assert all(erase["semantic_safety"].values())
print("M2_27_QUANTIFIED_CONTRACT_CLI=PASS")
PY

echo "[9/106] module certificate CLI round trip"
MODULE_DIR="$ROOT/target/m227-module-cli"
mkdir -p "$MODULE_DIR"
printf '%s\n' '(declare id (-> Bool Bool)) (define id (lambda (x) x)) (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) (id #t)' > "$MODULE_DIR/module.scm"
printf '%s\n' '(module-contract bool-module (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) (body (contract body-bool (require #t) (ensure (result) (= result #t)))))' > "$MODULE_DIR/contract.scm"
cargo run -q -p tipo-reference-interpreter -- \
  certify-module "$MODULE_DIR/module.scm" "$MODULE_DIR/contract.scm" > "$MODULE_DIR/certificate.json"
cargo run -q -p tipo-reference-interpreter -- \
  verify-module "$MODULE_DIR/module.scm" "$MODULE_DIR/certificate.json" \
  "$MODULE_DIR/contract.scm" > "$MODULE_DIR/verify.json"
cargo run -q -p tipo-reference-interpreter -- \
  verify-module-erasure "$MODULE_DIR/module.scm" "$MODULE_DIR/certificate.json" \
  "$MODULE_DIR/contract.scm" > "$MODULE_DIR/erase.json"
python3 - "$MODULE_DIR/certificate.json" "$MODULE_DIR/verify.json" "$MODULE_DIR/erase.json" <<'PY'
import json
import sys

cert = json.load(open(sys.argv[1]))
verify = json.load(open(sys.argv[2]))
erase = json.load(open(sys.argv[3]))
assert cert["version"] == 2
assert cert["theorem"] == "ModuleDerivationCorrect/2"
assert cert["effect_ir_digest"] == verify["effect_ir_digest"]
assert erase["erased"]["effect_ir_digest"] == cert["effect_ir_digest"]
assert verify["specification_satisfied"] is True
assert verify["declaration_count"] == 2
assert erase["module_execution_equal"] is True
assert erase["declaration_checks_equal"] is True
assert all(erase["semantic_safety"].values())
print("M2_27_MODULE_CERTIFICATE_CLI=PASS")
PY

echo "[10/106] typed proof-core canonical artifact round trip"
FULL_DIR="$ROOT/target/m227-full-cli"
mkdir -p "$FULL_DIR"
printf '%s\n' '(let ((h (new-handle))) (with-borrow h r (read r)))' > "$FULL_DIR/program.scm"
cargo run -q -p tipo-reference-interpreter -- \
  emit-typed-proof-core-proof "$FULL_DIR/program.scm" proofs/minimal/Lib.antt > "$FULL_DIR/proof.antt"
cargo run -q -p tipo-reference-interpreter -- \
  check-typed-proof-core "$FULL_DIR/program.scm" proofs/minimal/Lib.antt "$FULL_DIR/proof.antt" > "$FULL_DIR/check.json"
FULL_TYPED_RECEIPT="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt "$FULL_DIR/proof.antt" tipoProofRunCorrect)"
python3 - "$FULL_TYPED_RECEIPT" "$FULL_DIR/check.json" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
check = json.load(open(sys.argv[2]))
assert receipt["admitted"] == 2830, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "tipoProofRunCorrect", receipt
assert check["canonical"] is True
print("M2_27_TYPED_PROOF_CORE_CLI=PASS")
PY

echo "[11/106] module correspondence canonical artifact round trip"
FULL_MODULE_DIR="$ROOT/target/m227-full-module-cli"
mkdir -p "$FULL_MODULE_DIR"
printf '%s\n' '(declare id (-> Bool Bool)) (define id (lambda (x) x)) (declare answer (-> Unit Int)) (define answer (lambda (x) 42)) (unit)' > "$FULL_MODULE_DIR/module.scm"
printf '%s\n' '(module-contract bool-module (declaration id (contract id-bool (forall (x Bool) (require #t) (ensure (result) (= result x))))) (declaration answer (contract answer-unit (forall (x Unit) (require #t) (ensure (result) (= result 42))))) (body (contract body-unit (require #t) (ensure (result) (= result (unit))))))' > "$FULL_MODULE_DIR/contract.scm"
cargo run -q -p tipo-reference-interpreter -- \
  certify-module "$FULL_MODULE_DIR/module.scm" "$FULL_MODULE_DIR/contract.scm" > "$FULL_MODULE_DIR/certificate.json"
cargo run -q -p tipo-reference-interpreter -- \
  emit-module-correspondence-proof "$FULL_MODULE_DIR/module.scm" "$FULL_MODULE_DIR/contract.scm" \
  "$FULL_MODULE_DIR/certificate.json" proofs/minimal/Lib.antt > "$FULL_MODULE_DIR/proof.antt"
cargo run -q -p tipo-reference-interpreter -- \
  check-module-correspondence "$FULL_MODULE_DIR/module.scm" "$FULL_MODULE_DIR/contract.scm" \
  "$FULL_MODULE_DIR/certificate.json" proofs/minimal/Lib.antt "$FULL_MODULE_DIR/proof.antt" > "$FULL_MODULE_DIR/check.json"
FULL_MODULE_RECEIPT="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt "$FULL_MODULE_DIR/proof.antt" tipoModuleRunCorrespondenceSafety)"
python3 - "$FULL_MODULE_RECEIPT" "$FULL_MODULE_DIR/check.json" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
check = json.load(open(sys.argv[2]))
assert receipt["admitted"] == 2841, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "tipoModuleRunCorrespondenceSafety", receipt
assert check["evidence_count"] == 4, check
assert check["body_evidence"] is True, check
print("M2_27_MODULE_CORRESPONDENCE_CLI=PASS")
PY

echo "[12/106] checker/evaluator correctness theorems and oracle"
INFER_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tInferSound 2>&1)"
STEP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepFSound 2>&1)"
PACKAGE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoProofCoreCheckerEvaluatorSound 2>&1)"
UNIT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoProofCoreUnitCorrect 2>&1)"
COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepFComplete 2>&1)"
RUN_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRunFSound 2>&1)"
RUN_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRunFCompleteRecorded 2>&1)"
RECORDED_STEPS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRecordedStepsToSteps 2>&1)"
INFER_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tInferComplete 2>&1)"
INFER_NONE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tInferNoneRejects 2>&1)"
RUN_STUCK_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRunFComputedStuck 2>&1)"
RUN_LIMIT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRunFComputedLimit 2>&1)"
RUN_ALL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tRunFComplete 2>&1)"
STUCK_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepFStuckSound 2>&1)"
STUCK_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepFStuckComplete 2>&1)"
ERROR_REFLECTION_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tipoProofCoreErrorReflection 2>&1)"
UNSUPPORTED_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepFailsUnsupported 2>&1)"
EFFECT_STEPS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tStepsEffectSafe 2>&1)"
EFFECT_CLOSED_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tClosedRunEffectSafe 2>&1)"
EFFECT_COMMITMENT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt effectCommitmentSound 2>&1)"
CERT_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tCheckCertificateSound 2>&1)"
CERT_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tCheckCertificateComplete 2>&1)"
CERT_BRIDGE_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tCheckCertificateCommittedSound 2>&1)"
CERT_BRIDGE_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt tCheckCertificateCommittedComplete 2>&1)"
R_CERT_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckCertificateSound 2>&1)"
R_CERT_ROUNDTRIP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCertificateRoundTrip 2>&1)"
R_CERT_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckCertificateCompleteCanonical 2>&1)"
R_CERT_BRIDGE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckCertificateCommittedSound 2>&1)"
R_RECEIPT_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckReceiptSound 2>&1)"
R_RECEIPT_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckReceiptComplete 2>&1)"
R_RECEIPT_BRIDGE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckReceiptCommittedSound 2>&1)"
R_RECEIPT_CANONICAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt rCheckReceiptCompleteCanonical 2>&1)"
printf '%s\n' "$INFER_TYPE" "$STEP_TYPE" "$PACKAGE_TYPE" "$UNIT_TYPE" "$COMPLETE_TYPE" "$RUN_SOUND_TYPE" "$RUN_COMPLETE_TYPE" "$RECORDED_STEPS_TYPE" "$INFER_COMPLETE_TYPE" "$INFER_NONE_TYPE" "$RUN_STUCK_TYPE" "$RUN_LIMIT_TYPE" "$RUN_ALL_TYPE" "$STUCK_SOUND_TYPE" "$STUCK_COMPLETE_TYPE" "$ERROR_REFLECTION_TYPE" "$UNSUPPORTED_TYPE" "$EFFECT_STEPS_TYPE" "$EFFECT_CLOSED_TYPE" "$EFFECT_COMMITMENT_TYPE" "$CERT_SOUND_TYPE" "$CERT_COMPLETE_TYPE" "$CERT_BRIDGE_SOUND_TYPE" "$CERT_BRIDGE_COMPLETE_TYPE" "$R_CERT_SOUND_TYPE" "$R_CERT_ROUNDTRIP_TYPE" "$R_CERT_COMPLETE_TYPE" "$R_CERT_BRIDGE_TYPE" "$R_RECEIPT_SOUND_TYPE" "$R_RECEIPT_COMPLETE_TYPE" "$R_RECEIPT_BRIDGE_TYPE" "$R_RECEIPT_CANONICAL_TYPE"
python3 - "$INFER_TYPE" "$STEP_TYPE" "$PACKAGE_TYPE" "$UNIT_TYPE" "$COMPLETE_TYPE" "$RUN_SOUND_TYPE" "$RUN_COMPLETE_TYPE" "$RECORDED_STEPS_TYPE" "$INFER_COMPLETE_TYPE" "$INFER_NONE_TYPE" "$RUN_STUCK_TYPE" "$RUN_LIMIT_TYPE" "$RUN_ALL_TYPE" "$STUCK_SOUND_TYPE" "$STUCK_COMPLETE_TYPE" "$ERROR_REFLECTION_TYPE" "$UNSUPPORTED_TYPE" "$EFFECT_STEPS_TYPE" "$EFFECT_CLOSED_TYPE" "$EFFECT_COMMITMENT_TYPE" "$CERT_SOUND_TYPE" "$CERT_COMPLETE_TYPE" "$CERT_BRIDGE_SOUND_TYPE" "$CERT_BRIDGE_COMPLETE_TYPE" "$R_CERT_SOUND_TYPE" "$R_CERT_ROUNDTRIP_TYPE" "$R_CERT_COMPLETE_TYPE" "$R_CERT_BRIDGE_TYPE" "$R_RECEIPT_SOUND_TYPE" "$R_RECEIPT_COMPLETE_TYPE" "$R_RECEIPT_BRIDGE_TYPE" "$R_RECEIPT_CANONICAL_TYPE" <<'PY'
import sys

(
    infer,
    step,
    package,
    unit,
    complete,
    run_sound,
    run_complete,
    recorded_steps,
    infer_complete,
    infer_none,
    run_stuck,
    run_limit,
    run_all,
    stuck_sound,
    stuck_complete,
    error_reflection,
    unsupported,
    effect_steps,
    effect_closed,
    effect_commitment,
    cert_sound,
    cert_complete,
    cert_bridge_sound,
    cert_bridge_complete,
    r_cert_sound,
    r_cert_roundtrip,
    r_cert_complete,
    r_cert_bridge,
    r_receipt_sound,
    r_receipt_complete,
    r_receipt_bridge,
    r_receipt_canonical,
) = sys.argv[1:]
assert "THasType ctx expr ty" in infer, infer
assert "TStep config events next" in step, step
assert "THasType ctx expr ty × TStep config events next" in package, package
assert "THasType nil t-unit tt-unit" in unit, unit
assert "TStateWellFormed" in complete and "tStepF config" in complete, complete
assert "TRunFRel" in run_sound, run_sound
assert "TComputedRecordedSteps" in run_complete and "Below" in run_complete, run_complete
assert "TSteps config (tRunEvents run) final" in recorded_steps, recorded_steps
assert "THasType ctx expr ty → Id (TOption TType) (tInfer ctx expr) (to-some ty)" in infer_complete, infer_complete
assert "THasType ctx expr ty → Id (TOption TType) (tInfer ctx expr) to-none → ⊥" in infer_none, infer_none
assert "TComputedRecordedSteps config bad run" in run_stuck and "ts-stuck error" in run_stuck, run_stuck
assert "TComputedRecordedSteps config bad run" in run_limit and "tr-limit run" in run_limit, run_limit
assert "TRunFRel fuel config result → Id TRunResult (tRunF fuel config) result" in run_all, run_all
assert "{config : TConfig} → {error : TStepError} → Id TStepResult (tStepF config) (ts-stuck error) → TStepFails config error" == stuck_sound, stuck_sound
assert "{config : TConfig} → {error : TStepError} → TStepFails config error → Id TStepResult (tStepF config) (ts-stuck error)" == stuck_complete, stuck_complete
assert "(Id TStepResult (tStepF config) (ts-stuck error) → TStepFails config error) × (TStepFails config error → Id TStepResult (tStepF config) (ts-stuck error))" in error_reflection, error_reflection
assert "{config : TConfig} → TStepFails config te-unsupported → ⊥" == unsupported, unsupported
assert "{config : TConfig} → {final : TConfig} → {events : List BEvent} → TSteps config events final → EffectSafe (effectSummaryOfConfig config) (liftEvents events)" == effect_steps, effect_steps
assert "{expr : TExpr} → {final : TConfig} → {events : List BEvent} → TSteps (tc-eval nil expr bInitial nil) events final → EffectSafe (effectSummaryOfExpr expr) (liftEvents events)" == effect_closed, effect_closed
assert "{commitment : EffectCommitment} → {expr : TExpr} → {result : TType} → {summary : EffectSummary} → {effectEvents : List EffectEvent} → CommittedEffectSafety commitment expr result summary effectEvents → EffectSafe summary effectEvents" == effect_commitment, effect_commitment
assert "{certificate : ProofCoreCertificate} → Id BBool (tCheckCertificate certificate) b-true → ProofCoreCertificateOK certificate" == cert_sound, cert_sound
assert "{certificate : ProofCoreCertificate} → ProofCoreCertificateOK certificate → Id BBool (tCheckCertificate certificate) b-true" == cert_complete, cert_complete
assert "{expr : TExpr} → {result : TType} → {events : List BEvent} → {value : TValue} → {final : BState} → {run : TRunRecord} → Id BBool (tCheckCertificate (mk-proof-core-certificate (mk-proof-core-commitment expr result events value final) run)) b-true → CommittedProofCoreSafety (mk-proof-core-commitment expr result events value final) expr result events value final" == cert_bridge_sound, cert_bridge_sound
assert "{expr : TExpr} → {result : TType} → {events : List BEvent} → {value : TValue} → {final : BState} → (certificate : CommittedProofCoreSafety (mk-proof-core-commitment expr result events value final) expr result events value final) → Id BBool (tCheckCertificate (proofCoreCertificateOfCommitted certificate)) b-true" == cert_bridge_complete, cert_bridge_complete
assert "{certificate : RProofCoreCertificate} → {antt : ProofCoreCertificate} → Id (TOption ProofCoreCertificate) (rCheckCertificate certificate) (to-some antt) → Id BBool (tCheckCertificate antt) b-true × ProofCoreCertificateOK antt" == r_cert_sound, r_cert_sound
assert "{expr : TExpr} → {result : TType} → {events : List BEvent} → {value : TValue} → {final : BState} → {run : TRunRecord} → CanonicalRun run → Id (TOption ProofCoreCertificate) (rCertificateToAnTT (rCertificateOf (mk-proof-core-certificate (mk-proof-core-commitment expr result events value final) run))) (to-some (mk-proof-core-certificate (mk-proof-core-commitment expr result events value final) run))" == r_cert_roundtrip, r_cert_roundtrip
assert "{antt : ProofCoreCertificate} → ProofCoreCertificateOK antt → Id (TOption ProofCoreCertificate) (rCheckCertificate (rCertificateOf antt)) (to-some antt)" == r_cert_complete, r_cert_complete
assert "{certificate : RProofCoreCertificate} → {expr : TExpr} → {result : TType} → {events : List BEvent} → {value : TValue} → {final : BState} → {run : TRunRecord} → Id (TOption ProofCoreCertificate) (rCheckCertificate certificate) (to-some (mk-proof-core-certificate (mk-proof-core-commitment expr result events value final) run)) → CommittedProofCoreSafety (mk-proof-core-commitment expr result events value final) expr result events value final" == r_cert_bridge, r_cert_bridge
assert "{receipt : RProofCoreReceipt} → {antt : ProofCoreCertificate} → Id (TOption ProofCoreCertificate) (rCheckReceipt receipt) (to-some antt) → RProofCoreReceiptOK receipt antt" == r_receipt_sound, r_receipt_sound
assert "{receipt : RProofCoreReceipt} → {antt : ProofCoreCertificate} → RProofCoreReceiptOK receipt antt → Id (TOption ProofCoreCertificate) (rCheckReceipt receipt) (to-some antt)" == r_receipt_complete, r_receipt_complete
assert "{receipt : RProofCoreReceipt} → {expr : TExpr} → {result : TType} → {events : List BEvent} → {value : TValue} → {final : BState} → {run : TRunRecord} → Id (TOption ProofCoreCertificate) (rCheckReceipt receipt) (to-some (mk-proof-core-certificate (mk-proof-core-commitment expr result events value final) run)) → Id ProofCoreReceiptClaim (rReceiptClaim receipt) (rCanonicalClaim receipt) × CommittedProofCoreSafety (mk-proof-core-commitment expr result events value final) expr result events value final" == r_receipt_bridge, r_receipt_bridge
assert "{certificate : RProofCoreCertificate} → {claim : ProofCoreReceiptClaim} → {antt : ProofCoreCertificate} → RProofCoreCertificateOK certificate antt → Id ProofCoreReceiptClaim claim (rCanonicalClaim (mk-r-proof-core-receipt certificate claim)) → Id (TOption ProofCoreCertificate) (rCheckReceipt (mk-r-proof-core-receipt certificate claim)) (to-some antt)" == r_receipt_canonical, r_receipt_canonical
print("M2_27_CORRECTNESS_THEOREM_TYPES=PASS")
PY
ORACLE_TEST="$(cargo test -p tipo-core --test proof_core_oracle_tests 2>&1)"
printf '%s\n' "$ORACLE_TEST"
python3 - "$ORACLE_TEST" <<'PY'
import sys

output = sys.argv[1]
assert "11 passed" in output, output
assert "0 failed" in output, output
print("M2_27_ORACLE_DIFFERENTIAL=PASS")
PY

echo "[13/106] M2.18 proof and Rust mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_18_proofs.py
python3 scripts/mutate_m2_18_rust.py

echo "[14/106] M2.19 proof and Rust mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_19_proofs.py
python3 scripts/mutate_m2_19_rust.py

echo "[15/106] M2.20 proof and Rust mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_20_proofs.py
python3 scripts/mutate_m2_20_rust.py

echo "[16/106] M2.21 proof and Rust mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_21_proofs.py
python3 scripts/mutate_m2_21_rust.py

echo "[17/106] M2.22 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_22_proofs.py

echo "[18/106] M2.23 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_23_proofs.py

echo "[19/106] M2.23 Rust mutations"
python3 scripts/mutate_m2_23_rust.py

echo "[20/106] authority bundle KAT"
AUTHORITY_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- authority)"
printf '%s\n' "$AUTHORITY_JSON"
python3 - "$AUTHORITY_JSON" "$CONTRACT_DIR/certificate.json" \
  "$MODULE_DIR/certificate.json" "$EXPECTED_ANTT_COMMIT" "$ANTT_SOURCE" <<'PY'
import json
import sys

bundle = json.loads(sys.argv[1])
function_cert = json.load(open(sys.argv[2]))
module_cert = json.load(open(sys.argv[3]))
expected_commit = sys.argv[4]
source = sys.argv[5]
assert bundle["commitment"] == function_cert["env"], bundle
assert bundle["commitment"] == module_cert["env"], bundle
assert len(bundle["dependency_files"]) == 5, bundle
assert len(bundle["semantics_files"]) >= 10, bundle
assert bundle["axioms"]["declared"] == [], bundle
assert bundle["axioms"]["reached"] == [], bundle
if source:
    assert bundle["kernel"]["source_commit"] == expected_commit, bundle
print("M2_27_AUTHORITY_BUNDLE=PASS")
PY

echo "[21/106] M2.24 Rust mutations"
python3 scripts/mutate_m2_24_rust.py

echo "[22/106] M2.25 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_25_proofs.py

echo "[23/106] M2.26 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_26_proofs.py

echo "[24/106] M2.26 Rust mutations"
python3 scripts/mutate_m2_26_rust.py

echo "[25/106] M2.27 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_27_proofs.py

echo "[26/106] M2.27 Rust mutations"
python3 scripts/mutate_m2_27_rust.py

echo "[27/106] M2.28 theorem types"
F_INFER_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fInferSound 2>&1)"
F_INFER_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fInferComplete 2>&1)"
F_EVAL_TYPE_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalTypeSound 2>&1)"
printf '%s\n' "$F_INFER_SOUND_TYPE" "$F_INFER_COMPLETE_TYPE" "$F_EVAL_TYPE_SOUND_TYPE"
python3 - "$F_INFER_SOUND_TYPE" "$F_INFER_COMPLETE_TYPE" "$F_EVAL_TYPE_SOUND_TYPE" <<'PY'
import sys

infer_sound, infer_complete, eval_type_sound = sys.argv[1:]
assert infer_sound == "{ctx : List FBinding} → {expr : FExpr} → {ty : FType} → Id (TOption FType) (fInfer ctx expr) (to-some ty) → FHasType ctx expr ty", infer_sound
assert infer_complete == "{ctx : List FBinding} → {expr : FExpr} → {ty : FType} → FHasType ctx expr ty → Id (TOption FType) (fInfer ctx expr) (to-some ty)", infer_complete
assert eval_type_sound == "{bindings : List FBinding} → {ctx : List FSlot} → {expr : FExpr} → {ty : FType} → {state : BState} → {final : BState} → {events : List BEvent} → {ctx' : List FSlot} → {value : FValue} → FHasType bindings expr ty → FCtxMatches bindings ctx → FEval bindings ctx expr state events ctx' value final → FValueHasType value ty", eval_type_sound
print("M2_28_FUNCTION_THEOREM_TYPES=PASS")
PY

echo "[28/106] M2.28 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_28_proofs.py

echo "[29/106] M2.29 theorem types"
F_EVAL_SAFE_FRAME_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalSafeFrame 2>&1)"
F_EVAL_SAFE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalSafe 2>&1)"
printf '%s\n' "$F_EVAL_SAFE_FRAME_TYPE" "$F_EVAL_SAFE_TYPE"
python3 - "$F_EVAL_SAFE_FRAME_TYPE" "$F_EVAL_SAFE_TYPE" <<'PY'
import sys

frame, safe = sys.argv[1:]
assert frame == "{bindings : List FBinding} → {ctx : List FSlot} → {outer : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → FCtxConsistent ctx state → FCtxConsistent outer state → FCtxDisjoint outer ctx → FCtxLinear ctx → FCtxLinear outer → TStateWellFormed state → Id (List Loan) state.active nil → FEval bindings ctx expr state events ctx' value final → FResourceReport state events outer ctx' value final", frame
assert safe == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {ty : FType} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → FHasType bindings expr ty → FCtxMatches bindings ctx → FCtxConsistent ctx state → FCtxLinear ctx → TStateWellFormed state → Id (List Loan) state.active nil → FEval bindings ctx expr state events ctx' value final → FResourceReport state events nil ctx' value final × FValueHasType value ty", safe
print("M2_29_FUNCTION_SAFETY_TYPES=PASS")
PY

echo "[30/106] M2.29 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_29_proofs.py

echo "[31/106] M2.30 executability theorem types"
F_EXEC_HAS_TYPE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeHasType 2>&1)"
F_EXEC_VALUE_TYPED_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeValueTyped 2>&1)"
F_EXEC_RUN_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeRun 2>&1)"
F_EXEC_EXECUTES_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeExecutes 2>&1)"
printf '%s\n' "$F_EXEC_HAS_TYPE_TYPE" "$F_EXEC_VALUE_TYPED_TYPE" "$F_EXEC_RUN_TYPE" "$F_EXEC_EXECUTES_TYPE"
python3 - "$F_EXEC_HAS_TYPE_TYPE" "$F_EXEC_VALUE_TYPED_TYPE" "$F_EXEC_RUN_TYPE" "$F_EXEC_EXECUTES_TYPE" <<'PY'
import sys

has_type, value_typed, run, executes = sys.argv[1:]
assert has_type == "{bindings : List FBinding} → {ctx : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {ctx' : List FSlot} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FHasType bindings expr ty", has_type
assert value_typed == "{bindings : List FBinding} → {ctx : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {ctx' : List FSlot} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FValueHasType value ty", value_typed
assert run == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FExecContext bindings ctx state → FExecRun bindings ctx ctx' expr state value final events", run
assert executes == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FExecContext bindings ctx state → FEval bindings ctx expr state events ctx' value final", executes
print("M2_30_FUNCTION_EXECUTABILITY_TYPES=PASS")
PY

echo "[32/106] M2.30 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_30_proofs.py

echo "[33/106] M2.31 small-step theorem types"
F_EVAL_STEPS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalSteps 2>&1)"
F_PROGRESS_OF_STEPS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fProgressOfSteps 2>&1)"
F_EXEC_PROGRESS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeProgress 2>&1)"
printf '%s\n' "$F_EVAL_STEPS_TYPE" "$F_PROGRESS_OF_STEPS_TYPE" "$F_EXEC_PROGRESS_TYPE"
python3 - "$F_EVAL_STEPS_TYPE" "$F_PROGRESS_OF_STEPS_TYPE" "$F_EXEC_PROGRESS_TYPE" <<'PY'
import sys

eval_steps, progress_of_steps, exec_progress = sys.argv[1:]
assert eval_steps == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → FEval bindings ctx expr state events ctx' value final → FSteps (fc-eval bindings ctx expr state nil) events (fc-done bindings ctx' value final nil)", eval_steps
assert progress_of_steps == "{config : FConfig} → {final : FConfig} → {events : List BEvent} → FSteps config events final → FTerminal final → FProgress config", progress_of_steps
assert exec_progress == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FExecContext bindings ctx state → FProgress (fc-eval bindings ctx expr state nil)", exec_progress
print("M2_31_FUNCTION_SMALL_STEP_TYPES=PASS")
PY

echo "[34/106] M2.31 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_31_proofs.py

echo "[35/106] M2.31 summary"
echo "M2.31_VERIFY=PASS"

echo "[36/106] M2.32 determinism theorem types"
F_STEP_F_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFComplete 2>&1)"
F_STEP_DETERMINISTIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepDeterministic 2>&1)"
F_STEPS_TERMINAL_DETERMINISTIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepsTerminalDeterministic 2>&1)"
F_EVAL_DETERMINISTIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalDeterministic 2>&1)"
printf '%s\n' "$F_STEP_F_COMPLETE_TYPE" "$F_STEP_DETERMINISTIC_TYPE" "$F_STEPS_TERMINAL_DETERMINISTIC_TYPE" "$F_EVAL_DETERMINISTIC_TYPE"
python3 - "$F_STEP_F_COMPLETE_TYPE" "$F_STEP_DETERMINISTIC_TYPE" "$F_STEPS_TERMINAL_DETERMINISTIC_TYPE" "$F_EVAL_DETERMINISTIC_TYPE" <<'PY'
import sys

step_complete, step_det, terminal_det, eval_det = sys.argv[1:]
assert step_complete == "{config : FConfig} → {events : List BEvent} → {next : FConfig} → FStep config events next → Id FStepResult (fStepF config) (fs-step events next)", step_complete
assert step_det == "{before : FConfig} → {after : FConfig} → {after' : FConfig} → {events : List BEvent} → {events' : List BEvent} → FStep before events after → FStep before events' after' → Id (List BEvent) events events' × Id FConfig after after'", step_det
assert terminal_det == "{config : FConfig} → {final : FConfig} → {final' : FConfig} → {events : List BEvent} → {events' : List BEvent} → FSteps config events final → FSteps config events' final' → FTerminal final → FTerminal final' → Id (List BEvent) events events' × Id FConfig final final'", terminal_det
assert eval_det == "{bindings : List FBinding} → {ctx : List FSlot} → {expr : FExpr} → {state : BState} → {events : List BEvent} → {events' : List BEvent} → {ctx' : List FSlot} → {ctx'' : List FSlot} → {value : FValue} → {value' : FValue} → {final : BState} → {final' : BState} → FEval bindings ctx expr state events ctx' value final → FEval bindings ctx expr state events' ctx'' value' final' → Id (List BEvent) events events' × Id (List FSlot) ctx' ctx'' × Id FValue value value' × Id BState final final'", eval_det
print("M2_32_FUNCTION_DETERMINISM_TYPES=PASS")
PY

echo "[37/106] M2.32 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_32_proofs.py

echo "[38/106] worktree whitespace"
git diff --check

echo "[39/106] historical gate summary"
echo "M2_32_HISTORICAL_GATES=PASS"

echo "[40/106] M2.32 summary"
echo "M2.32_VERIFY=PASS"

echo "[41/106] M2.33 residual typing theorem types"
F_EXEC_CONFIG_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeConfigExec 2>&1)"
F_EXEC_DONE_CONFIG_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fExecHasTypeDoneConfigExec 2>&1)"
F_STEP_PRESERVES_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepPreservesConfigExec 2>&1)"
F_STEPS_PRESERVE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepsPreserveConfigExec 2>&1)"
F_CONFIG_PROGRESS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecProgress 2>&1)"
printf '%s\n' "$F_EXEC_CONFIG_TYPE" "$F_EXEC_DONE_CONFIG_TYPE" "$F_STEP_PRESERVES_TYPE" "$F_STEPS_PRESERVE_TYPE" "$F_CONFIG_PROGRESS_TYPE"
python3 - "$F_EXEC_CONFIG_TYPE" "$F_EXEC_DONE_CONFIG_TYPE" "$F_STEP_PRESERVES_TYPE" "$F_STEPS_PRESERVE_TYPE" "$F_CONFIG_PROGRESS_TYPE" <<'PY'
import sys

exec_config, exec_done, step_preserve, steps_preserve, progress = sys.argv[1:]
assert exec_config == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FExecContext bindings ctx state → FConfigExec (fc-eval bindings ctx expr state nil) ty", exec_config
assert exec_done == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FExecHasType bindings ctx expr state events ctx' value final ty → FExecContext bindings ctx state → FConfigExec (fc-done bindings ctx' value final nil) ty", exec_done
assert step_preserve == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FConfigExec before out → FStep before events after → FConfigExec after out", step_preserve
assert steps_preserve == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FConfigExec before out → FSteps before events after → FConfigExec after out", steps_preserve
assert progress == "{config : FConfig} → {out : FType} → FConfigExec config out → FProgress config", progress
print("M2_33_FUNCTION_RESIDUAL_TYPES=PASS")
PY

echo "[42/106] M2.33 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_33_proofs.py

echo "[43/106] worktree whitespace"
git diff --check

echo "[44/106] historical gate summary"
echo "M2_33_HISTORICAL_GATES=PASS"

echo "[45/106] M2.33 summary"
echo "M2.33_VERIFY=PASS"

echo "[46/106] M2.34 reverse reflection theorem types"
F_EVAL_OUTPUT_RESPECT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fEvalOutputRespect 2>&1)"
F_CONFIG_EXEC_STEPS_EVAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecStepsEval 2>&1)"
printf '%s\n' "$F_EVAL_OUTPUT_RESPECT_TYPE" "$F_CONFIG_EXEC_STEPS_EVAL_TYPE"
python3 - "$F_EVAL_OUTPUT_RESPECT_TYPE" "$F_CONFIG_EXEC_STEPS_EVAL_TYPE" <<'PY'
import sys

respect, reverse = sys.argv[1:]
assert respect == "{bindings : List FBinding} → {inputCtx : List FSlot} → {expr : FExpr} → {state : BState} → {events : List BEvent} → {events' : List BEvent} → {firstCtx : List FSlot} → {secondCtx : List FSlot} → {value : FValue} → {value' : FValue} → {final : BState} → {final' : BState} → Id (List BEvent) events events' → Id (List FSlot) firstCtx secondCtx → Id FValue value value' → Id BState final final' → FEval bindings inputCtx expr state events firstCtx value final → FEval bindings inputCtx expr state events' secondCtx value' final'", respect
assert reverse == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FConfigExec (fc-eval bindings ctx expr state nil) ty → FSteps (fc-eval bindings ctx expr state nil) events (fc-done bindings ctx' value final nil) → FEval bindings ctx expr state events ctx' value final", reverse
print("M2_34_FUNCTION_REVERSE_TYPES=PASS")
PY

echo "[47/106] M2.34 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_34_proofs.py

echo "[48/106] M2.34 summary"
echo "M2.34_VERIFY=PASS"

echo "[49/106] M2.35 static residual theorem types"
F_KONT_STATIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fKontExecContStackHasType 2>&1)"
F_CONFIG_STATIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecHasType 2>&1)"
F_HAS_TYPE_CONFIG_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fHasTypeConfigHasType 2>&1)"
F_VALUE_DONE_CONFIG_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fValueHasTypeDoneConfigHasType 2>&1)"
printf '%s\n' "$F_KONT_STATIC_TYPE" "$F_CONFIG_STATIC_TYPE" "$F_HAS_TYPE_CONFIG_TYPE" "$F_VALUE_DONE_CONFIG_TYPE"
python3 - "$F_KONT_STATIC_TYPE" "$F_CONFIG_STATIC_TYPE" "$F_HAS_TYPE_CONFIG_TYPE" "$F_VALUE_DONE_CONFIG_TYPE" <<'PY'
import sys

kont_static, config_static, has_type_config, value_done = sys.argv[1:]
assert kont_static == "{bindings : List FBinding} → {ctx : List FSlot} → {value : FValue} → {state : BState} → {kont : List FCont} → {out : FType} → FKontExec bindings ctx value state kont out → FContStackHasType bindings ctx value kont out", kont_static
assert config_static == "{config : FConfig} → {out : FType} → FConfigExec config out → FConfigHasType config out", config_static
assert has_type_config == "{bindings : List FBinding} → {ctx : List FSlot} → {expr : FExpr} → {state : BState} → {ty : FType} → FHasType bindings expr ty → FCtxMatches bindings ctx → FConfigHasType (fc-eval bindings ctx expr state nil) ty", has_type_config
assert value_done == "{bindings : List FBinding} → {ctx : List FSlot} → {value : FValue} → {state : BState} → {ty : FType} → FValueHasType value ty → FCtxMatches bindings ctx → FConfigHasType (fc-done bindings ctx value state nil) ty", value_done
print("M2_35_FUNCTION_STATIC_RESIDUAL_TYPES=PASS")
PY

echo "[50/106] M2.35 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_35_proofs.py

echo "[51/106] worktree whitespace"
git diff --check

echo "[52/106] historical gate summary"
echo "M2_35_HISTORICAL_GATES=PASS"

echo "[53/106] M2.35 summary"
echo "M2.35_VERIFY=PASS"

echo "[54/106] M2.36 static preservation theorem types"
F_STEP_STATIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepPreservesConfigHasType 2>&1)"
F_STEPS_EXEC_STATIC_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepsPreserveConfigExecHasType 2>&1)"
F_TYPE_VALUE_STACK_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fContTypeStackHasValueStack 2>&1)"
printf '%s\n' "$F_STEP_STATIC_TYPE" "$F_STEPS_EXEC_STATIC_TYPE" "$F_TYPE_VALUE_STACK_TYPE"
python3 - "$F_STEP_STATIC_TYPE" "$F_STEPS_EXEC_STATIC_TYPE" "$F_TYPE_VALUE_STACK_TYPE" <<'PY'
import sys

step_static, steps_exec_static, type_value = sys.argv[1:]
assert step_static == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → (step : FStep before events after) → FConfigHasType before out → FStepNonCleanup before after events step → FConfigHasType after out", step_static
assert steps_exec_static == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FConfigExec before out → FSteps before events after → FConfigHasType after out", steps_exec_static
assert type_value == "{bindings : List FBinding} → {ctx : List FSlot} → {value : FValue} → {kont : List FCont} → {input : FType} → {out : FType} → FCtxMatches bindings ctx → FValueHasType value input → FContTypeStackHasType bindings kont input out → FContStackHasType bindings ctx value kont out", type_value
print("M2_36_FUNCTION_STATIC_PRESERVATION_TYPES=PASS")
PY

echo "[55/106] M2.36 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_36_proofs.py

echo "[56/106] worktree whitespace"
git diff --check

echo "[57/106] M2.36 summary"
echo "M2_36_HISTORICAL_GATES=PASS"
echo "M2.36_VERIFY=PASS"

echo "[58/106] M2.37 cleanup readiness theorem types"
F_READY_STEP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepPreservesConfigHasTypeReady 2>&1)"
F_READY_RUN_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepsPreserveConfigHasTypeReady 2>&1)"
F_EXEC_READY_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecCleanupReady 2>&1)"
printf '%s\n' "$F_READY_STEP_TYPE" "$F_READY_RUN_TYPE" "$F_EXEC_READY_TYPE"
python3 - "$F_READY_STEP_TYPE" "$F_READY_RUN_TYPE" "$F_EXEC_READY_TYPE" <<'PY'
import sys

ready_step, ready_run, exec_ready = sys.argv[1:]
assert ready_step == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FStep before events after → FConfigHasType before out → FConfigCleanupReady before out → FConfigHasType after out", ready_step
assert ready_run == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FConfigHasType before out → FStepsCleanupReady before events after out → FConfigHasType after out", ready_run
assert exec_ready == "{config : FConfig} → {out : FType} → FConfigExec config out → FConfigCleanupReady config out", exec_ready
print("M2_37_FUNCTION_CLEANUP_READINESS_TYPES=PASS")
PY

echo "[59/106] M2.37 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_37_proofs.py

echo "[60/106] worktree whitespace"
git diff --check

echo "[61/106] M2.37 summary"
echo "M2_37_HISTORICAL_GATES=PASS"
echo "M2.37_VERIFY=PASS"

echo "[62/106] M2.38 computed soundness theorem types"
F_STEP_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFSoundExec 2>&1)"
F_COMPUTED_RUN_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fComputedStepsToStepsExec 2>&1)"
F_STUCK_TERMINAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFConfigExecStuckTerminal 2>&1)"
F_COMPUTED_EVAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecComputedStepsEval 2>&1)"
printf '%s\n' "$F_STEP_SOUND_TYPE" "$F_COMPUTED_RUN_TYPE" "$F_STUCK_TERMINAL_TYPE" "$F_COMPUTED_EVAL_TYPE"
python3 - "$F_STEP_SOUND_TYPE" "$F_COMPUTED_RUN_TYPE" "$F_STUCK_TERMINAL_TYPE" "$F_COMPUTED_EVAL_TYPE" <<'PY'
import sys

step_sound, computed_run, stuck_terminal, computed_eval = sys.argv[1:]
assert step_sound == "{config : FConfig} → {events : List BEvent} → {next : FConfig} → {out : FType} → Id FStepResult (fStepF config) (fs-step events next) → FConfigExec config out → FStep config events next", step_sound
assert computed_run == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → {out : FType} → FConfigExec before out → FComputedSteps before events after → FSteps before events after", computed_run
assert stuck_terminal == "{config : FConfig} → {out : FType} → FConfigExec config out → Id FStepResult (fStepF config) fs-stuck → FTerminal config", stuck_terminal
assert computed_eval == "{bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {events : List BEvent} → {value : FValue} → {ty : FType} → FConfigExec (fc-eval bindings ctx expr state nil) ty → FComputedSteps (fc-eval bindings ctx expr state nil) events (fc-done bindings ctx' value final nil) → FEval bindings ctx expr state events ctx' value final", computed_eval
print("M2_38_FUNCTION_COMPUTED_SOUNDNESS_TYPES=PASS")
PY

echo "[63/106] M2.38 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_38_proofs.py

echo "[64/106] worktree whitespace"
git diff --check

echo "[65/106] historical gate summary"
echo "M2_38_HISTORICAL_GATES=PASS"

echo "[66/106] M2.38 summary"
echo "M2.38_VERIFY=PASS"

echo "[67/106] M2.39 raw soundness theorem types"
F_RAW_STEP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFSound 2>&1)"
F_RAW_RUN_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fComputedStepsToSteps 2>&1)"
F_TYPED_STEP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFSoundExec 2>&1)"
F_FUNCTION_SLOT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fFunctionSlotFComplete 2>&1)"
printf '%s\n' "$F_RAW_STEP_TYPE" "$F_RAW_RUN_TYPE" "$F_TYPED_STEP_TYPE" "$F_FUNCTION_SLOT_TYPE"
python3 - "$F_RAW_STEP_TYPE" "$F_RAW_RUN_TYPE" "$F_TYPED_STEP_TYPE" "$F_FUNCTION_SLOT_TYPE" <<'PY'
import sys

raw_step, raw_run, typed_step, function_slot = sys.argv[1:]
assert raw_step == "{config : FConfig} → {events : List BEvent} → {next : FConfig} → Id FStepResult (fStepF config) (fs-step events next) → FStep config events next", raw_step
assert raw_run == "{before : FConfig} → {after : FConfig} → {events : List BEvent} → FComputedSteps before events after → FSteps before events after", raw_run
assert typed_step == "{config : FConfig} → {events : List BEvent} → {next : FConfig} → {out : FType} → Id FStepResult (fStepF config) (fs-step events next) → FConfigExec config out → FStep config events next", typed_step
assert function_slot == "{arg : FType} → {res : FType} → {body : FExpr} → (baseArg : FBaseType arg) → FBaseType res → FHasType (cons (fBaseBinding baseArg) nil) body res → Id (TOption FSlot) (fFunctionSlotF arg res body) (to-some (fs-function arg res body))", function_slot
print("M2_39_FUNCTION_RAW_SOUNDNESS_TYPES=PASS")
PY

echo "[68/106] M2.39 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_39_proofs.py

echo "[69/106] worktree whitespace"
git diff --check

echo "[70/106] historical gate summary"
echo "M2_39_HISTORICAL_GATES=PASS"

echo "[71/106] M2.39 summary"
echo "M2.39_VERIFY=PASS"

echo "[72/106] M2.40 stuck reflection theorem types"
F_STUCK_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFStuckSound 2>&1)"
F_STUCK_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFStuckComplete 2>&1)"
F_FAILURE_OF_STUCK_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFFailureOfStuckOfNotTerminal 2>&1)"
F_TERMINAL_OF_STUCK_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFTerminalOfStuckOfNoFailure 2>&1)"
F_FAILURE_NOT_STEP_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepFFailureNotStep 2>&1)"
printf '%s\n' "$F_STUCK_SOUND_TYPE" "$F_STUCK_COMPLETE_TYPE" "$F_FAILURE_OF_STUCK_TYPE" "$F_TERMINAL_OF_STUCK_TYPE" "$F_FAILURE_NOT_STEP_TYPE"
python3 - "$F_STUCK_SOUND_TYPE" "$F_STUCK_COMPLETE_TYPE" "$F_FAILURE_OF_STUCK_TYPE" "$F_TERMINAL_OF_STUCK_TYPE" "$F_FAILURE_NOT_STEP_TYPE" <<'PY'
import sys

stuck_sound, stuck_complete, failure_of_stuck, terminal_of_stuck, failure_not_step = sys.argv[1:]
assert stuck_sound == "{config : FConfig} → Id FStepResult (fStepF config) fs-stuck → FStepFails config", stuck_sound
assert stuck_complete == "{config : FConfig} → FStepFails config → Id FStepResult (fStepF config) fs-stuck", stuck_complete
assert failure_of_stuck == "{config : FConfig} → Id FStepResult (fStepF config) fs-stuck → (FTerminal config → ⊥) → FStepFailure config", failure_of_stuck
assert terminal_of_stuck == "{config : FConfig} → Id FStepResult (fStepF config) fs-stuck → (FStepFailure config → ⊥) → FTerminal config", terminal_of_stuck
assert failure_not_step == "{config : FConfig} → {events : List BEvent} → {next : FConfig} → FStepFailure config → FStep config events next → ⊥", failure_not_step
print("M2_40_FUNCTION_STUCK_REFLECTION_TYPES=PASS")
PY

echo "[73/106] M2.40 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_40_proofs.py

echo "[74/106] worktree whitespace"
git diff --check

echo "[75/106] historical gate summary"
echo "M2_40_HISTORICAL_GATES=PASS"

echo "[76/106] M2.40 report anchors"
test -f docs/m2.40-report.md

echo "[77/106] M2.40 summary"
echo "M2.40_VERIFY=PASS"

echo "[78/106] M2.41 run recorder theorem types"
F_RUN_SOUND_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFSound 2>&1)"
F_RUN_DONE_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFCompleteRecorded 2>&1)"
F_RUN_STUCK_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFComputedStuck 2>&1)"
F_RUN_LIMIT_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFComputedLimit 2>&1)"
F_RUN_COMPLETE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFComplete 2>&1)"
F_RUN_DONE_STEPS_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fRunFDoneSteps 2>&1)"
printf '%s\n' "$F_RUN_SOUND_TYPE" "$F_RUN_DONE_COMPLETE_TYPE" "$F_RUN_STUCK_COMPLETE_TYPE" "$F_RUN_LIMIT_COMPLETE_TYPE" "$F_RUN_COMPLETE_TYPE" "$F_RUN_DONE_STEPS_TYPE"
python3 - "$F_RUN_SOUND_TYPE" "$F_RUN_DONE_COMPLETE_TYPE" "$F_RUN_STUCK_COMPLETE_TYPE" "$F_RUN_LIMIT_COMPLETE_TYPE" "$F_RUN_COMPLETE_TYPE" "$F_RUN_DONE_STEPS_TYPE" <<'PY'
import sys

sound, done, stuck, limit, complete, done_steps = sys.argv[1:]
assert sound == "{fuel : Nat} → {config : FConfig} → {result : FRunResult} → Id FRunResult (fRunF fuel config) result → FRunFRel fuel config result", sound
assert done == "{fuel : Nat} → {config : FConfig} → {final : FConfig} → {run : FRunRecord} → FComputedRecordedSteps config final run → FTerminal final → Below (fRunCount run) fuel → Id FRunResult (fRunF fuel config) (fr-done run)", done
assert stuck == "{fuel : Nat} → {config : FConfig} → {bad : FConfig} → {run : FRunRecord} → FComputedRecordedSteps config bad run → Below (fRunCount run) fuel → (FTerminal bad → ⊥) → FStepFails bad → Id FRunResult (fRunF fuel config) (fr-stuck run)", stuck
assert limit == "{fuel : Nat} → {config : FConfig} → {final : FConfig} → {run : FRunRecord} → FComputedRecordedSteps config final run → Id Nat (fRunCount run) fuel → Id FRunResult (fRunF fuel config) (fr-limit run)", limit
assert complete == "{fuel : Nat} → {config : FConfig} → {result : FRunResult} → FRunFRel fuel config result → Id FRunResult (fRunF fuel config) result", complete
assert done_steps == "{fuel : Nat} → {config : FConfig} → {run : FRunRecord} → Id FRunResult (fRunF fuel config) (fr-done run) → FSteps config (fRunEvents run) (fRunCurrent run)", done_steps
print("M2_41_FUNCTION_RUN_RECORDER_TYPES=PASS")
PY

echo "[79/106] M2.41 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_41_proofs.py

echo "[80/106] worktree whitespace"
git diff --check

echo "[81/106] historical gate summary"
echo "M2_41_HISTORICAL_GATES=PASS"

echo "[82/106] M2.41 report anchors"
test -f docs/m2.41-report.md

echo "[83/106] M2.41 fuel boundary anchors"
grep -q 'm241If1023Limit' proofs/minimal/Lib.antt
grep -q 'm241If1024Done' proofs/minimal/Lib.antt

echo "[84/106] M2.41 summary"
echo "M2.41_VERIFY=PASS"

echo "[85/106] M2.42 run adequacy theorem types"
F_STEPS_END_RESPECT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fStepsEndRespect 2>&1)"
F_RUN_DONE_EVAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecRunFDoneEval 2>&1)"
F_RUN_DONE_REL_EVAL_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fConfigExecRunFDoneRelEval 2>&1)"
printf '%s\n' "$F_STEPS_END_RESPECT_TYPE" "$F_RUN_DONE_EVAL_TYPE" "$F_RUN_DONE_REL_EVAL_TYPE"
python3 - "$F_STEPS_END_RESPECT_TYPE" "$F_RUN_DONE_EVAL_TYPE" "$F_RUN_DONE_REL_EVAL_TYPE" <<'PY'
import sys

respect, done, rel = sys.argv[1:]
assert respect == "{config : FConfig} → {events : List BEvent} → {first : FConfig} → {second : FConfig} → Id FConfig first second → FSteps config events first → FSteps config events second", respect
assert done == "{fuel : Nat} → {bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {value : FValue} → {run : FRunRecord} → {ty : FType} → FConfigExec (fc-eval bindings ctx expr state nil) ty → Id FRunResult (fRunF fuel (fc-eval bindings ctx expr state nil)) (fr-done run) → Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) → FEval bindings ctx expr state (fRunEvents run) ctx' value final", done
assert rel == "{fuel : Nat} → {bindings : List FBinding} → {ctx : List FSlot} → {ctx' : List FSlot} → {expr : FExpr} → {state : BState} → {final : BState} → {value : FValue} → {run : FRunRecord} → {ty : FType} → FConfigExec (fc-eval bindings ctx expr state nil) ty → FRunFRel fuel (fc-eval bindings ctx expr state nil) (fr-done run) → Id FConfig (fRunCurrent run) (fc-done bindings ctx' value final nil) → FEval bindings ctx expr state (fRunEvents run) ctx' value final", rel
print("M2_42_FUNCTION_RUN_ADEQUACY_TYPES=PASS")
PY

echo "[86/106] M2.42 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_42_proofs.py

echo "[87/106] worktree whitespace and M2.42 anchors"
git diff --check
test -f docs/m2.42-report.md
grep -q 'm242UnitDoneEval' proofs/minimal/Lib.antt
grep -q 'm242LetDropDoneEval' proofs/minimal/Lib.antt
grep -q 'm242IllTypedBodyRawDoneNoConfigExec' proofs/minimal/Lib.antt
echo "M2_42_HISTORICAL_GATES=PASS"

echo "[88/106] M2.42 summary"
echo "M2.42_VERIFY=PASS"

echo "[89/106] M2.43 Rust run recorder tests"
cargo test -p tipo-core --test proof_core_run_recorder_tests

echo "[90/106] M2.43 Rust recorder mutations"
python3 scripts/mutate_m2_43_rust.py

echo "[91/106] M2.43 summary"
test -f docs/m2.43-report.md
echo "M2.43_VERIFY=PASS"

echo "[92/106] M2.44 Rust structured failure tests"
cargo test -p tipo-core --test proof_core_function_failure_tests

echo "[93/106] M2.44 Rust failure mutations"
python3 scripts/mutate_m2_44_rust.py

echo "[94/106] M2.44 summary"
test -f docs/m2.44-report.md
echo "M2.44_VERIFY=PASS"

echo "[95/106] M2.45 signed integer theorem types"
F_INT_EQ_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fIntEqBTrueId 2>&1)"
F_NEG_DONE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt m245NegDoneEval 2>&1)"
printf '%s\n' "$F_INT_EQ_TYPE" "$F_NEG_DONE_TYPE"
python3 - "$F_INT_EQ_TYPE" "$F_NEG_DONE_TYPE" <<'PY'
import sys

eq = " ".join(sys.argv[1].split())
done = " ".join(sys.argv[2].split())
assert eq == "{first : FInt} → {second : FInt} → Id BBool (fIntEqB first second) b-true → Id FInt first second", eq
assert done == "FEval nil nil m245NegExpr bInitial (fRunEvents m245NegRecord) nil (fv-int m245NegOne) bInitial", done
print("M2_45_SIGNED_INTEGER_TYPES=PASS")
PY

echo "[96/106] M2.45 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_45_proofs.py

echo "[97/106] M2.45 summary"
test -f docs/m2.45-report.md
grep -q 'm245NegTwoDone' proofs/minimal/Lib.antt
grep -q 'm245StuckFourStuck' proofs/minimal/Lib.antt
grep -q 'm245LargeNegEval' proofs/minimal/Lib.antt
echo "M2.45_VERIFY=PASS"

echo "[98/106] M2.46 integer addition theorem types"
F_INT_ADD_COMM_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fIntAddComm 2>&1)"
F_ADD_DONE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt m246AddDoneEval 2>&1)"
printf '%s\n' "$F_INT_ADD_COMM_TYPE" "$F_ADD_DONE_TYPE"
python3 - "$F_INT_ADD_COMM_TYPE" "$F_ADD_DONE_TYPE" <<'PY'
import sys

comm = " ".join(sys.argv[1].split())
done = " ".join(sys.argv[2].split())
assert comm == "{first : FInt} → {second : FInt} → Id FInt (fIntAdd first second) (fIntAdd second first)", comm
assert done == "FEval nil nil m246AddExpr bInitial (fRunEvents m246AddRecord) nil (fv-int (fi-pos (suc zero))) bInitial", done
print("M2_46_INTEGER_ADDITION_TYPES=PASS")
PY

echo "[99/106] M2.46 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_46_proofs.py

echo "[100/106] M2.46 summary"
test -f docs/m2.46-report.md
grep -q 'm246AddSixDone' proofs/minimal/Lib.antt
grep -q 'm246BadLeftBoolStuck' proofs/minimal/Lib.antt
grep -q 'm246EffectfulAddEval' proofs/minimal/Lib.antt
echo "M2.46_VERIFY=PASS"

echo "[101/106] M2.47 integer subtraction theorem types"
F_INT_SUB_SELF_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fIntSubSelf 2>&1)"
F_SUB_DONE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt m247SubDoneEval 2>&1)"
printf '%s\n' "$F_INT_SUB_SELF_TYPE" "$F_SUB_DONE_TYPE"
python3 - "$F_INT_SUB_SELF_TYPE" "$F_SUB_DONE_TYPE" <<'PY'
import sys

self_type = " ".join(sys.argv[1].split())
done = " ".join(sys.argv[2].split())
assert self_type == "{value : FInt} → Id FInt (fIntSub value value) (fi-pos zero)", self_type
assert done == "FEval nil nil m247SubExpr bInitial (fRunEvents m247SubRecord) nil (fv-int (fi-pos (suc (suc zero)))) bInitial", done
print("M2_47_INTEGER_SUBTRACTION_TYPES=PASS")
PY

echo "[102/106] M2.47 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_47_proofs.py

echo "[103/106] M2.47 summary"
test -f docs/m2.47-report.md
grep -q 'm247SubSixDone' proofs/minimal/Lib.antt
grep -q 'm247BadLeftBoolStuck' proofs/minimal/Lib.antt
grep -q 'm247EffectfulSubEval' proofs/minimal/Lib.antt
echo "M2.47_VERIFY=PASS"

echo "[104/106] M2.48 integer multiplication theorem types"
F_INT_MUL_ONE_RIGHT_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt fIntMulOneRight 2>&1)"
F_MUL_DONE_TYPE="$(cd "$ROOT/proofs/minimal" && ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt m248MulDoneEval 2>&1)"
printf '%s\n' "$F_INT_MUL_ONE_RIGHT_TYPE" "$F_MUL_DONE_TYPE"
python3 - "$F_INT_MUL_ONE_RIGHT_TYPE" "$F_MUL_DONE_TYPE" <<'PY'
import sys

one_right = " ".join(sys.argv[1].split())
done = " ".join(sys.argv[2].split())
assert one_right == "{value : FInt} → Id FInt (fIntMul value (fi-pos (suc zero))) value", one_right
assert done == "FEval nil nil m248MulExpr bInitial (fRunEvents m248MulRecord) nil (fv-int (fi-pos (suc (suc (suc (suc (suc (suc zero)))))))) bInitial", done
print("M2_48_INTEGER_MULTIPLICATION_TYPES=PASS")
PY

echo "[105/106] M2.48 proof mutations"
ANTT_BIN="$ANTT_BIN" python3 scripts/mutate_m2_48_proofs.py

echo "[106/106] M2.48 summary"
test -f docs/m2.48-report.md
grep -q 'm248MulSixDone' proofs/minimal/Lib.antt
grep -q 'm248BadLeftBoolStuck' proofs/minimal/Lib.antt
grep -q 'm248EffectfulMulEval' proofs/minimal/Lib.antt
echo "M2.48_VERIFY=PASS"
