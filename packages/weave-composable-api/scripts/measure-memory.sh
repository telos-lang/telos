#!/bin/sh
# Peak resident memory of one weave-composable-api benchmark target.
#
# Telos exposes no heap counter, so this wraps `archon bench` in the OS accounting
# (`/usr/bin/time -l` on macOS, `-v` on Linux) and prints peak RSS next to the benchmark's own
# `##phase`, `##bench` and `##retained` markers. Run from the repository root:
#
#   packages/weave-composable-api/scripts/measure-memory.sh memory_churn
#
# The peak covers the whole process, compilation included, so compare scenarios by running each
# bench target in its own process, or read growth from the `drift` column and `##retained` lines.
# A scenario that retains memory shows a peak that grows with `iterations`; a bounded one stays flat.
#
# Environment: ARCHON (default target/debug/archon), ARCHON_TOOLCHAIN (default .).
set -eu

bench="${1:?usage: measure-memory.sh <bench-name>}"
archon="${ARCHON:-target/debug/archon}"
toolchain="${ARCHON_TOOLCHAIN:-.}"

case "$(uname)" in
  Darwin) timer="/usr/bin/time -l"; pattern="maximum resident set size" ;;
  *)      timer="/usr/bin/time -v"; pattern="Maximum resident set size" ;;
esac

# shellcheck disable=SC2086
$timer "$archon" bench --manifest-path packages/weave-composable-api/Archon.toml --toolchain "$toolchain" --bench "$bench" 2>&1 | awk -v pattern="$pattern" '
  /^##phase/    { print; next }
  /^##bench/    { print; next }
  /^##retained/ { print; next }
  $0 ~ pattern  { print "##peak-rss\t" $0 }
'
