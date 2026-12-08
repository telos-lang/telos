# Anonymous-product operation authority

Status: SOURCE-GROUNDED / DERIVED. This refines E012 and the future T0153/Tuple/Record path.

## Current public surface

Tuple and Record operations are primarily ordinary Telos methods over internal native primitives.

Tuple:
- size -> rawSize;
- at(i) normalizes negative indices, bounds-checks and returns Option;
- first/last use size + rawAt;
- labeled lookup scans labels;
- equality/hash iterate structural values.

Record:
- size -> rawSize;
- get(key) -> rawLookup(key);
- equality/hash inspect canonical keys and logical values.

These public methods are behavioral call surfaces. Selector spelling alone is not enough to bypass them.

## Existing exact authority

ModuleLoweringSemantics can carry ResolvedInvocationSpec for semantically selected behavioral calls.

This is target/call-environment authority, not a product-coordinate descriptor.

A future product optimization may consume an exact resolved target to authorize inlining or a canonical structural rewrite, but it must not assume every method named at/get has Tuple/Record semantics.

## Existing runtime intrinsic authority

Tuple.rawSize is explicitly registered:

    effects = pure
    runtime_intrinsic = TupleSize

The runtime intrinsic has TupleValue fast-shape authority.

This makes Tuple size/emptiness-style shape observations materially closer to virtual-safe optimization than element reads.

Tuple.rawAt is internal native but currently has:
- no runtime_intrinsic annotation;
- no explicit effects=pure annotation.

Record.rawLookup likewise has no runtime intrinsic/purity annotation.

The implementation bodies are structural, but compiler optimization authority should be explicit rather than inferred from Rust function contents.

## First anonymous virtual observation slice

A low-risk T0153-style slice can answer observations determined entirely by retained static shape when exact call selection proves the canonical operation.

Examples:
- Tuple size;
- Tuple positional count;
- Record size;
- exact class/type.

For a static virtual Tuple, size is the known component count. No leaf values need to be read.

Record size is likewise shape-known, but the canonical rawSize primitive should receive explicit proof/intrinsic authority before a direct bypass is generalized.

## Element/key reads

### Tuple constant index

For:

    let t = (a, b)
    t.at(0)

the public operation does more than raw element load:
- normalizes negative index;
- tests bounds;
- returns Some(value) or None.

If index is a compile-time constant and exact selected Tuple.at is authorized, an optimizer may fold the control behavior:
- in-range constant -> canonical Some of the selected virtual leaf;
- out-of-range constant -> None;
- negative constant -> normalize using static tuple length.

This is an inlining/constant-folding transformation, not merely raw projection.

Alternatively, exact inline Tuple.at first and let later product/intrinsic optimization eliminate rawSize/rawAt.

### Record constant key

For:

    record.get(#a)

a closed static Record shape can determine whether the key exists and which logical leaf owns it.

The canonical result is:
- Some(leaf) when key exists;
- None otherwise.

Again, exact behavioral authority is required. A method override or different get implementation cannot be bypassed from spelling alone.

## Internal raw structural operations

A practical enabling step would give canonical internal primitives explicit optimizer authority.

Possible forms:

1. runtime intrinsic annotations:
   - TupleRawAt;
   - TupleRawPositionalSize;
   - TupleRawLabelAt;
   - RecordRawLookup;
   - RecordRawSize.

2. semantic structural-operation lowering:
   - AnonymousProductSize(kind);
   - TupleElement(index);
   - RecordField(key/logical_index).

3. exact inliner recognition of canonical internal primitive calls.

The best choice should reuse existing proof/intrinsic infrastructure rather than create an IASR-only trusted list.

## Recommended sequence

1. T0019/E012 measure anonymous product construction and use sites.
2. Implement/qualify shape-only observations first if materialization attribution shows them.
3. Prefer T0022 exact inlining for public Tuple/Record source methods.
4. Add explicit internal structural primitive authority only where residual raw operations remain hot.
5. Extend ProductPlanner use classification to ScalarProjection/SubproductProjection only after that authority exists.
6. Re-profile before adding general structural equality/hash virtualization.

## Why exact inline matters

Public Tuple.at and Record.get already express all language-level edge semantics in Telos source.

Inlining them preserves:
- negative-index behavior;
- bounds behavior;
- Option construction;
- normal dispatch selection.

Once inlined, only the internal raw primitive needs special treatment.

This is less semantically duplicated than teaching ProductPlanner the full public method algorithm independently.

## Interaction with virtual receiver transport

Exact inlining must be capable of representing the receiver as a virtual product fact rather than forcing a Value before entering the body.

This is the same conceptual problem T0026 solves for product results, extended to an exact product receiver/argument.

If inlining materializes the receiver at entry, anonymous direct-read optimization gains little.

## Record key order

Record virtual shape must retain canonical FieldKey-to-logical-index mapping.

Source field order is not enough. Static RecordConstructionLoweringSpec already provides source_to_logical and logical_keys.

A direct virtual get must use this semantic mapping, not source ordinal.

## Structural equality/hash

Defer.

Even without represented adapters, equality/hash:
- dispatch recursively on component values;
- preserve short-circuit/order behavior;
- may call user methods on elements;
- have mixed virtual/materialized operand concerns.

They require a richer operation plan than a single leaf read and should remain T0153 follow-up work.

## Separate compilation

Any new structural-operation proof must survive semantic artifact projection or be reconstructed from exact imported callable/type authority.

Do not introduce a source-AST-only optimizer fast path for anonymous products.
