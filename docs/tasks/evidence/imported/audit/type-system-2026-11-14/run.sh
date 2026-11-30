#!/usr/bin/env bash
# Runs the type-system probes in ./probes through the artifact pipeline
# (check, then compile, then run) and compares the outcome with expected.tsv.
#
# Usage, from anywhere in the worktree:
#   docs/tasks/evidence/imported/audit/type-system-2026-11-14/run.sh            # all probes
#   docs/tasks/evidence/imported/audit/type-system-2026-11-14/run.sh ID [ID..]  # named probes only
#   docs/tasks/evidence/imported/audit/type-system-2026-11-14/run.sh --accept   # rewrite expected.tsv
#
# Environment:
#   TELOS_BIN         compiler binary (default: target/debug/telos)
#   TELOS_PROBE_WORK  scratch directory (default: target/type-probes)
#
# Exit status: 0 no drift, 1 drift from expected.tsv, 2 setup failure.
set -u

here="$(cd "$(dirname "$0")" && pwd)"
root="$(git -C "$here" rev-parse --show-toplevel)"
bin="${TELOS_BIN:-$root/target/debug/telos}"
work="${TELOS_PROBE_WORK:-$root/target/type-probes}"
universe="$work/universe.telosc"
expected="$here/expected.tsv"
results="$work/results.tsv"

accept=0
ids=()
for arg in "$@"; do
  if [ "$arg" = "--accept" ]; then accept=1; else ids+=("$arg"); fi
done

if [ ! -x "$bin" ]; then
  echo "missing $bin; build it: cargo build -p telos-cli --bin telos -j 2" >&2
  exit 2
fi

mkdir -p "$work/ustate" "$work/pkg"
# The Universe artifact must match the binary. `ensure` is incremental: about
# two minutes after a compiler rebuild, a few seconds otherwise.
if ! "$bin" universe ensure --state "$work/ustate" --output "$universe" --color never --plain >"$work/ensure.log" 2>&1; then
  echo "universe ensure failed; see $work/ensure.log" >&2
  exit 2
fi

if [ "${#ids[@]}" -eq 0 ]; then
  for file in "$here"/probes/*.telos; do
    ids+=("$(basename "$file" .telos)")
  done
fi

# First diagnostic code of a failed phase, or the runtime error text.
note_of() {
  local log="$1" note
  note="$(grep -o 'rendered: "[^"]*"' "$log" | head -1 | sed 's/^rendered: "//; s/"$//')"
  if [ -z "$note" ]; then
    note="$(grep -m1 -o '^error\[[^]]*\]' "$log" | sed 's/^error\[//; s/\]$//')"
  fi
  if [ -z "$note" ]; then
    note="$(head -1 "$log" | cut -c1-80)"
  fi
  printf '%s' "$note"
}

: >"$results"
for id in "${ids[@]}"; do
  source="$here/probes/$id.telos"
  if [ ! -f "$source" ]; then
    echo "no such probe: $id" >&2
    exit 2
  fi
  pkg="$work/pkg/$id"
  rm -rf "$pkg"
  mkdir -p "$pkg"
  : >"$pkg/.telos"
  cp "$source" "$pkg/main.telos"
  common=(--package-root "$pkg" --name probe --version 0.1.0 --entry main --universe "$universe" --color never --plain)

  check=- compile=- run=- note=
  "$bin" check "${common[@]}" >"$pkg/check.log" 2>&1
  check=$?
  if [ "$check" -ne 0 ]; then
    note="$(note_of "$pkg/check.log")"
  else
    "$bin" compile "${common[@]}" --output "$pkg/out.telosc" --state "$pkg/state" >"$pkg/compile.log" 2>&1
    compile=$?
    if [ "$compile" -ne 0 ]; then
      note="$(note_of "$pkg/compile.log")"
    else
      "$bin" run --universe "$universe" "$pkg/out.telosc" --color never --plain >"$pkg/run.log" 2>&1
      run=$?
      if [ "$run" -ne 0 ]; then
        note="$(note_of "$pkg/run.log")"
      else
        note="stdout: $(head -1 "$pkg/run.log" | cut -c1-60)"
      fi
    fi
  fi
  printf '%s\t%s\t%s\t%s\t%s\n' "$id" "$check" "$compile" "$run" "$note" | tee -a "$results"
done

if [ "$accept" -eq 1 ]; then
  cp "$results" "$expected"
  echo "expected.tsv rewritten from this run" >&2
  exit 0
fi

drift=0
while IFS= read -r line; do
  id="${line%%$'\t'*}"
  want="$(grep -m1 "^$id"$'\t' "$expected" 2>/dev/null || true)"
  if [ "$line" != "$want" ]; then
    drift=1
    printf 'DRIFT %s\n  expected: %s\n  observed: %s\n' "$id" "${want:-<no row>}" "$line" >&2
  fi
done <"$results"
[ "$drift" -eq 0 ] && echo "no drift from expected.tsv" >&2
exit "$drift"
