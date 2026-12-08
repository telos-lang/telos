# HOF instrumentation requirements

Checkpoint 2026-12-08.

## Existing instrumentation is sufficient for the first probes

### Opcode histogram

Feature: `opcode-histogram`.

It deterministically counts every retired bytecode and statically adjacent opcode pair. It is reset after direct-benchmark warmup.

For HOF it directly exposes:

- `Closure` executions;
- generic and selected invocation opcodes;
- upvalue reads/writes/close operations;
- total dispatch volume;
- straight-line opcode-pair opportunities.

The histogram build must never be used for timing.

### Runtime counters

Feature: `runtime-counters`.

Existing counters already include:

- ordinary send/IC/selector/layout work;
- type/conformance environment materialization;
- frame dispatch iterations;
- source frame pushes/returns;
- native activation/reentry;
- non-local return, exception unwind and fiber switches;
- heap total allocations and estimated bytes;
- Data/String/List/Closure/other allocation classes internally;
- GC activity.

The direct benchmark runner resets runtime and heap counters after warmup.

## Current output gaps

`HeapCounters` stores `closure_allocations` and `other_allocations`, but the current summary prints only total/Data/String/List classes.

There are no existing dedicated counters for:

- `BlockObject` allocations;
- `Upvalue` cell allocations;
- specific lazy adapter classes such as `MappedIter` or `FilterIter`;
- `activate_closure_call` versus other source-frame activations;
- callback invocation identity;
- source iterator `next` count by concrete iterator type.

## Decision rule before adding instrumentation

Do not patch production counters unless the existing differential evidence cannot answer a concrete research question.

For E001:

- `Closure` opcode count gives exact current block literal materializations;
- each `Closure` execution currently implies one `ClosureObject` + one `BlockObject`;
- E001 has no captures, so no upvalue allocation ambiguity;
- differential total allocations can expose the remaining runtime-object delta.

For E002, if total-allocation difference cannot separate upvalue cells from unrelated setup, add one narrowly feature-gated upvalue allocation counter or use an internal test harness. Do not infer it from timing.

For lazy Iter pipelines, if total-allocation differences are insufficient to distinguish adapter classes, first inspect constructor opcode/heap shape and T0047 instrumentation before adding HOF-specific counters.

## Timing separation

Use three logical evidence lanes:

```text
structural opcode counts      -> opcode-histogram build
runtime attribution counters  -> runtime-counters build
wall-clock                    -> counters-off release build
```

The first two may be combined in one attribution binary because no timing claim is read from it.

## Future instrumentation, only if justified

If M4 design needs more attribution, preferred counters are:

```text
closure_call_activation
block_allocation
upvalue_cell_allocation
iter_adapter_allocation{kind}
iter_next_activation{source/adaptor}
callback_activation{exact/dynamic}
```

They must be feature-gated and VM-local, reset after warmup, and have zero compiled cost in the production timing build.
