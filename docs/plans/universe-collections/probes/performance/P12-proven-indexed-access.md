# P12 — compiler-proven indexed access

- Status: PROPOSED
- Subsystem: compiler indexed-range analysis + primitive/native-call lowering.
- Hypothesis: eliminating duplicate index normalization/bounds work materially reduces tight indexed-loop and point-access overhead without widening the Telos primitive surface.
- Baseline: ordinary source + current `rawAt` primitive normalization.
- Candidate A: primitive mechanics inlined/optimized by compiler.
- Candidate B: generic VM-private proven-index read if A cannot cross the native boundary.

## Types

- List<Int>;
- Array<Int>;
- Bytes;
- Vector<Int,N>;
- Slice<Int>;
- Buffer<Int>;
- FrozenStorage/BoundedStorage after C02.

## Workloads

- valid positive get/subscript;
- valid negative public lookup before normalization;
- invalid below/above bounds;
- sequential full scan;
- reverse scan;
- BTree node binary search;
- BinaryHeap sift;
- PersistentVector leaf/path access.

## Proof invalidation cases

- List push/splice between length proof and read;
- Buffer push;
- alias passed to unknown callable;
- fixed-length Array value mutation only;
- Slice backed by mutable Array value update.

## Metrics

- ns/read;
- bytecodes/read;
- primitive activations/read;
- conditional branches/read;
- bounds-normalization helper calls;
- code size.

## Correctness

Optimization on/off must agree for:

- every boundary index;
- `None` stored as legitimate List/Array value;
- all public error/default/callback branches;
- alias/mutation invalidation;
- GC object values.

## Decision

Prefer ordinary compiler inlining/range simplification. Add a generic VM-private proven-index operation only if the native primitive boundary remains a measured blocker.
