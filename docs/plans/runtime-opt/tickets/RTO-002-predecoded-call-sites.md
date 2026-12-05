# RTO-002 — Predecode executable call-site shape

Priority: **P0–P1**  
State: **OPEN**  
Depends on: RTO-001 for magnitude; design is source-supported independently.  
Existing owners: OPT-011, PERF002, executable artifact lowering.

## Problem

The ordinary send path already has a monomorphic inline cache, but the cache does not eliminate all work that precedes it.

At the current `vm/dispatch.rs::invoke_at` seam the runtime:

- computes receiver behavior identity;
- loads the selector symbol from constants;
- calls `invocation_layout_for_selector`;
- captures dispatch-world state;
- reads executable send-site metadata;
- calls `decode_selector` to identify base/kind for Family handling;
- may build labels/layout structures again for rest fallback.

This means a warm cache-hit call can still pay selector parsing and invocation-shape construction that are invariant for the call site.

## Architectural direction

Represent executable call shape once during lowering/admission.

Do **not** introduce a second semantic definition of argument lanes. Reuse or compactly project the existing authorities:

- `ExecutableSendSite` in `telos-core/src/chunk.rs`;
- `InvocationLayout` in `telos-core/src/method/object.rs`;
- selector structure from `telos_common::selector::Selector`;
- portable executable call-site/prototype metadata;
- existing exact invocation targets in semantic lowering.

A candidate runtime record:

```rust
struct ExecutableInvocationSite {
    selector: Symbol,
    base: Symbol,
    layout: ExecutableInvocationLayout,
    kind: SignatureKindCompact,
    send_site: ExecutableSendSiteId,
    flags: InvocationSiteFlags,
}
```

The exact type names should follow existing artifact conventions.

## Required facts to precompute

At minimum:

- selector symbol;
- named base or subscript classification;
- method/getter/setter/subscript kind;
- structural positional count;
- label symbols in physical order;
- setter-value presence;
- physical arity where fixed;
- rest-family eligibility;
- Family gateway eligibility for `call` / getter forms;
- proven/checked/unrecorded send boundary;
- link to existing call-environment recipe;
- optional selected target metadata used by RTO-004.

## Storage design

Prefer chunk-owned dense metadata indexed by an explicit site ID or instruction-local ordinal.

Avoid:

- VM-global hash maps keyed by source range;
- reparsing encoded selector strings during artifact load and again during execution;
- allocating one boxed label list per invocation;
- duplicating full `ExecutableSendSite` payload in every instruction if a shared pool already exists.

If labels must be stored separately, use a chunk-level compact label pool and `start + count` references.

## Lowering changes

Audit all producers of `Bytecode::Invoke`, specialized invoke forms and artifact prototypes.

Likely files:

- `telos-core/src/compiler/lib/`;
- `telos-core/src/modules/semantic_lowering/`;
- `telos-core/src/chunk.rs`;
- `telos-compiler-artifact` executable prototype schema/validation;
- artifact capture/relocation code.

For source-compiled and loaded-artifact execution, the same structured site must result. Do not create an optimization that only works when running directly from source.

## VM migration

Refactor `invoke_at` to consume the structured site:

```text
site = callable.chunk.invocation_site(site_id)
receiver = stack[receiver_idx]
...
```

The warm path should not call `decode_selector` or allocate label storage.

Slow paths may still use encoded selector text for diagnostics, reflection, dNU message construction or dynamic selector operations.

Rest fallback should consume the predecoded base/labels rather than decode again.

## Compatibility

If the artifact wire schema changes:

- bump/extend the executable schema deliberately;
- validate site indices, label ranges, arity/kind consistency, selector equivalence and recipe references;
- reject malformed sites before execution;
- preserve source spans and cache-site ownership;
- retain old-version migration only if project artifact compatibility policy requires it.

## Invariants

- Getter and zero-argument method remain distinct.
- Setter value is a separate physical lane.
- Label order is exact and not canonicalized in a way that changes invocation semantics.
- Rest-family matching sees the same structural positionals/labels.
- Dynamic `perform`/runtime-computed selectors still use the generic dynamic path.
- dNU receives the original selector identity.
- Family wildcard/pattern semantics are unchanged.
- Checked call-site contracts remain attached to the exact source executable site.

## Verification

Focused differential tests:

- positional method;
- labeled method with reordered-label rejection;
- getter vs method;
- setter;
- subscript get/set;
- rest positional/labeled/split/complete;
- exact ordinary cache hit;
- cache miss then hit;
- dNU;
- private/protected access;
- interception;
- checked/proven boundary;
- source-denied loaded artifact.

Structural gate:

```text
after warmup on an ordinary fixed call:
  selector_decode_count == 0
  invocation_layout_build_count == 0
  label_copy_count == 0
```

for each repeated invocation.

## Expected effect

This ticket removes invariant semantic reconstruction from every call. Its benefit should compound with RTO-004/RTO-005 because direct and bound calls can consume the same site record.

Do not promise a percentage before RTO-001. If Ecom shows few calls or zero layout allocations, narrow the implementation to the proven hot subpaths.
