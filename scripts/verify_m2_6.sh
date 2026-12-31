#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANTT_BIN="${ANTT_BIN:-antt}"
ANTT_SOURCE="${ANTT_SOURCE:-}"
EXPECTED_ANTT_VERSION="antt 0.0.0 (build src-93853b9e74d029077d6ddc899b3da4c4e0f1053fcf4937c649c3d21337cc1a52."
EXPECTED_ANTT_COMMIT="3237c1496bb7566637d2bacf51c67d8c984d4e56"

cd "$ROOT"

echo "[1/6] rustfmt"
cargo fmt --all -- --check

echo "[2/6] clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/6] tests"
cargo test --workspace

if ! command -v "$ANTT_BIN" >/dev/null 2>&1; then
  echo "ANTT_BIN_NOT_FOUND=$ANTT_BIN" >&2
  echo "Set ANTT_BIN to an executable built from the pinned Rattle/AnTT commit." >&2
  exit 2
fi

echo "[4/6] AnTT identity"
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

echo "[5/6] AnTT theorems and facade"
CACHE_DIR="$(mktemp -d "$ROOT/target/antt-cache.XXXXXX")"
(
  cd "$ROOT/proofs/minimal"
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" check --no-cache Lib.antt
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt loweringWellTyped
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt coveredLowerCorrect
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt closedLoweringCorrect
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt omittedDropNoContract
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt programCorrectSemanticSafety
)
FACADE_JSON="$(ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  check-antt proofs/minimal/Lib.antt programCorrectSemanticSafety)"
printf '%s\n' "$FACADE_JSON"
python3 - "$FACADE_JSON" <<'PY'
import json
import sys

receipt = json.loads(sys.argv[1])
assert receipt["admitted"] == 2491, receipt
assert receipt["rejected"] == 0, receipt
assert receipt["holes"] == 0, receipt
assert receipt["theorem_name"] == "programCorrectSemanticSafety", receipt
assert "SemanticSafety" in receipt["theorem_type"], receipt
assert receipt["source_commit"] == "3237c1496bb7566637d2bacf51c67d8c984d4e56", receipt
print("ANTT_FACADE_RECEIPT=PASS")
PY

echo "[6/6] bound certificate and erasure"
CERT_JSON="$(mktemp "$ROOT/target/m26-certificate.XXXXXX.json")"
VERIFY_JSON="$(mktemp "$ROOT/target/m26-verify.XXXXXX.json")"
ERASE_JSON="$(mktemp "$ROOT/target/m26-erasure.XXXXXX.json")"
trap 'rm -f "$CERT_JSON" "$VERIFY_JSON" "$ERASE_JSON"' EXIT
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  certify examples/m2.6/program.scm examples/m2.6/contract.scm \
  --antt-proof proofs/minimal/Lib.antt --theorem programCorrectSemanticSafety > "$CERT_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify examples/m2.6/program.scm "$CERT_JSON" examples/m2.6/contract.scm \
  --antt-proof proofs/minimal/Lib.antt --theorem programCorrectSemanticSafety > "$VERIFY_JSON"
ANTT_BIN="$ANTT_BIN" ANTT_SOURCE="$ANTT_SOURCE" \
  cargo run -q -p tipo-reference-interpreter -- \
  verify-erasure examples/m2.6/program.scm "$CERT_JSON" examples/m2.6/contract.scm \
  --antt-proof proofs/minimal/Lib.antt --theorem programCorrectSemanticSafety > "$ERASE_JSON"
python3 - "$CERT_JSON" "$VERIFY_JSON" "$ERASE_JSON" <<'PY'
import json
import sys

cert = json.load(open(sys.argv[1]))
verify = json.load(open(sys.argv[2]))
erase = json.load(open(sys.argv[3]))
binding = cert["antt_binding"]
assert binding["typed_ir_digest"] == cert["typed_ir_digest"] == verify["typed_ir_digest"]
assert binding["ownership_ir_digest"] == cert["ownership_ir_digest"] == verify["ownership_ir_digest"]
assert binding["specification_digest"] == cert["specification_digest"]
assert binding["coverage_digest"] == cert["coverage_digest"] == verify["coverage_digest"]
assert binding["receipt"]["admitted"] == 2491
assert binding["receipt"]["rejected"] == 0
assert binding["receipt"]["holes"] == 0
assert verify["specification_satisfied"] is True
assert erase["trace_equal"] is True
assert erase["result_equal"] is True
assert erase["terminal_state_equal"] is True
assert all(erase["semantic_safety"].values())
print("ANTT_BINDING_ROUND_TRIP=PASS")
PY

echo "M2.6_VERIFY=PASS"
