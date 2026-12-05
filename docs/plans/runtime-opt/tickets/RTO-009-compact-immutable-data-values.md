# RTO-009 — Eliminate immutable product materialization; compact residual values only if needed

Priority: **P1 for LANG005 P2 qualification; P2 for residual compact materialization**  
State: **OPEN — canonical scalar-replacement plan exists; compact Value representation evidence-gated**  
Primary workload: pricing.  
Existing owner: PERF004 value representation; coordinate RTO-010 metadata budget.

## Problem

Ecom pricing repeatedly constructs small immutable `data` values such as `Money(Int)`. The repository already owns the primary solution: LANG005.C1.P2 can keep non-escaping products virtual as scalar frame slots and materialize only at an escape boundary.

Therefore this ticket has two layers:

1. **P1:** qualify/complete canonical scalar replacement/allocation sinking for Ecom;
2. **P2:** only if materialized products remain a dominant cost, evaluate a more compact materialized representation.

The optimization target is "avoid aggregate materialization," not "put Money into Value metadata" specifically.

## Evidence gate

Before **compact materialized representation** work, RTO-001/RTO-011 must report:

- source Data construction count;
- LANG005 virtualized construction count;
- remaining materialization count;
- exact `Money`/Data heap allocation count;
- materialization reasons/escape boundaries;
- bytes allocated;
- survival rate;
- GC/allocation time;
- component-read frequency.

LANG005 P2 qualification itself can proceed earlier because it is already the canonical product-optimizer program.

## Representation budget audit — residual phase only

Scalar replacement does not require new `Value` bits.

Only if the residual compact-materialization phase chooses an inline Value representation must it coordinate with:

- current tags/wrappers;
- RTO-010 DispatchKey;
- existing immediate ADT/Data singleton encodings.

Do not consume metadata bits merely because `Money` has one field.

## Candidate strategies after scalar replacement

### A. Canonical LANG005 P2 virtualization — **first choice**

Keep the product logical/scalar and materialize through ProductLayout/ProductStorage only on escape.

Pros:

- removes aggregate allocation entirely;
- no Value metadata cost;
- canonical program already exists;
- prepares future escape analysis.

Cons:

- intraprocedural analysis cannot eliminate all call-boundary materializations.

### B. Inline payload + compact nominal descriptor key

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

### C. Dedicated compact-data immediate family

Add a Value tag whose payload identifies a compact-data entry/descriptor plus encoded payload where possible.

Pros: explicit representation class.  
Cons: payload partitioning and descriptor limits.

### D. Small-object arena/slab

Keep `Value` as handle but allocate eligible data in a denser arena with lower per-object cost.

Pros: less invasive to Value; supports more payload shapes.  
Cons: still allocation/GC/indirection; separate tracing/storage complexity.

### E. Interprocedural/JIT scalar replacement

Longer term, extend scalar replacement across inlined call boundaries in an optimizing tier.

For the current interpreter, strategy A is already selected by the canonical LANG005 program. Strategies B–D are residual alternatives only after measurement.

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
