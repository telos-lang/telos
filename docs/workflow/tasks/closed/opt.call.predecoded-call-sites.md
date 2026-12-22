---
ticket_code: T0068
---

# opt.call.predecoded-call-sites — Build sparse prepared invocation sites and remove warm-call reconstruction

Priority: **P0–P1**  
State: **CLOSED / MEASURED_VERIFIED — [achieved log](../../logs/opt/2026-12-06-runtime-prepared-invoke-sites.md), [rank 9](../../logs/planning/optimization/program/evidence/post-weave/rank-09-opt.call.predecoded-call-sites-slice-a.md), [rank 10](../../logs/planning/optimization/program/evidence/post-weave/rank-10-opt.call.predecoded-call-sites-slices-bcd.md)**\
Primary workloads: pricing and fiscal; broadly applicable to all sends.  
Depends on: opt.runtime.ecom-attribution for before/after counters.  
Canonical owners: PERF002 inline caches, executable artifact/materialization architecture.

## Problem

A warm monomorphic `Invoke` is not currently a minimal operation.

`VM::invoke_at` performs immutable site work before the ordinary inline cache can win:

```text
receiver.class(self)
selector constant lookup
invocation_layout_for_selector(selector, arity)
source range
dispatch-world capture
dispatch_send_site_at(ip)        // HashMap + clone
decode_selector(selector text)
Family/subscript classification
optional environment work
ordinary IC probe
```

A cached rest-method path decodes the selector again to reconstruct positional/label lanes.

The selector shape, call kind, label order and send-boundary classification are properties of the executable call site. They should not be reconstructed per invocation.

There is a second issue: `Chunk::caches` currently allocates one `Cell<Option<InlineCache>>` for **every bytecode instruction**, even though only invocation sites use it. Historical audit measured that cell at 24 bytes.

## Recommended solution — normative

Replace the dense per-instruction invocation cache array with a **sparse invoke-site pool plus a compact instruction→site index**, and store prepared immutable call shape beside the mutable IC.

Do not add a new bytecode operand or durable artifact site ID in the first implementation.

### Chunk representation

Conceptually:

```rust
const NO_INVOKE_SITE: u32 = u32::MAX;

struct PreparedInvocationShape {
    base: Symbol,
    kind: PreparedSignatureKind,
    positional_count: u16,
    labels: Box<[Symbol]>,
    has_setter_value: bool,
}

struct ExecutableInvokeSite {
    selector: Symbol,
    shape: PreparedInvocationShape,

    // Existing semantic authority, moved/referenced here.
    boundary: Option<ExecutableSendSite>,
    call_environment: Option<u16>,

    // VM-local mutable state.
    cache: Cell<Option<InlineCache>>,
}

struct Chunk {
    code: Vec<Bytecode>,

    // Parallel to code; 4 bytes/instruction, sentinel for non-invokes.
    invoke_site_for_ip: Vec<u32>,
    invoke_sites: Vec<ExecutableInvokeSite>,

    // remove the old dense caches Vec<Cell<Option<InlineCache>>>
    ...
}
```

If the project prefers a compact newtype over raw `u32`, use it. Do not force `u16` unless the compiler already guarantees fewer than 65,535 invocation sites per chunk.

### Why this is preferred

It simultaneously:

1. moves selector/layout decoding out of the hot path;
2. removes the per-instruction 24-byte inline-cache slot for non-invokes;
3. gives every invocation one natural home for boundary/environment/cache metadata;
4. preserves current instruction-index ownership used throughout `Chunk`;
5. avoids widening `Bytecode`;
6. requires no new portable semantic identity because shape is derivable from existing durable selector + instruction operands.

## Preparation and artifact strategy

### Source compilation

At call emission/finalization, create one `ExecutableInvokeSite` from the already-known selector and arity.

Intern label Symbols once.

Do not retain owned selector strings.

### Source-free artifact materialization

**Do not add duplicate portable selector-shape fields in the first version.**

The portable instruction already contains the selector/arity information from which the shape is deterministically derivable.

During materialization:

1. validate/relocate selector as today;
2. decode it **once**;
3. intern base/label Symbols;
4. construct the prepared site;
5. attach relocated `ExecutableSendSite` and call-environment recipe references;
6. initialize cache empty.

This avoids an artifact schema bump solely for redundant derived data.

If future native tiers need a durable stable site identity, add that later; it is not required to remove current interpreter overhead.

## Hot `invoke_at` target

The fixed ordinary path should become approximately:

```text
site = chunk.invoke_site(cache_ip)
receiver = unwrap existential
dispatch world = capture/read required authority

Family gateway?
  use site.shape.kind/base without decode

ordinary:
  receiver behavior guard
  site.cache probe
  hit -> selected activation using prepared shape
  miss -> generic resolver using prepared shape -> refill
```

No successful fixed warm call should execute:

- `decode_selector`;
- `invocation_layout_for_selector`;
- label `Vec` construction;
- `send_sites` HashMap lookup;
- `ExecutableSendSite` clone merely to discover the boundary.

## Boundary API cleanup

Current `dispatch_send_site_at` clones the enum; checked rows contain an `Arc`.

The prepared site should own or reference the boundary once.

Prefer changing activation/dispatch helpers to accept:

```rust
Option<&ExecutableSendSite>
```

where ownership is unnecessary.

Clone only when a continuation/interception object must retain the site beyond the current call.

Do not move checked-boundary logic out of the semantic path; only remove repeated lookup/clone.

## Rest calls

Prepared shape already contains:

- positional count;
- ordered labels;
- call kind.

On a cached rest-method hit, use those fields directly.

The rest declaration still validates its own `RestLayout`; opt.call.predecoded-call-sites only removes reconstruction of the **caller** shape.

## Family gateways

The `call`, getter and subscript Family gateways currently rely on decoded base/kind.

Use prepared site fields for classification.

opt.call.bound-exact-call-fast-path will separately optimize the target selection of an exact live Family.

## Superinstruction fusion

`Chunk::fuse_superinstructions` deliberately keeps instruction indices stable.

When `GetLocal/Constant + Invoke` fuses:

1. move/copy the invocation-site index from the original `Invoke` IP to the fused IP;
2. clear the dead Invoke's site index;
3. preserve source range/case provenance rules already handled by fusion;
4. never duplicate the mutable inline cache into two executable sites.

Add structural tests for this relocation.

## Miss path

opt.call.predecoded-call-sites must not create a second resolver.

On IC miss, use the existing:

- current/captured dispatch world;
- hierarchy lookup;
- route handling;
- rest fallback;
- dNU;
- interception;
- checked boundary;
- environment materialization.

The miss path receives the prepared shape rather than re-decoding selector text.

## Implementation sequence

### opt.call.predecoded-call-sites (slice A) — sparse invoke-site pool

Move `InlineCache` out of dense `Chunk::caches` and prove fusion/indexing correctness. Keep existing selector decoding temporarily.

### opt.call.predecoded-call-sites (slice B) — prepared shape

Populate `PreparedInvocationShape` and remove hot `invocation_layout_for_selector` / `decode_selector` calls.

### opt.call.predecoded-call-sites (slice C) — boundary/environment consolidation

Attach existing send-boundary/environment references to the prepared site and remove hot HashMap lookup/cloning.

### opt.call.predecoded-call-sites (slice D) — exact Family/rest consumers

Convert rest and Family gateway shape checks to the prepared shape.

Each slice should be separately benchmarkable.

## Correctness matrix

Cover:

- fixed positional method;
- labeled method;
- getter versus zero-argument method;
- setter;
- subscript get/set;
- rest method;
- dNU;
- route head;
- checked send argument/result boundary;
- interception;
- call environment;
- existential receiver;
- live Family call gateway;
- source-free artifact load;
- fused `InvokeLocal` / `InvokeConst`;
- malformed artifact selector/instruction combinations.

## Structural acceptance

For repeated fixed warm calls:

```text
selector decode / call                  -> 0
InvocationLayout construction / call    -> 0
label allocation / call                 -> 0
send_sites HashMap lookup / call         -> 0
ordinary IC semantic hit/miss behavior   -> unchanged
```

Additionally measure chunk memory:

```text
old dense invocation-cache bytes
vs
invoke_site_for_ip + sparse invoke_sites
```

The representation should normally reduce code-side memory, not merely move runtime work.

## Stop conditions

- Do not serialize VM-local caches.
- Do not persist redundant selector-shape data unless materialization-time reconstruction proves materially expensive.
- Do not add a second lane model beside `InvocationLayout`; prepared shape is an executable representation of the same contract.
- If a proposed design increases `Bytecode` size, reject it unless a separate measured reason justifies the ABI cost.

## Plan ownership

[Plan](../../plans/optimization/runtime/execution/README.md) · [Ticket register](../../plans/optimization/runtime/execution/tickets/README.md)

## Planning links

- [optimization/runtime/execution/checkpoints/implementation-sequence.md](../../plans/optimization/runtime/execution/checkpoints/implementation-sequence.md)
