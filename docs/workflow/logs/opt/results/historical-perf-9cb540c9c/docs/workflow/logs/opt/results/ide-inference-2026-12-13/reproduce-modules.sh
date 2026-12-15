#!/bin/sh
# Run from the repository root with the matching telos_modules rlib as argument.
set -eu
here=$(dirname "$0")
rlib=$1
tmp=$(mktemp -d)
trap 'rm -f "$tmp/module-probe" "$tmp/math-user.telos" "$tmp/diagnostic-user.telos" "$tmp/.telos"; rmdir "$tmp"' EXIT
rustc --edition 2024 -L "dependency=$(dirname "$rlib")" --extern "telos_modules=$rlib" "$here/module_probe.rs" -o "$tmp/module-probe"
echo 'import universe.math as math' > "$tmp/math-user.telos"
echo 'from universe.diagnostic import ArgumentError' > "$tmp/diagnostic-user.telos"
touch "$tmp/.telos"
"$tmp/module-probe" "$tmp/math-user.telos"
"$tmp/module-probe" "$tmp/diagnostic-user.telos" "$tmp/.telos"
"$tmp/module-probe" packages/measure/src/exact/rational.telos packages/measure/src/exact/.telos
"$tmp/module-probe" "$(find packages/measure/src -type f -name '*.telos' | LC_ALL=C sort | paste -sd, -)"
