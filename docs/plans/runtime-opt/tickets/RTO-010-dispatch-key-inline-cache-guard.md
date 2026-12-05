# RTO-010 — Use a compact DispatchKey for warm inline-cache guards

Priority: **P1–P2**  
State: **OPEN — existing design already available**  
Existing authority: `docs/implementation/PERF004-value-representation/PERF004.C1-object-value-dispatch-key/PERF004.C1.P1-dispatch-key-in-value-performance.md`  
Depends on: RTO-001 re-ranking; coordinate RTO-009 Value metadata budget.

## Problem

Ordinary monomorphic inline caches remove repeated hierarchy lookup, but the warm path still needs receiver behavior identity. For heap values `Value::class(vm)` can require:

- ObjRef decode;
- heap SlotMap lookup;
- `Object` variant match;
- instance/class/descriptor lookup;
- ADT/Data registry lookup.

A cache hit should ideally need only a compact equality token.

## Do not redesign from scratch

The existing PERF004 DispatchKey analysis already defines the intended abstraction:

> a compact, stable, VM-local identity for one runtime behavior class, used to guard dispatch caches.

RTO-010 should execute/revalidate that design against the current Value/wrapper layout rather than invent another class key.

Key requirements from that design remain:

- injective mapping from live runtime behavior class identity to key;
- no truncation of `ClassId`;
- no key reuse within one VM;
- key is behavior identity, not method-table epoch;
- method/world invalidation remains a separate version/authority check;
- wrapper effective behavior may override base-value key while preserving the underlying key.

## Current integration points

- `telos-core/src/value/repr.rs`: metadata bit allocation;
- `telos-core/src/value/mod.rs::Value::class`;
- every Value construction path;
- heap object -> Value wrapping;
- ADT/Data singleton and heap representations;
- Option/native unary wrappers;
- `telos-core/src/chunk.rs::InlineCache`;
- `vm/dispatch.rs::invoke_at` probe/refill;
- bootstrap class/descriptor allocation.

## Fast path target

```rust
let receiver_key = receiver.dispatch_key(self?);
let cached = site_cache
    .filter(|entry| {
        entry.dispatch_key == receiver_key
            && entry.world_generation == captured_generation
    });
```

The strongest implementation has no heap read on the guard.

Whether `dispatch_key()` needs `VM` depends on final immediate/wrapper representation. The existing design prefers embedding enough information in Value metadata.

## Metadata coordination

RTO-009 may also want compact descriptor metadata. Before either implementation, publish a single Value metadata allocation table covering:

- tag;
- Option/Result/unary wrapper state;
- DispatchKey;
- compact-data representation bits, if any;
- reserved future bits.

Do not land two independent bit allocations.

## Bootstrap and dynamic classes

Assign keys monotonically.

Core behavior classes may use fixed well-known keys if bootstrap can prove stable mapping.

Dynamically created classes receive fresh keys. Exhaustion must fail explicitly; never wrap/reuse.

A class method redefinition does **not** change the key. Dispatch-world/version invalidates the cached method separately.

## Representation equivalence

The same semantic behavior class must produce the same effective key across physical representations:

- immediate Int and heap LargeInt -> Int behavior key;
- singleton and heap form of same ADT/data behavior where semantics say behavior identity is same;
- wrapper outer behavior -> wrapper key;
- unwrapped base -> original base key.

Tests must explicitly cover these pairs.

## GC and lifetime

Because keys are never reused within a VM, collecting a class/object cannot cause an old cache entry to match a different future class. Cache entries that retain method handles still follow existing GC/world rooting rules.

Do not make DispatchKey itself a GC root.

## Measurement

RTO-001 should quantify:

- ordinary IC hits;
- `Value::class` calls on cache hits;
- profile share of class derivation.

If the current share is low, implementation may remain P2. The architectural cleanup still enables later PIC/direct dispatch work, but complexity must remain modest.

## Verification

- all immediate primitive classes;
- ordinary instances;
- class objects/metaclasses;
- ADT singleton/case;
- Data singleton/heap object;
- LargeInt;
- Some/Result/unary wrappers;
- existential wrapper;
- class creation/redefinition;
- old inline cache after world publication;
- key namespace exhaustion boundary in a synthetic unit test.

Structural gate:

- warm ordinary cache hit performs zero general `Value::class(vm)` calls.

Performance:

- bare send;
- object-heavy monomorphic send;
- Ecom pricing/fiscal after RTO-002 to avoid attributing selector work to this ticket.

## Acceptance

Land only under the existing PERF004 representation contract and with a single coordinated metadata layout. Record whether the measured whole-workload benefit is low-single-digit, larger, or neutral; do not inherit historical percentages as current evidence.


## Reconcile the existing PERF004 design with current Value code

Before implementation, re-audit `telos-core/src/value/repr.rs` because the earlier DispatchKey proposal was written against a specific metadata layout.

Produce a table:

```text
bits 0..?
  tag
bits ?..?
  wrapper/option metadata
bits ?..?
  currently reserved
payload interpretation by tag
```

Then allocate DispatchKey width based on actual maximum live behavior identities, not convenience.

If 24 bits remains available, document the maximum ~16.7M-key namespace and explicit exhaustion behavior. If layout changed, revise the proposal.

## Key assignment ownership

There should be one VM authority:

```rust
struct DispatchKeyAllocator {
    next: ...
}
```

Key assignment occurs when a behavior class/descriptor is installed.

Map:

- primitive built-ins;
- dynamic classes;
- metaclasses/class objects;
- Data descriptors;
- ADT variants/cases if behavior differs;
- wrappers.

Do not assign keys opportunistically at `Value` construction; that would require lookup and defeat the point.

## Immediate values

Immediate primitives can embed fixed well-known keys.

For heap LargeInt, Value should still expose Int behavior key without looking up the object if metadata can retain it.

This is an important test because numeric values cross immediate/heap representation at overflow.

## Object references

A general `Value::obj(id)` constructor currently may know only ObjRef, not behavior key.

To avoid heap lookup on every send, the key must be available when the Value is created.

Options:

1. encode key into Value alongside ObjRef;
2. encode behavior key in ObjRef/slot metadata accessible without object variant lookup;
3. use specialized Value constructors for behavior-bearing object categories.

Audit every `Value::obj` call site before selecting the design. A partial migration that silently uses UNKNOWN keys and falls back to `class(vm)` can preserve correctness but dilute performance; measure fallback frequency.

## Wrapper semantics

For wrappers such as Option/Existential:

- effective dispatch behavior may be wrapper behavior;
- underlying base value still needs recovery;
- unwrapping should restore original key.

Define APIs explicitly:

```rust
value.dispatch_key()
value.base_dispatch_key()
value.with_dispatch_key(...)
value.wrap_with_effective_dispatch_key(...)
```

Names should match existing PERF004 proposal/current style.

## Inline cache shape

Current cache:

```rust
InlineCache {
    class: ClassId,
    method: ObjRef,
    version: u64,
}
```

Potential target:

```rust
InlineCache {
    key: DispatchKey,
    method: ObjRef,
    version: u64,
}
```

Keep `version` separate.

If miss handling still needs `ClassId`, derive it only on miss:

```text
key guard hit -> no class lookup
key guard miss -> receiver.class(vm) -> generic lookup
```

This is the core win.

## Cache refill correctness

When generic lookup resolves receiver class and method:

- obtain the class's authoritative DispatchKey;
- populate cache with key + world generation;
- never derive key by truncating/transmuting ClassId.

Route heads retain existing special treatment.

## Key exhaustion

Even if practically unreachable, define behavior:

- VM construction/install returns typed/internal resource error;
- never wrap to zero;
- never reuse collected class key.

Add a test with an artificially tiny key width/allocator limit rather than allocating millions of classes.

## Performance interpretation

DispatchKey is likely an enabling optimization more than the largest standalone Ecom win.

It becomes more valuable after RTO-002 removes selector/layout work because then class derivation represents a larger fraction of the remaining warm-send prefix.

Therefore benchmark it in that order and do not reject it solely because pre-RTO-002 whole-program gain is small.
