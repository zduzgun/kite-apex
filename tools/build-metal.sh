#!/bin/bash
# Build only local/private copies. Passing no KITE_EMBEDDED_DATA_DIR keeps model files external.
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ "$(uname -s)" != Darwin || "$(uname -m)" != arm64 ]]; then
  echo "Use a native arm64 macOS shell." >&2
  exit 2
fi
export MACOSX_DEPLOYMENT_TARGET=13.2
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/Library/Caches/kite-metal/build}"
dest="${1:?Specify a new directory for the test package}"
features="benchmark-controls,native-h-relax,metal-cnn"
if [[ -n "${KITE_EMBEDDED_DATA_DIR:-}" ]]; then
  export KITE_EMBEDDED_DATA_DIR="$(cd "$KITE_EMBEDDED_DATA_DIR" && pwd -P)"
  features="$features,standalone-cpu"
fi
if [[ -e "$dest" ]]; then echo "Use an unused destination" >&2; exit 1; fi
cargo build --release --locked --features "$features"
mkdir -p "$dest"
cp "$CARGO_TARGET_DIR/release/kite3" "$dest/kite"
if [[ -n "${KITE2_SOURCE:-}" ]]; then
  : "${KITE2_Q8:?Supply the unified Q8 weights for the external KITE2 launcher}"
  expected=917ac5ca22de1bd6b760e0d31a71b10b14eeb4ebf26d18a0776806dc49775c96
  actual="$(shasum -a 256 "$KITE2_Q8" | cut -d ' ' -f 1)"
  [[ "$actual" == "$expected" ]] || { echo "Unexpected KITE2 Q8 model" >&2; exit 1; }
  cargo build --manifest-path "$KITE2_SOURCE/Cargo.toml" --release --locked -p kite-apex-plus-aff
  cp "$CARGO_TARGET_DIR/release/kite-apex-plus-aff" "$dest/kite2-metal"
  cp "$KITE2_Q8" "$dest/boltz2_unified_q8_g32.kaff"
fi
if [[ -n "${KITE_EMBEDDED_DATA_DIR:-}" ]]; then
  env -u KITE_MMFF94_DATA -u KITE_CNN_MODEL_DIR "$dest/kite" doctor --device metal
else
  echo "Configure KITE_CNN_MODEL_DIR and KITE_MMFF94_DATA before use."
fi
