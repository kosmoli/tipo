#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ANTT_BIN="${ANTT_BIN:-$HOME/.hermes/profiles/safo/cache/scratch/carp-antt/rattle/antt/target/release/antt}"

cd "$ROOT"

echo "[1/4] rustfmt"
cargo fmt --all -- --check

echo "[2/4] clippy"
cargo clippy --workspace --all-targets -- -D warnings

echo "[3/4] tests"
cargo test --workspace

if [[ ! -x "$ANTT_BIN" ]]; then
  echo "ANTT_BIN_NOT_FOUND=$ANTT_BIN" >&2
  exit 2
fi

echo "[4/4] AnTT theorem"
CACHE_DIR="$(mktemp -d "$ROOT/target/antt-cache.XXXXXX")"
(
  cd "$ROOT/proofs/minimal"
  ANTT_CACHE_DIR="$CACHE_DIR" "$ANTT_BIN" check --no-cache Lib.antt
)

echo "M0_VERIFY=PASS"
