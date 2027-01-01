#!/usr/bin/env bash
# Build the Rust library for the web and export the Godot project to out/web/.
#
# Needs: Rust nightly with rust-src and the wasm32-unknown-emscripten target,
# emsdk (EMSDK_DIR, default ~/emsdk), LLVM for bindgen, and
# Godot 4.7 web export templates installed. See README.md, "Web build".
#
# Usage: ./build-web.sh           build and export
#        ./build-web.sh serve     ...then serve out/web on http://localhost:8060
set -euo pipefail
cd "$(dirname "$0")"

GODOT="${GODOT:-godot}"
# On Apple Silicon, an Intel bash (e.g. /usr/local/bin/bash from Intel Homebrew)
# starts the universal Godot binary as x86_64, which cannot load the arm64 Rust
# library. Force the native slice.
GODOT_RUN=("$GODOT")
if [[ "$(uname -s)" == Darwin && "$(sysctl -n hw.optional.arm64 2>/dev/null)" == 1 ]]; then
  GODOT_RUN=(arch -arm64 "$GODOT")
fi
EMSDK_DIR="${EMSDK_DIR:-$HOME/emsdk}"
[[ -f "$EMSDK_DIR/emsdk_env.sh" ]] || { echo "error: emsdk not found in $EMSDK_DIR; set EMSDK_DIR (see README.md, \"Web build\")" >&2; exit 1; }
export LIBCLANG_PATH="${LIBCLANG_PATH:-/opt/homebrew/opt/llvm/lib}"
export LLVM_PATH="${LLVM_PATH:-/opt/homebrew/opt/llvm}"
# shellcheck disable=SC1091
source "$EMSDK_DIR/emsdk_env.sh" >/dev/null 2>&1

(
  cd rust
  cargo build   # native library: the headless editor loads it during import/export
  cargo +nightly build -Zbuild-std --target wasm32-unknown-emscripten --profile web
)
cp rust/target/wasm32-unknown-emscripten/web/game.wasm godot/

rm -rf out/web && mkdir -p out/web
# Godot can abort on exit after a successful run (seen on Linux CI), so its exit
# code is not trusted here. The check after the export decides.
"${GODOT_RUN[@]}" --headless --path godot --import || echo "warning: godot --import exited with $?" >&2
# Drop cached converted scenes: if they were ever made while the Rust library
# failed to load, they silently lose exported node links and the game panics in
# the browser with "OnEditor fields not initialized".
rm -rf godot/.godot/exported
"${GODOT_RUN[@]}" --headless --path godot --export-release Web ../out/web/index.html || echo "warning: godot --export-release exited with $?" >&2
for f in index.html index.pck index.wasm index.side.wasm game.wasm; do
  [[ -s "out/web/$f" ]] || { echo "error: export incomplete, out/web/$f is missing" >&2; exit 1; }
done

if [[ "${1:-}" == serve ]]; then
  # Single-threaded build: a plain static server works, no COOP/COEP headers needed.
  cd out/web && python3 -m http.server 8060
fi
