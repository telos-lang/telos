#!/bin/sh
# Peak resident memory for one attribute-registered weave benchmark filter.
#
# Telos exposes no heap counter, so this wraps `archon bench` in OS accounting
# (`/usr/bin/time -l` on macOS, `-v` on Linux). Archon owns the benchmark
# warmup/measurement protocol and renders `BENCH ... ns/iter` records.
#
# Run from the repository root, filtering by module or callable identity:
#
#   packages/weave-composable-api/scripts/measure-memory.sh bench_memory_churn
#   packages/weave-composable-api/scripts/measure-memory.sh proxyChurn
#
# Peak RSS covers compilation plus execution, so compare equivalent filters on
# the same toolchain/artifact state rather than treating one run as heap usage.
#
# Environment: ARCHON (default target/debug/archon), ARCHON_TOOLCHAIN (default .).
set -eu

bench="${1:?usage: measure-memory.sh <bench-filter>}"
archon="${ARCHON:-target/debug/archon}"
toolchain="${ARCHON_TOOLCHAIN:-.}"

case "$(uname)" in
  Darwin) timer="/usr/bin/time -l"; pattern="maximum resident set size" ;;
  *)      timer="/usr/bin/time -v"; pattern="Maximum resident set size" ;;
esac

# shellcheck disable=SC2086
$timer "$archon" bench --manifest-path packages/weave-composable-api/Archon.toml \
  --toolchain "$toolchain" --tests --filter "$bench" 2>&1 | awk -v pattern="$pattern" '
  /^  BENCH /   { print; next }
  $0 ~ pattern  { print "##peak-rss\t" $0 }
'
