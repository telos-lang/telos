#!/bin/sh
# Run from the checkout with an empty output directory.
set -eu
here=$(dirname "$0")
bins=$1
output=$2
mkdir -p "$output"
for arm in baseline candidate; do
    shasum -a 256 "$bins/$arm" > "$output/$arm.sha256"
done
for fixture in leaf siblings rational semver; do
    for pair in baseline-1 candidate-1 candidate-2 baseline-2; do
        python3 "$here/hints.py" "$bins/${pair%-*}" "$fixture" "$output/$fixture-$pair.json" --rounds 16
    done
    python3 "$here/review.py" "$output" "$fixture" > "$output/$fixture.txt"
done
