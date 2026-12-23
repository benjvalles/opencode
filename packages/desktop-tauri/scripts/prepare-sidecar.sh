#!/usr/bin/env sh
# Copies the OpenCode CLI next to the Tauri shell as the `codigoabierto`
# sidecar, with the target-triple suffix Tauri expects. The original binary
# and any running server are untouched.
set -eu
cd "$(dirname "$0")/.."
triple=$(rustc -vV | sed -n 's/^host: //p')
src=${OPENCODE_BIN:-$(command -v opencode)}
mkdir -p src-tauri/binaries
cp "$src" "src-tauri/binaries/codigoabierto-server-$triple"
chmod +x "src-tauri/binaries/codigoabierto-server-$triple"
echo "sidecar: src-tauri/binaries/codigoabierto-server-$triple (from $src)"
