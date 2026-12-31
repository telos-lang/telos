#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../../../../../.." && pwd)"
PLAN="$ROOT/docs/workflow/plans/universe/collections"
TELOS="${TELOS:-$ROOT/target/debug/telos}"

if [[ ! -x "$TELOS" ]]; then
  echo "source-draft parse skipped: missing $TELOS"
  exit 2
fi

modules=(snapshot deque queue stack ring_buffer bitset disjoint_set persistent_vector multi_map string_prefix_map
  heap_core traits btree_order btree_storage dense_storage btree_map mutable_btree_map btree_set
  ordered_interval_algebra binary_heap priority_queue)
pairs=(collection/algorithms/{.telos,dedup.telos,ordering.telos,ordering_core.telos,reorder.telos,sequence.telos}
  iteration/adapters/{batches.telos,lookahead.telos,scan.telos,zip_longest.telos}
  text/rope.telos)
for name in "${modules[@]}"; do
  pairs+=("collection/$name.telos")
done
for file in "${pairs[@]}"; do
  cmp "$PLAN/source/universe/$file" "$PLAN/source/universe-modernized/src/$file"
done
echo "matched source modules: ${#pairs[@]}"

count=0
while IFS= read -r file; do
  "$TELOS" dev parse "$file" --plain >/dev/null
  echo "parsed: ${file#$ROOT/}"
  count=$((count + 1))
done < <(find "$PLAN/source" "$PLAN/probes" -type f -name '*.telos' | sort)

echo "source drafts parsed: $count"

python3 "$PLAN/scripts/check-source-docs.py" "$PLAN/source"

rust_count=0
while IFS= read -r file; do
  rustfmt --check "$file"
  echo "rustfmt: ${file#$ROOT/}"
  rust_count=$((rust_count + 1))
done < <(find "$PLAN/source" -type f -name '*.rs' | sort)

echo "Rust architecture drafts formatted: $rust_count"
