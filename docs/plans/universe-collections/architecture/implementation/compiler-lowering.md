# Compiler/lowering implementation specification

## Goal

Make source-level collection code cheap without teaching the compiler B-tree algorithms.

## Phase 1 — observe existing lowering

Before compiler changes, disassemble/profiling must answer:

- Are final/internal node/storage getters still ordinary sends?
- Does `BTreeSearch` materialize heap products/variants?
- Does `BTreeInsert::Split` materialize in hot recursive paths?
- How many instructions does FrozenOrder.compare execute?
- Are Buffer/FrozenStorage indexed accesses repeatedly checking the same bounds?
- Do iterator path-frame products materialize?

Use `telos dev disasm` once the branch source-run blocker is resolved.

## Product scalar replacement

Existing `product_opt.rs` already scalar-replaces bounded non-escaping products.

Target helper values:

```text
BTreePathFrame(node,index)
DeletePreparation(parent,index)
small tuple entries produced transiently
```

Large recursive `BTreeInsert`/`BTreeDelete` values may escape across recursion/calls and should not be forced into the existing small-leaf optimization without evidence.

### Required rule

Do not increase `MAX_VIRTUAL_PRODUCT_LEAVES` merely to make BTree tests green. Measure register/frame pressure and other workloads.

## Final property projection

BTreeNode logical fields and product components are immutable. If represented as ordinary Telos fields/data components and final getters, reuse canonical final-getter projection/devirtualization rules.

Do not introduce a `LoadBTreeNodeKey` opcode.

## FrozenOrder invocation

This is the likely highest-leverage specialization.

Semantic lowering should publish an invocation product describing the retained comparison capability. Compiler can then choose:

```text
ordinary capability call
    ↓ proof exact/frozen
specialized invoke using retained capability identity
    ↓
VM route selection over frozen inventory / exact recipe
```

Fallback must retain the same frozen capability, never latest-world ordinary `<=>`.

## Bounds-check elimination

Candidate loops establish facts such as:

```text
0 <= index < node.count
node.count == keyStorage.size == valueStorage.size
childIndex < node.count + 1 == childStorage.size
```

Do not add an unsafe storage API as the first solution.

Preferred progression:

1. inline small internal accessors;
2. let constant-propagation/range analysis remove obvious checks if machinery exists;
3. add a general checked-index proof product only if profiles justify it;
4. retain debug/assert mode to catch compiler proof defects.

## Source loop versus native range movement

Node insert/remove shifts at most ~32 Values. Compare:

- compiled Telos loop over `rawAt/rawSet`;
- generic Buffer rawInsert/rawRemove primitive.

If primitive wins materially, keep it because it is generic storage mechanics. Do not generate special bytecode for loops identified as B-tree shifts.

## Inlining

Candidates for ordinary inlining:

- `BTreeNode.count/keyAt/valueAt/childAt`;
- builder small accessors;
- `BinaryHeap.parentOf/leftOf`;
- Deque size/first/last helpers.

Inliner must obey the same dispatch/finality rules as all other source methods.

## Representation specialization

After C05 evidence, compiler/runtime may specialize:

- `BTreeSet<T>` Unit payload away;
- leaf nodes to omit children storage;
- immediate primitive key stores;
- tiny maps to inline entries.

These are representation transforms. The source tree algorithm remains the semantic reference.

## Optimization equivalence tests

Every optimization needs an off/reference mode or an independently executable reference path for tests.

Compare:

- returned values;
- persistent old versions;
- errors;
- iterator output;
- behavior publication semantics;
- comparison activation count/order where observable;
- GC reachability.

## Code-size budget

Generic specialization can explode code when every `BTreeMap<K,V>` gets bespoke hot loops.

Measure executable/artifact size. Prefer specialization on stable comparison/storage capability shapes rather than unbounded monomorphization if Telos's runtime generic model otherwise shares code.
