#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANTT_BIN="${ANTT_BIN:-antt}"

cd "$ROOT"

echo "[1/5] rustfmt"
cargo fmt --all -- --check

echo "[2/5] clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/5] tests"
cargo test --workspace

if ! command -v "$ANTT_BIN" >/dev/null 2>&1; then
  echo "ANTT_BIN_NOT_FOUND=$ANTT_BIN" >&2
  echo "Set ANTT_BIN to an executable built from the pinned Rattle/AnTT commit." >&2
  exit 2
fi

echo "[4/5] AnTT theorem"
CACHE_DIR="$(mktemp -d "$ROOT/target/antt-cache.XXXXXX")"
(
  cd "$ROOT/proofs/minimal"
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" check --no-cache Lib.antt
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" type --no-cache Lib.antt well_typed_raw_sound
)

echo "[5/5] M0.1 verification"
echo "M0.1_VERIFY=PASS"
