#!/usr/bin/env bash
# Build the working application, or explicitly execute the native-transform witness.
set -euo pipefail
cd "$(dirname "$0")"
root="$(cd ../../../../../.. && pwd)"
compiler="${TELOS_COMPILER:-$root/target/debug/telos}"
universe="${TELOS_UNIVERSE:-$root/artifacts/universe.telosc}"
mkdir -p build
source_root=src
output=build/aegis.telosc
state=build/state
case "${1:-main}" in
  main) ;;
  native|native-arguments)
    temp="$(mktemp -d)"
    trap 'rm -rf "$temp"' EXIT
    cp -R src "$temp/src"
    cp "fixtures/app-${1}.telos" "$temp/src/main.telos"
    source_root="$temp/src"
    output="build/aegis-${1}.telosc"
    state="$temp/state"
    ;;
  *)
    echo "usage: bash run.sh [main|native|native-arguments]" >&2
    exit 2
    ;;
esac
"$compiler" check --package-root "$source_root" --name aegis --version 0.1.0 --entry main --universe "$universe"
"$compiler" compile --package-root "$source_root" --name aegis --version 0.1.0 --entry main --universe "$universe" --output "$output" --state "$state"
"$compiler" run --universe "$universe" "$output"
