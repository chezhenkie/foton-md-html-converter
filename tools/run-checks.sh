#!/usr/bin/env bash
set -o pipefail
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO/src" || exit 9
if [ -f "$HOME/.cargo/env" ]; then source "$HOME/.cargo/env"; fi
cargo fmt --check || { echo "FMT_EXIT=1"; exit 1; }
echo "fmt ok"
cargo test 2>&1 | tail -n 8
echo "TEST_EXIT=${PIPESTATUS[0]}"
cargo clippy --all-targets -- -D warnings 2>&1 | tail -n 4
echo "CLIPPY_EXIT=${PIPESTATUS[0]}"
cargo build 2>&1 | tail -n 3
echo "BUILD_EXIT=${PIPESTATUS[0]}"
mkdir -p "$REPO/tools/out"
printf '# Shell\n\nBody.\n' > "$REPO/tools/out/shell.md"
./target/debug/foton-md-html-converter-x64 --target "$REPO/tools/out/shell.md"
