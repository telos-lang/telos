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


## Current-source execution trace to eliminate

The present ordinary `invoke_at` sequence establishes a concrete baseline:

```rust
let receiver = self.unwrap_existential(...);
let receiver_class = receiver.class(self);
let selector_sym = callable.chunk.constants[selector_idx as usize].as_symbol().unwrap();
let layout = self.invocation_layout_for_selector(selector_sym, arity)?;
let source_range = callable.chunk.span_at(cache_ip);
let dispatch_world = self.capture_dispatch_world_for_send_site(source_range);
let send_site = callable.chunk.dispatch_send_site_at(cache_ip);
let (selector_base, _, kind) = decode_selector(self.resolve_symbol(selector_sym));
...
let cached = callable.chunk.caches[cache_ip]
    .get()
    .filter(|slot| slot.class == receiver_class
        && slot.version == dispatch_world.generation());
```

The important observation is ordering: the runtime has already reconstructed layout and selector kind before the ordinary cache can win.

A cached rest method also decodes the selector again to recover positionals and labels. RTO-002 should make this impossible for a fixed executable site.

## Recommended data-model refinement

Do not immediately replace `ExecutableSendSite`. Add a structurally focused record that can reference it.

For example:

```rust
pub struct ExecutableInvocationSite {
    pub selector_constant: u16,
    pub selector: Symbol, // runtime/reconstructed form if appropriate
    pub base: Symbol,
    pub layout: InvocationLayoutId,
    pub kind: ExecutableSignatureKind,
    pub boundary_site: u16,
    pub flags: ExecutableInvocationFlags,
}
```

And a chunk-level compact layout pool:

```rust
pub struct ExecutableInvocationLayout {
    pub positional: u16,
    pub labels_start: u32,
    pub labels_len: u16,
    pub setter_value: bool,
}
```

This is illustrative. Before implementing, inspect whether existing `InvocationLayout` can be shared cheaply via `Arc`/index without storing duplicate labels.

### Why a site ID is preferable to overloading `cache_ip`

Today several tables are indexed by instruction position. That is simple but can force dense side arrays or make only Invoke opcodes meaningful entries.

An explicit site ID can:

- give portable validation a bounded pool;
- let multiple specialized opcodes reuse the same structural site;
- avoid per-opcode dense metadata;
- make future JIT/deopt metadata clearer.

However, adding a site operand increases bytecode/artifact footprint. Measure the trade-off against the existing dense `cache_ip` convention before deciding.

## Artifact projection design

The portable form should contain structural data in a schema that can be validated independently of the VM interner.

Suggested portable fields:

```text
encoded selector identity
signature kind
positional count
ordered label strings/symbol refs
setter lane flag
send-site semantic reference
optional selected-target reference
```

During materialization:

1. intern selector/base/labels once;
2. build compact runtime layout;
3. validate encoded selector matches structural projection;
4. store site in `Chunk`.

Do not call the same selector decoder again at every invocation.

## Compiler implementation sequence

### Step 1 — build site from existing selector lowering

At bytecode emission time, the compiler already knows selector and arity. Construct the invocation site at the same point.

### Step 2 — attach site to Invoke

Choose either:

- `Invoke { arity, site }`; or
- keep selector operand and add site side table keyed by instruction.

Avoid having both independently mutable.

### Step 3 — artifact capture

Teach prototype capture to write the structured site.

### Step 4 — artifact validation

Validate:

- index ranges;
- arity;
- label uniqueness/order rules already required by selector semantics;
- setter lane;
- kind;
- consistency with encoded selector.

### Step 5 — VM migration

Replace calls to `invocation_layout_for_selector` and hot `decode_selector` with direct site reads.

### Step 6 — remove redundant hot helpers only after all executable producers migrate

Keep generic selector decode for dynamic sends, reflection, diagnostics and tests.

## Environment ordering opportunity

Current `invoke_at` can materialize type/conformance environments before the ordinary cache result is acted on.

After site restructuring, audit whether environment materialization can be delayed until the selected target is known and only when the target actually requires it.

Do not fold this silently into RTO-002 if it changes authority rules; record it as a measured sub-result or RTO-004 follow-up.

## Multi-path reuse

Design the site representation so it can also serve:

- trait-selected invocation;
- existential requirement invocation;
- exact bound callable activation;
- conditional invocation;
- rest fallback.

For example, the current existential path constructs a selector from a semantic requirement and then rebuilds layout. It should eventually consume the same prepared layout concept.

## Specific regression risks

1. Getter vs zero-arg method conflation.
2. Setter value accidentally counted as ordinary label/positional.
3. Subscript get/set losing distinct kind.
4. Rest fallback labels reordered.
5. Family gateway detection moved too early or too broadly.
6. Source span detached from the original instruction.
7. Checked `ExecutableSendSite` row mismatched after bytecode fusion.
8. Artifact source-free reconstruction producing different Symbol identities.
9. Cache arrays no longer aligned after superinstruction fusion.

Every one should have a focused test or validator assertion.

## Completion evidence example

A successful report should be able to say:

```text
pricingStressBatch:
  1,800,012 ordinary invokes
  1,799,990 IC hits
  selector decodes in Invoke hot path: before 1,800,012; after 0
  invocation layout builds: before 1,800,012; after 0
  call-site metadata bytes: +X
  artifact bytes: +Y%
  runtime median: A -> B
```

The exact counts are unknown today; this illustrates the required evidence shape.
