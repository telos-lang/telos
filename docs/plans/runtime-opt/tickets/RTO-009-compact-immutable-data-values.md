# RTO-009 — Compact representation for eligible immutable nominal data

Priority: **P1–P2 / evidence-gated**  
State: **OPEN DESIGN — no representation change before RTO-001/RTO-011**  
Primary workload: pricing.  
Existing owner: PERF004 value representation; coordinate RTO-010 metadata budget.

## Problem

Ecom pricing repeatedly constructs small immutable nominal values, especially:

```telos
data Money(_ minorUnits: Int)
```

A general heap object is semantically valid but potentially expensive for values that:

- contain one immediate payload;
- have no object identity semantics;
- are immutable;
- are short-lived;
- are accessed frequently.

If pricing really materializes ~3 `Money` values per order, the 100k benchmark can create hundreds of thousands of tiny heap objects.

The runtime should support compact nominal values where representation can change without changing semantic identity.

## Evidence gate

Before implementation RTO-001/RTO-011 must report:

- exact `Money`/Data allocation count;
- bytes allocated;
- survival rate;
- GC time attributable to these objects;
- component-read frequency;
- escape patterns.

If the objects are optimized away already or GC/allocation is a small share, defer.

## Representation budget audit

`Value` is currently compact and its metadata space is also relevant to:

- tags;
- Option/unary-wrapper state;
- proposed RTO-010 `DispatchKey`.

RTO-009 must begin with a bit/layout ownership document. It may not consume metadata bits independently of RTO-010 and wrapper representation plans.

Possible representations must be evaluated against the actual current layout.

## Candidate strategies

### A. Inline payload + compact nominal descriptor key

Use `Value.payload` for the immediate field and metadata for a compact descriptor/representation key.

Pros:

- no heap allocation;
- very fast component read;
- natural for one immediate payload.

Cons:

- metadata budget;
- descriptor namespace/invalidation;
- nested references cannot fit;
- must coexist with wrapper/dispatch metadata.

### B. Dedicated compact-data immediate family

Add a Value tag whose payload identifies a compact-data entry/descriptor plus encoded payload where possible.

Pros: explicit representation class.  
Cons: payload partitioning and descriptor limits.

### C. Small-object arena/slab

Keep `Value` as handle but allocate eligible data in a denser arena with lower per-object cost.

Pros: less invasive to Value; supports more payload shapes.  
Cons: still allocation/GC/indirection; separate tracing/storage complexity.

### D. Compiler scalar replacement

Longer term, avoid materialization entirely when a value does not escape. This likely belongs to JIT/AOT tiering, not the first interpreter representation change.

No strategy is preselected until layout and measured costs are available.

## Eligibility contract

Initial compact representation should be conservative.

Potential requirements:

- `data` is immutable;
- fixed arity;
- no hidden mutable storage;
- payload is immediate/non-GC reference, or tracing format explicitly handles references;
- nominal descriptor is stable and installed;
- no observable reference identity;
- construction evidence can be represented/recovered;
- reflection can reconstruct declaration/component identity.

Generic data such as `FiscalAmount<C>` raises an additional question: the value may require runtime type/conformance evidence even when payload is an Int. Compact storage must not erase that evidence.

Start with closed non-generic shapes unless evidence model is solved.

## Semantic invariants

A compact `Money(100)` must behave exactly like the heap representation for:

- `value.class` / nominal behavior;
- method dispatch;
- trait/protocol conformance;
- component access;
- equality/hash;
- pattern matching / type tests;
- reflection;
- Option/Result wrapping;
- serialization or host boundary if values cross it;
- GC (including proving no hidden reference is missed).

Physical representation must never leak through public equality or reflection unless the language explicitly exposes it.

## Descriptor design

Prefer a stable VM-local representation descriptor mapping to semantic data identity. It must be injective for live behavior identities and validated at artifact install.

Do not use truncated semantic IDs without collision proof.

RTO-010 may allow the behavior `DispatchKey` to double as part of the descriptor lookup only if behavior identity uniquely determines the storage layout needed. Keep behavior and layout version distinct if layout can vary independently.

## Construction/access lowering

RTO-006 should consume a representation descriptor and choose:

- inline payload extract;
- heap slot read;
- other future representation.

Constructors should similarly select the representation at install/lowering time, not perform repeated shape analysis.

## Migration strategy

1. Add representation descriptor abstraction with heap representation only.
2. Teach component access/construction to go through descriptor.
3. Add one compact eligible shape behind feature/experiment.
4. Differential-test heap vs compact representation.
5. Expand eligibility only with evidence.

This sequence avoids a large one-shot Value rewrite.

## Verification

Differential tests across forced representations:

- construction;
- method call;
- equality/hash;
- pattern/type test;
- reflection;
- collections as keys;
- Option wrapping/unwrapping;
- generic rejection/handling;
- artifact load;
- GC stress;
- conversion/printing.

Performance:

- synthetic one-field-data churn;
- pricing 10k/100k;
- peak RSS;
- allocations/order;
- GC cycles/time.

## Acceptance

The first production compact representation must show a clear allocation/memory or throughput benefit and retain complete nominal semantics. If metadata complexity is high for a small win, keep the descriptor abstraction and defer inlining to a future compiler/JIT.


## Start by defining representation semantics, not a tag

The first artifact from this ticket should be a representation design table, not code.

For each current Value category record:

| Category | Payload bits | Metadata bits | Heap? | Behavior identity source | GC references? |
|---|---:|---:|---:|---|---:|
| Int | ... | ... | no | core Int | no |
| Float | ... | ... | no | core Float | no |
| ObjRef | ... | ... | yes | heap object/class/descriptor | yes |
| Data | ... | ... | current representation | descriptor | depends |
| wrappers | ... | ... | mixed | wrapper/base | depends |

Then evaluate compact-data candidates against RTO-010 DispatchKey requirements.

## The semantic question: value identity

Before inlining `Money`, verify whether Telos `data` values have object identity observable through:

- identity comparison operator;
- object IDs/debug APIs;
- weak references;
- reflection;
- hashing default.

If data semantics are structural/nominal value semantics, compact representation is straightforward conceptually. If identity leaks, eligibility must exclude identity-observable data or provide a semantic identity abstraction.

## Descriptor as central abstraction

A robust representation descriptor may contain:

```rust
struct RuntimeDataRepresentation {
    behavior_key/class,
    semantic_data_id,
    component_count,
    layout_kind: HeapSlots | InlineI64 | InlineBits | ...,
    gc_shape,
    component access descriptors,
}
```

Construction, component access, type test and reflection consult the same descriptor.

This is more scalable than special-casing one-field data in `Value::class`, constructor code, matcher, printer and reflection separately.

## Eligibility derivation

Compute compact eligibility once at data descriptor installation.

A conservative first rule might be:

```text
non-generic
immutable
exactly one component
component runtime representation == immediate Int/Bool/etc.
no identity semantics
no custom storage/reification requirement
```

Record the chosen layout in the descriptor.

The compiler should not guess layout independently; artifacts name semantic data, runtime installation chooses validated representation.

## Generic evidence strategy options

For future generic compact data, options include:

### Descriptor specialization

Create a distinct runtime descriptor for `FiscalAmount<USD>`, `FiscalAmount<EUR>`, etc., so the descriptor itself retains type identity.

Cost: descriptor cardinality.

### Side metadata/evidence handle

Compact payload carries an evidence/descriptor key in metadata.

Cost: metadata bits and possible registry lookup.

### Restrict compactness to closed non-generic data initially

Lowest risk and recommended first production slice.

The plan should explicitly choose the third until evidence shows generic data is necessary for benchmark value.

## Pattern matching/type tests

Audit match/type-test code that currently assumes data is heap-backed.

The descriptor API must support:

- classify nominal data identity;
- extract component;
- compare singleton/case where applicable.

A compact value should not be accidentally classified as primitive Int just because its payload is an integer.

This is where DispatchKey/behavior identity becomes important.

## Hash/equality

If data equality is derived structurally, compact and heap forms must hash/compare identically.

Differential test:

```text
force heap Money(100)
force compact Money(100)
assert ==, hash equality, map key interchangeability
```

Even if production never mixes representations, this test proves representation transparency.

## Artifact boundary

Artifacts should encode semantic data construction, not "inline i64 Money" as a permanent ABI unless the artifact schema intentionally includes representation choice.

Prefer:

```text
artifact DataConstructorId
 -> runtime descriptor install
 -> current VM chooses layout
```

This keeps future representation changes possible without changing source semantics.

## Memory accounting

Compact values should reduce guest heap object counts, but may increase descriptor tables.

Report both:

- heap objects/bytes eliminated;
- new descriptor metadata bytes;
- artifact/code size changes.

Do not claim memory improvement from object-count reduction alone.

## Interaction with escape analysis

RTO-009 is interpreter-level representation specialization. A future JIT may scalar-replace even multi-field data.

Design descriptors so native tiers can query field layout and materialize a heap/boxed value on deoptimization/reflection when needed.

Do not embed assumptions that only the interpreter can understand.
