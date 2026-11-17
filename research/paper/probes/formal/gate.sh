#!/usr/bin/env bash
# Reproducible Coq gate: compiles the gate chain in a temp copy (no .vo in
# the tree), then runs the assumption audit. Stops at first failure.
# Usage: formal/gate.sh   (requires coqc 8.20.1; opam switch telos-coq)
set -uo pipefail
SRC="$(cd "$(dirname "$0")" && pwd)"
T="$(mktemp -d)"; trap 'rm -rf "$T"' EXIT
cp "$SRC"/*.v "$SRC"/audit.sh "$T"/; cd "$T"
coqc --version | head -2
for f in FiniteDispatchCore ExactCallEncoding BehaviorWorldSeed SemanticProjection MixedWorldMachineOutline FirstResults RegionRouteCore RegionMachine; do
  echo "== $f"; coqc -q "$f.v" 2>&1 | head -60; rc=${PIPESTATUS[0]}
  [ "$rc" -ne 0 ] && { echo "GATE FAIL at $f (rc=$rc)"; exit 1; }
done
echo "GATE OK: 8/8 compile"
./audit.sh
