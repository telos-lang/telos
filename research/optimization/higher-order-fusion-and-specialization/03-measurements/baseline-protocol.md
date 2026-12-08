# HOF baseline protocol

Checkpoint 2026-12-08. No HOF timing baseline has yet been executed.

## Purpose

Measure the current cost layers independently before selecting an implementation:

1. higher-order callback invocation;
2. closure/block materialization;
3. capture-cell materialization;
4. lazy iterator adapter/protocol overhead;
5. eager collection materialization;
6. accumulator/state representation.

Do not use one end-to-end pipeline benchmark to attribute all of these.

## Provenance requirements

Before every measured run record:

- git HEAD and dirty status;
- exact binary path and SHA-256;
- build profile and features;
- Universe/artifact authority and hashes;
- fixture/package hashes;
- warmup and measured iterations;
- raw counter/timing output path.

The current worktree contains unrelated concurrent production edits and currently has no verified executable in the ordinary `target/{debug,release}` locations. Do not build or publish a baseline until the exact source/binary relationship is recorded.

## Build lanes

### Attribution lane

Build with structural instrumentation only, preferably:

```text
runtime-counters
opcode-histogram
```

Both alter hot execution. Their output is structural evidence only.

The direct `@bench` runner resets both counter families after three warmup iterations, then executes a 5 ms minimum / at least-five-iteration measurement window.

### Timing lane

Use a production-equivalent release binary with `runtime-counters` and `opcode-histogram` disabled.

Never use wall-clock numbers from an attribution build.

Run multiple independent samples and report the distribution/median. The direct benchmark's `ns/iter` excludes compilation, artifact loading, VM construction and the three warmups.

## Experiment sequence

### E001 — known noncapturing callback

Compare:

```text
manual direct loop
vs
same loop calling one block argument
```

Keep arithmetic, loop trip count and result identical. This prices callback/block/frame overhead without iterator adapters.

Primary structural differences expected in the current implementation:

- `Bytecode::Closure` executions;
- total heap allocations;
- total retired instructions;
- source frame pushes/returns;
- send/invocation counts.

### E002 — immutable capture

Repeat E001 with one immutable scalar captured by the callback.

This adds capture-cell/environment behavior while leaving the callback body otherwise equivalent.

A later mutable-capture negative control should verify the shared-cell semantics that an optimization must retain.

### E003/E004/E005 — higher-order propagation

Only after E001/E002 establish baseline costs:

- pass callback through another function;
- branch between two known callbacks;
- recursive higher-order flow.

### Lazy Iter lane

Then compare one semantically equivalent pair:

```text
range.iter.map(...).filter(...).fold(...)
vs
one explicit loop over range.iter.next
```

The manual arm intentionally retains the source cursor and `Option` protocol; it removes only adapter and callback layers. This isolates the opportunity suggested by the Rust study.

A second comparison can later use a source-specific kernel if T0047 exposes one.

### Eager collection lane

Do not compare direct eager `collection.map/filter` against a lazy fused pipeline as though they were semantically interchangeable. Eager deforestation requires its own effect/materialization legality experiments.

## Structural ledger

Record at minimum:

| Metric | Source |
|---|---|
| retired opcodes and static pairs | `opcode-histogram` |
| `Closure`, `Invoke*`, `Get/SetUpvalue` executions | opcode histogram |
| total heap allocations / estimated bytes | runtime counters |
| List/Data/String allocation classes | runtime counters |
| source frame pushes / returns | runtime counters |
| native activations / reentry | runtime counters |
| sends, IC hits/misses, selector/layout work | runtime counters |
| runtime type/conformance environment materialization | runtime counters |
| non-local returns / fiber switches / unwinds | runtime counters |

Current `HeapCounters` also tracks `closure_allocations` and `other_allocations`, but `RuntimeCounters::dump_summary` does not print those fields. Do not modify production instrumentation merely to expose them yet: under current semantics every executed `Bytecode::Closure` allocates one `ClosureObject` and one `BlockObject`, so the opcode count supplies exact block-materialization count for the initial probes.

Upvalue-cell allocations and adapter-class allocations are not separately attributed today. Use differential total allocations first; add narrower counters only if that ambiguity blocks a decision.

## Semantic gate

Each paired benchmark must have a corresponding test asserting identical results.

Effect-sensitive follow-ups must additionally cover:

- callback order/count;
- mutation visibility;
- errors;
- non-local return;
- fiber yield/suspension;
- sticky iterator exhaustion;
- `take(0)` non-consumption.

A structural optimization result is invalid if these differ.

## Evidence discipline

Structural equivalence is not runtime parity. Runtime speed is not proof of allocation elimination. Report them separately.

Do not attribute compile-time cost until a HOF analysis/pass actually exists.
