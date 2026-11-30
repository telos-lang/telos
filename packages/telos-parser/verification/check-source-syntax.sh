#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$here/../../.." && pwd)
rlib=${1:?pass an existing compatible libtelos_ast rlib path}
case "$rlib" in /*) ;; *) rlib="$PWD/$rlib";; esac
shift
bin=$(mktemp)
trap 'rm -f "$bin"' EXIT HUP INT TERM
rustc --edition=2024 "$here/check-source-syntax.rs" \
  -L "dependency=$root/target/debug/deps" --extern "telos_ast=$rlib" -o "$bin"
if [ "$#" -gt 0 ]; then
  "$bin" "$@"
else
  find "$here/../src" "$here/../tests" -type f \( -name "*.telos" -o -name ".telos" \) -exec "$bin" {} +
fi
