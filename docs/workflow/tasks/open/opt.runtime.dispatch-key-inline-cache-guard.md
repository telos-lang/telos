---
ticket_code: T0076
---

# opt.runtime.dispatch-key-inline-cache-guard — Add DispatchKey without stealing current Some-specialization metadata

Priority: **P1–P2 / enabling**  
State: **OPEN**
Depends on: opt.runtime.ecom-attribution; preferably after opt.call.predecoded-call-sites removes larger call-site work.  
Canonical owner: PERF004.C1 DispatchKey program.

## Critical current-state correction

The existing PERF004 DispatchKey document assumes `Value.meta` bits 40–63 are reserved.

That assumption is stale on the current branch.

Current `telos-core/src/value/repr.rs` uses:

```text
meta bits  0..=7   ValueTag
meta bits  8..=39  Some depth
meta bits 40..=63  SPEC_MASK: Some specialization
reserved bits       none
```

`without_some_wrappers` clears both depth and specialization.

Therefore opt.runtime.dispatch-key-inline-cache-guard must amend/reconcile PERF004 before implementation. It may not simply allocate the upper 24 bits unconditionally.

## Problem

Warm ordinary send currently computes:

```rust
receiver_class = receiver.class(self)
```

before probing:

```rust
InlineCache {
    class: ClassId,
    method: ObjRef,
    version: u64,
}
```

For heap values this can require SlotMap lookup, Object discrimination and descriptor lookup simply to test whether the monomorphic cache hits.

A compact behavior token is still the right optimization, but its storage must coexist with Some specialization.

## Recommended solution — normative

Use the 24-bit `SPEC_MASK` field as a **depth-discriminated union**:

```text
some_depth > 0:
    bits 40..63 = existing Some specialization

some_depth == 0:
    bits 40..63 = optional DispatchKey
```

Key value 0 means `UNKNOWN` / not embedded.

This keeps `Value` at 16 bytes and preserves the existing wrapper representation.

## DispatchKey contract

`DispatchKey` is:

- VM-local;
- nonzero when assigned;
- unique for one effective runtime behavior identity;
- monotonically allocated;
- never reused during the VM lifetime;
- not a ClassId truncation;
- not a method/world epoch;
- not portable artifact identity.

Use a 24-bit checked namespace and fail cleanly on exhaustion.

ClassId remains the reflection/hierarchy authority.

## Wrapper rules

Because the same bits have two meanings, every wrapper transition must be explicit.

### Base -> Some

When wrapping an unwrapped value:

1. set depth;
2. clear embedded DispatchKey bits;
3. write Some specialization if one is present.

A base key must never be misread as a Some specialization.

### Some -> base

`without_some_wrappers` already clears depth + specialization.

The unwrapped result therefore has `DispatchKey::UNKNOWN`.

That is correct. Dispatch can derive/cache the key lazily on the next send.

Do not attempt to preserve both a 24-bit base key and 24-bit Some specialization in the same `Value` in the first implementation.

### Effective key of wrapped values

A wrapped `Some` has the well-known wrapper behavior key derived from its wrapper state/core class, not from the SPEC field.

The SPEC field remains type-specialization data while wrapped.

## Key access API

Conceptually:

```rust
fn embedded_dispatch_key(self) -> Option<DispatchKey>
fn dispatch_key_fast(self, core_keys: &CoreDispatchKeys) -> Option<DispatchKey>
fn with_dispatch_key(self, key: DispatchKey) -> Self
```

Rules:

- wrapped Some -> fixed Some behavior key;
- immediate Int/Float/Symbol/etc. -> fixed well-known key derived from tag; no bits required;
- unwrapped Obj/DataSingleton/AdtSingleton -> embedded key if present;
- UNKNOWN -> caller must use slow `Value::class(vm)` and obtain authoritative class key.

Avoid making `Value::dispatch_key` require `&mut VM`; keep the fast accessor representation-local.

## Class/key ownership

Add `DispatchKey` to the runtime behavior/class descriptor authority.

One VM allocator owns dynamic key assignment.

Assign well-known keys to primordial behavior classes during bootstrap, then monotonically allocate dynamic behavior keys.

Data/ADT descriptors use the key of their `behavior_class`; they do not invent separate keys unless their runtime behavior is actually distinct.

## Object publication

Current `Value::obj(ObjRef)` often lacks behavior information.

Do not make a flag-day migration mandatory.

Add keyed publication APIs where the constructor knows the behavior:

```text
Value::obj_with_dispatch_key(...)
Value::data_singleton_with_key(...)
...
```

and permit UNKNOWN as a correct slow-path state.

Migrate high-frequency guest-visible object construction paths incrementally.

A send on UNKNOWN:

1. derives `ClassId` via existing `Value::class`;
2. obtains authoritative class DispatchKey;
3. uses that key for the current cache comparison/fill.

The copied Value itself does not have to be mutated in place for correctness.

## Inline cache

After the key substrate is correct:

```rust
struct InlineCache {
    dispatch_key: DispatchKey,
    method: ObjRef,
    version: u64,
}
```

Warm keyed hit:

```text
receiver.dispatch_key_fast()
 -> integer key compare
 -> generation compare
 -> cached method
```

No `Value::class`.

UNKNOWN receiver:

```text
slow Value::class
 -> authoritative class key
 -> normal lookup/cache refill
```

This permits gradual construction-site migration.

opt.call.predecoded-call-sites may move this cache into sparse `ExecutableInvokeSite`; opt.runtime.dispatch-key-inline-cache-guard should target that location if opt.call.predecoded-call-sites lands first.

## Semantic sameness — mandatory correction

Current `Value::same_bits` compares both representation words exactly and is used by `===`-related semantics.

DispatchKey is optimization metadata and must **not change user-visible sameness**.

Therefore change sameness logic so:

- when `some_depth == 0`, DispatchKey bits are masked before representation sameness comparison;
- when `some_depth > 0`, bits 40–63 remain Some specialization and retain whatever semantic role the current wrapper contract gives them.

Similarly audit:

- semantic equality;
- Hash;
- rendering;
- raw-word debug helpers;
- artifact constant capture.

Current `PartialEq`/`Hash` already largely ignore SPEC for base values, but do not assume every consumer does.

Two otherwise identical Values, one keyed and one UNKNOWN, must behave identically to guest code.

## Artifact boundary

DispatchKey is never durable.

Artifact capture of an immediate/runtime Value must not turn the VM-local key into stable identity.

Loaded values receive keys from the fresh VM's behavior registry or remain UNKNOWN until publication/dispatch.

## Cross-representation invariants

When behavior is the same, key is the same:

- immediate Int and heap LargeInt;
- Data singleton and positive-arity Data of same behavior class;
- ADT singleton/case where runtime behavior class is the same;
- multiple objects of one user class.

Class objects use their metaclass behavior key, not their instance behavior key.

## Implementation sequence

### opt.runtime.dispatch-key-inline-cache-guard (slice A) — amend PERF004 + key allocator/class rows

No Value/IC change.

### opt.runtime.dispatch-key-inline-cache-guard (slice B) — depth-discriminated SPEC field APIs

Add key encode/decode and wrapper transition tests. Keep dispatch unchanged.

### opt.runtime.dispatch-key-inline-cache-guard (slice C) — semantic-metadata masking

Fix `same_bits`/semantic-sameness and audit equality/hash/artifact behavior before any key is guest-visible.

### opt.runtime.dispatch-key-inline-cache-guard (slice D) — keyed high-frequency construction paths

Populate keys where behavior is already known.

### opt.runtime.dispatch-key-inline-cache-guard (slice E) — switch invoke-site IC guard

Use DispatchKey on keyed values; UNKNOWN falls back to current class derivation.

### opt.runtime.dispatch-key-inline-cache-guard (slice F) — broaden publication coverage

Only as measurements justify.

## Structural acceptance

For a keyed warm receiver:

```text
Value::class(vm) for IC guard -> 0
heap lookup for IC guard      -> 0
DispatchKey extraction        -> 1
world generation compare      -> 1
```

For UNKNOWN receivers, correctness remains identical with the slow class path.

## Correctness tests

- Value remains 16 bytes;
- Some specialization survives nesting;
- wrapping a keyed value does not reinterpret key as specialization;
- unwrapping yields semantically identical UNKNOWN-key base;
- keyed vs UNKNOWN `===` is identical;
- keyed vs UNKNOWN equality/hash identical;
- dynamic classes/metaclasses;
- Int immediate/LargeInt;
- Data/ADT singleton and heap forms;
- GC;
- world invalidation;
- route heads;
- source-free artifact;
- tiny allocator-limit key exhaustion test.

## Stop conditions

- Do not use bits 40–63 unconditionally.
- Do not widen Value.
- Do not truncate ClassId/ObjRef.
- Do not require every object construction path to migrate before the IC can use keys.
- If opt.call.predecoded-call-sites plus profiling makes class derivation negligible, re-rank before undertaking the broad publication migration.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Dispatch-world capture and exact Family authority already preserve binding/access identity. The proposed key/guard must account for live replacement and captured generations. Verify actual cache behavior before changing representation.

Source anchors: `telos-core/src/vm/send.rs::acquire_exact_family_authority, activate_acquired_exact_family`; `telos-core/src/vm/dispatch_world.rs`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
