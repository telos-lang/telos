# Universe collections implementation program

> [T0234 — Track source-first Universe collection migration](../../../tasks/open/universe.collection-modernization.md) owns the tracked scope and lifecycle. This document retains the local design and execution sequence.


Status: **planning / architecture**, not implementation.

Prepared initially against `feat/const-data` at `2a52ffec1c2d569e4a735f4a3c895e47ae472137` on 2026-11-30. The worktree was already materially dirty with unrelated work. Re-run `scripts/capture-current-state.sh` before implementation because the branch is active.

## Mission

Build a coherent high-performance collection substrate for Universe, beginning with persistent and mutable B-tree maps/sets, while keeping as much algorithmic policy as practical in Telos source.

The governing rule is:

> **Telos owns collection algorithms and semantics. The VM owns reusable storage/mechanical primitives. The compiler may erase abstraction cost only under semantic proof.**

This program is deliberately not a single monolithic patch plan. It is a durable planning workspace: architectural decisions, evidence, experiments, unresolved questions, checkpoint contracts, and implementation handoff material live separately and can evolve without rewriting one giant document.

`docs/workflow/plans/` is a research/planning workspace under the experimental scheme documented in `../../README.md`. `docs/implementation/` remains the canonical numbered implementation-record authority; when implementation is authorized, the accepted execution checkpoint/plan should be promoted or linked there rather than creating a second lifecycle authority.

## Target outcomes

The first completed family should provide:

- `BTreeMap<K |= Ord, V>`: persistent sorted map value.
- `MutBTreeMap<K |= Ord, V>`: mutable identity-bearing peer.
- `BTreeSet<T |= Ord>` and `MutBTreeSet<T |= Ord>` built from the same kernel.
- logarithmic lookup/update, ordered iteration, lower/upper-bound navigation, and efficient range iteration.
- a source implementation whose balancing/search policy is visible and maintainable in Telos.
- measured VM/compiler assistance that is collection-agnostic and reusable by later data structures.
- evidence showing when the optimized form wins and what assistance produced the gain.

The wider program then reuses the same substrate for `Deque`, `BinaryHeap`, runtime-sized persistent sequences, Rope/text structures, and specialized indexes, while also removing measured accidental costs from existing `List`, `IndexedDict`, `OrderedSet`, `RangeMap`, and StringBuilder paths.

## Non-goals

This planning program does **not** authorize:

- implementing BTreeMap yet;
- silently changing `Ord`, DispatchWorld, Value, or collection semantics;
- wrapping Rust's `std::collections::BTreeMap` as the final design;
- introducing BTree-specific bytecodes or heap object types before evidence;
- replacing existing hash `Map`/`Set`;
- repurposing `OrderedSet`, whose ordering is positional rather than key-sorted;
- premature SIMD, unsafe packed layouts, or architecture-specific tuning.

## Reading order for implementers

1. [STATUS.md](STATUS.md) — current planning state and blockers.
2. [analysis/requirements.md](analysis/requirements.md) — acceptance objective, invariants, risks.
3. [analysis/current-state.md](analysis/current-state.md) — live repository findings.
4. [analysis/existing-collections-audit.md](analysis/existing-collections-audit.md) — current collection/text performance and abstraction gaps.
5. [analysis/indexed-access-spec-drift.md](analysis/indexed-access-spec-drift.md) — authoritative direct/optional index contract versus legacy source/runtime behavior; must precede proven-index optimization.
6. [DECISIONS.md](DECISIONS.md) — decisions already made versus decisions still provisional.
7. [collections/btree-map.md](collections/btree-map.md) — intended developer/API surface.
8. [architecture/btree-map.md](architecture/btree-map.md) — reference algorithm design.
9. [architecture/storage-contract.md](architecture/storage-contract.md) — the key Telos/VM boundary.
10. [architecture/ordering-worlds.md](architecture/ordering-worlds.md) — stable-order semantic gate.
11. [architecture/language-assistance.md](architecture/language-assistance.md) and [architecture/compiler-vm-assistance.md](architecture/compiler-vm-assistance.md) — reusable assistance strategies.
12. [architecture/implementation/README.md](architecture/implementation/README.md) — concrete type/file/runtime/text/existing-collection contracts.
13. [collections/roadmap.md](collections/roadmap.md) — prioritized new/existing collection roadmap including Rope and PersistentVector.
14. [source/README.md](source/README.md) — parser-valid Telos source drafts and rustfmt-valid telos-core drafts.
15. [verification/correctness.md](verification/correctness.md) and [verification/performance.md](verification/performance.md).
16. The active file under [checkpoints/](checkpoints/).

## Workspace layout

```text
universe-collections/
├── README.md
├── STATUS.md
├── DECISIONS.md
├── QUESTIONS.md
├── analysis/          repository facts, requirements, capability gaps
├── architecture/      durable implementation contracts
├── collections/       per-family API/representation plans
├── checkpoints/       execution/evidence boundaries
├── verification/      correctness and performance protocols
├── source/            parser-valid Telos and rustfmt-valid runtime implementation drafts
├── probes/            small executable or source probes
├── scripts/           reproducible evidence/model helpers
├── evidence/          captured outputs; never hand-edited to look better
└── journal/           dated planning logs and discarded hypotheses
```

## Architectural stack

```text
Universe public API
        │
        ▼
Telos algorithms
(search / split / merge / rebalance / iteration)
        │
        ├──────────────► compiler assistance
        │                specialization, devirtualization,
        │                scalar replacement, bounds-check proof
        ▼
reusable storage API
(fixed-capacity mutable builder + immutable sealed storage)
        │
        ▼
VM heap/storage mechanics
allocation, slot move/copy, GC tracing, barriers
```

The optimization direction is intentionally bottom-up: first establish a lawful source implementation, then remove measured abstraction costs. A native Rust B-tree is a comparator/reference implementation at most, not the architectural destination.

## Evidence discipline

All performance claims follow `docs/perf/METHODOLOGY.md`. Structural models may guide experiments but are not runtime performance evidence. Failed and blocked probes remain recorded.

The current source-run probe is blocked by an unrelated active-worktree Universe availability failure; see `../../../logs/planning/universe/collections/evidence/dev-run-blocker.txt`. This is evidence about the checkout, not a B-tree defect.

## Core design thesis

B-trees are a strong forcing function for Telos itself. If a source-level implementation cannot approach native performance, the right question is usually not “should BTreeMap move to Rust?” but “which reusable abstraction cost is the VM/compiler failing to erase?”

That makes this program useful beyond one collection family.
