#!/usr/bin/env bash
set -euo pipefail
PLAN="$(cd "$(dirname "$0")/.." && pwd)"
required=(
  README.md STATUS.md DECISIONS.md QUESTIONS.md IMPLEMENTER.md
  collections/utilities.md source/universe/text/.telos source/tests/rope_checks.telos
  collections/api.md collections/deque.md collections/bitset.md collections/binary-heap.md
  collections/multi-map.md collections/btree-set.md scripts/check-collections.sh
  probes/longest/Archon.toml probes/longest/src/.telos probes/longest/src/main.telos
  source/tests/ordering_checks.telos probes/sort/Archon.toml probes/sort/src/.telos probes/sort/src/main.telos
  probes/rope/Archon.toml probes/rope/src/.telos probes/rope/src/main.telos
  source/universe/iteration/iter.telos source/universe/iteration/.telos source/universe/iteration/adapters/.telos
  probes/contracts/Archon.toml probes/contracts/src/.telos probes/contracts/src/main.telos
  probes/heap/Archon.toml probes/heap/src/.telos probes/heap/src/main.telos source/tests/heap_checks.telos
  probes/ordered/Archon.toml probes/ordered/src/.telos probes/ordered/src/main.telos
  analysis/requirements.md analysis/current-state.md analysis/capability-matrix.md analysis/existing-collections-audit.md
  analysis/indexed-access-spec-drift.md
  architecture/btree-map.md architecture/storage-contract.md
  architecture/ordering-worlds.md architecture/language-assistance.md architecture/compiler-vm-assistance.md
  architecture/implementation/README.md architecture/implementation/type-graph.md architecture/implementation/edit-map.md
  architecture/implementation/node-layout.md architecture/implementation/deletion.md
  architecture/implementation/ordered-evidence-runtime.md architecture/implementation/frozen-bilateral.md
  architecture/implementation/hash-evidence-runtime.md
  architecture/implementation/mutable-node-specialization.md
  architecture/implementation/runtime-storage.md architecture/implementation/compiler-lowering.md
  architecture/implementation/compiler-collection-plan.md architecture/implementation/dispatch-fastpath-guards.md
  architecture/implementation/documentation-style.md architecture/implementation/existing-collection-performance.md
  architecture/implementation/hash-map-performance.md
  architecture/implementation/list-splice-lowering.md architecture/implementation/position-index.md
  architecture/implementation/proven-indexed-access.md architecture/implementation/mutable-bag.md
  architecture/implementation/mutable-sequence-iteration.md
  architecture/implementation/hash-snapshot-iteration.md
  architecture/implementation/string-builder.md architecture/implementation/collection-rendering.md architecture/implementation/rope.md
  architecture/implementation/text-capability-migration.md architecture/implementation/persistent-vector.md
  architecture/implementation/range-map.md architecture/implementation/iteration-cardinality.md
  architecture/implementation/collection-utilities.md
  architecture/implementation/performance-assistance-matrix.md
  collections/btree-map.md collections/roadmap.md collections/rope.md collections/persistent-vector.md
  collections/interval-tree.md collections/radix-trie.md collections/standard-library-expansion.md
  collections/disjoint-set.md collections/ring-buffer.md collections/priority-queue.md
  analysis/identity-and-enum-collections.md
  source/README.md
  checkpoints/README.md checkpoints/C00-baseline.md checkpoints/C01-ordering-evidence.md
  checkpoints/C02-storage.md checkpoints/C03-reference-btree.md
  checkpoints/C04-mutable-set-bulk.md checkpoints/C05-performance.md checkpoints/C06-polish.md
  verification/correctness.md verification/performance.md verification/test-matrix.md
)
missing=0
for rel in "${required[@]}"; do
  if [[ ! -s "$PLAN/$rel" ]]; then echo "missing-or-empty: $rel"; missing=1; fi
done
if [[ $missing -ne 0 ]]; then exit 1; fi
echo "plan files present: ${#required[@]}"
echo "markdown files: $(find "$PLAN" -name '*.md' | wc -l | tr -d ' ')"
echo "probe files: $(find "$PLAN/probes" -name '*.telos' | wc -l | tr -d ' ')"
echo "scripts: $(find "$PLAN/scripts" -type f | wc -l | tr -d ' ')"
python3 "$PLAN/scripts/check-links.py" "$PLAN"
"$PLAN/scripts/validate-source-drafts.sh"
