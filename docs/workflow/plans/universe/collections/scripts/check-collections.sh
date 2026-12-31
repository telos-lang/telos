#!/usr/bin/env bash
# Check the actual modules in a fresh live Universe without changing the checkout.
set -euo pipefail
plan="$(cd "$(dirname "$0")/.." && pwd)"
root="$(cd "$plan/../../../../.." && pwd)"
telos="${TELOS:-$root/target/debug/telos}"
source="$plan/source/universe/collection"
staged="$plan/source/universe-modernized/src/collection"
mode="${1:-check}"
case "$mode" in
  check|run|release|artifact|heap|sort|sort-artifact|longest|rope|rope-artifact|ordered|ordered-model|ordered-artifact) ;;
  *) echo "usage: $0 [check|run|release|artifact|heap|sort|sort-artifact|longest|rope|rope-artifact|ordered|ordered-model|ordered-artifact] [project]" >&2; exit 2 ;;
esac
if ! "$telos" --version --verbose | grep -q '^Universe: live$'; then
  echo 'The draft overlay needs a Telos binary built with TELOS_UNIVERSE_SOURCE=live.' >&2
  exit 2
fi
work="$(mktemp -d "${TMPDIR:-/tmp}/telos-collections.XXXXXX")"
trap 'rm -rf "$work"' EXIT
cp -R "$root/packages/universe/src" "$work/src"
cp "$root/packages/universe/Archon.toml" "$work/"
export TELOS_UNIVERSE_LIVE_ROOT="$work/src"
export TELOS_UNIVERSE_STATE="$work/.telos"
unset TELOS_UNIVERSE_ARTIFACT TELOS_UNIVERSE_ARTIFACT_STRICT
install_rope() {
  cmp "$source/../text/rope.telos" "$staged/../text/rope.telos"
  cp "$source/../text/rope.telos" "$plan/source/tests/rope_checks.telos" "$work/src/text/"
  sed '/^expose \.rope$/a\
expose .rope_checks
' "$source/../text/.telos" > "$work/src/text/.telos"
  consumer="$plan/probes/rope"
}

install_collections() {
  local iteration="$plan/source/universe/iteration" file name alg
  local -a modules
  for file in .telos iter.telos adapters/.telos adapters/batches.telos adapters/lookahead.telos adapters/scan.telos; do
    cp "$iteration/$file" "$work/src/iteration/$file"
  done
  # The labeled tuple in zipLongest has an independent compiler gate.
  if [[ "$mode" == longest ]]; then
    cp "$iteration/adapters/zip_longest.telos" "$work/src/iteration/adapters/"
  else
    sed '/^from \.adapters\.zip_longest import /d; /^  \/\/\/ Pairs to the longer input/d; /^  zipLongest<J>/,/^    = ZipLongestIter(/d' \
      "$iteration/iter.telos" > "$work/src/iteration/iter.telos"
    for file in .telos adapters/.telos; do
      grep -v '^export ZipLongestIter from ' "$iteration/$file" > "$work/src/iteration/$file"
    done
  fi
  mkdir -p "$work/src/collection/algorithms"
  for file in sequence.telos reorder.telos dedup.telos; do
    cmp "$source/algorithms/$file" "$staged/algorithms/$file"
    cp "$source/algorithms/$file" "$work/src/collection/algorithms/$file"
  done
  alg="$work/src/collection/algorithms"
  cmp "$source/algorithms/.telos" "$staged/algorithms/.telos"
  if [[ "$mode" == ordered* ]]; then
    for file in ordering.telos ordering_core.telos; do
      cmp "$source/algorithms/$file" "$staged/algorithms/$file"
    done
    cp "$source/algorithms/"{.telos,ordering.telos,ordering_core.telos} "$alg/"
  else
    grep -Ev ' from \.ordering(_core)?$' "$source/algorithms/.telos" > "$alg/.telos"
  fi
  modules=(snapshot deque queue stack ring_buffer bitset disjoint_set persistent_vector multi_map string_prefix_map heap_core traits)
  consumer="$plan/probes/contracts"
  if [[ "$mode" == ordered || "$mode" == ordered-artifact ]]; then
    consumer="$plan/probes/ordered"
    modules+=(btree_order btree_map mutable_btree_map btree_set ordered_interval_algebra binary_heap priority_queue)
    cp "$staged/.telos" "$work/src/collection/.telos"
  else
    # R001 is an independent runtime prerequisite. Keep all other exports intact.
    grep -Ev ' \.(binary_heap|priority_queue|btree_map|mutable_btree_map|btree_set)$' \
      "$staged/.telos" > "$work/src/collection/.telos"
  fi
  if [[ "$mode" == longest ]]; then
    consumer="$plan/probes/longest"
  elif [[ "$mode" == sort || "$mode" == sort-artifact ]]; then
    consumer="$plan/probes/sort"
    cmp "$source/algorithms/ordering_core.telos" "$staged/algorithms/ordering_core.telos"
    cp "$source/algorithms/ordering_core.telos" "$alg/"
    cp "$plan/source/tests/ordering_checks.telos" "$work/src/collection/"
    printf '\nexpose .ordering_checks\n' >> "$work/src/collection/.telos"
  elif [[ "$mode" == heap ]]; then
    consumer="$plan/probes/heap"
    cp "$plan/source/tests/heap_checks.telos" "$work/src/collection/"
    printf '\nexpose .heap_checks\n' >> "$work/src/collection/.telos"
  fi
  for name in "${modules[@]}"; do
    cmp "$source/$name.telos" "$staged/$name.telos"
    cp "$source/$name.telos" "$work/src/collection/"
  done
  for name in map mutable_map set mutable_set; do
    cp "$staged/$name.telos" "$work/src/collection/"
  done
}

case "$mode" in
  rope|rope-artifact) install_rope ;;
  ordered-model)
    # Exercise the installed tree's internal validator without exporting a test hook.
    tests="$plan/source/tests"
    cp "$tests/ordering_checks.telos" "$work/src/collection/"
    cat "$tests/btree_checks.telos" "$tests/btree_model.telos" > "$work/src/collection/btree_checks.telos"
    printf '\nexpose .btree_checks\nexpose .ordering_checks\n' >> "$work/src/collection/.telos"
    consumer="$work/model"
    cp -R "$plan/probes/ordered" "$consumer"
    {
      printf 'from universe.collection.btree_checks import BTreeChecks\nfrom universe.collection.ordering_checks import OrderingChecks\n'
      sed '/^let passed = true$/i\
OrderingChecks.run()\
BTreeChecks.run()
' "$plan/probes/ordered/src/main.telos"
    } > "$consumer/src/main.telos"
    ;;
  *) install_collections ;;
esac
consumer="${2:-$consumer}"
if [[ "$mode" == artifact || "$mode" == *-artifact ]]; then
  "$telos" universe build --fresh --state "$work/.telos" --output "$work/universe.telosc" --plain
  export TELOS_UNIVERSE_ARTIFACT="$work/universe.telosc" TELOS_UNIVERSE_ARTIFACT_STRICT=1
  echo "fresh collection artifact built"
fi
case "$mode" in
  check|ordered) "$telos" dev check "$consumer" --plain ;;
  release|heap|sort|longest|rope|ordered-model) "$telos" dev run "$consumer" --release --plain ;;
  *) "$telos" dev run "$consumer" --plain ;;
esac
echo "collection consumer $mode passed"
