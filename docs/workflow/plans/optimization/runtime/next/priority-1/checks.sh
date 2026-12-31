#!/bin/sh
set -eu
Q=$(dirname "$0")
for kind in full test parity; do
    python3 -B "$Q/run.py" "$kind-$1" "$kind" --arm "$1"
done
