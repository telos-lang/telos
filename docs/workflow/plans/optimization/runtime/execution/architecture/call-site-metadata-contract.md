# Executable invocation-site contract

## Goal

One hot ordinary invocation should have one prepared in-memory record containing:

- immutable call shape;
- existing send-boundary/environment references;
- mutable monomorphic cache.

The record is sparse: non-invoke bytecodes should not pay the full cache/site footprint.

## Current source facts

`Chunk` currently has:

```text
code: Vec<Bytecode>
caches: Vec<Cell<Option<InlineCache>>>       // one slot per instruction
gcaches: Vec<Cell<Option<GlobalCache>>>
send_sites: HashMap<ip, ExecutableSendSite>
resolved_call_environments: HashMap<ip, u16>
ExecutableSemanticPool
```

`invoke_at` currently decodes selector/layout before the IC.

Superinstruction fusion intentionally preserves instruction indices.

## Recommended representation

```rust
const NO_INVOKE_SITE: u32 = u32::MAX;

struct PreparedInvocationShape {
    selector: Symbol,
    base: Symbol,
    kind: PreparedSignatureKind,
    positional_count: u16,
    labels: Box<[Symbol]>,
    has_setter_value: bool,
}

struct ExecutableInvokeSite {
    shape: PreparedInvocationShape,
    boundary: Option<ExecutableSendSite>,
    call_environment: Option<u16>,
    cache: Cell<Option<InlineCache>>,
}

struct Chunk {
    code: Vec<Bytecode>,
    invoke_site_for_ip: Vec<u32>,
    invoke_sites: Vec<ExecutableInvokeSite>,
    // old dense caches removed
}
```

Names are illustrative; ownership is normative.

## Why instruction->site indexing is preferred

The runtime already owns call-related metadata by instruction index.

A compact parallel integer:

- is one bounds-checked indexed load;
- preserves fusion/source coordinates;
- avoids HashMap lookup;
- costs far less than one full IC Cell per instruction;
- needs no new bytecode operand.

A separate durable site ID is unnecessary for the first interpreter optimization.

## Source construction

The compiler creates the site when/finally after emitting an invocation.

Shape is decoded/constructed once while selector structure is available.

Boundary and call-environment authority remain the existing types; they are relocated into/referenced by the site rather than rediscovered from HashMaps each call.

## Artifact materialization

Do **not** duplicate prepared shape into the portable schema initially.

Existing durable data already contains:

- selector;
- arity/instruction kind;
- send-boundary rows;
- call-environment recipes.

Materialization:

1. validates/relocates those existing fields;
2. decodes selector once;
3. interns base/labels;
4. creates the in-memory prepared site;
5. initializes cache empty.

This satisfies source-free parity without a schema bump solely for derived data.

## Fusion

When an `Invoke` at `p+1` is fused into `p`:

```text
invoke_site_for_ip[p]     = invoke_site_for_ip[p+1]
invoke_site_for_ip[p+1]   = NO_INVOKE_SITE
```

There is one mutable cache/site, never two.

Any send/case metadata whose executable coordinate follows the invocation must retain current relocation invariants.

## Boundary ownership

The site should own/reference `ExecutableSendSite` so the hot path does not:

- HashMap lookup;
- clone the enum/Arc solely to discover its boundary.

Helpers should accept a borrowed boundary unless a continuation needs ownership.

## Environment ownership

Store a compact pool reference/none on the site.

Do not materialize an environment before a receiver/world guard that can already fail unless the environment is required for correct resolution.

## Warm ordinary path

```text
site = chunk.invoke_site(ip)
receiver = stack[...]
world = required DispatchWorld capture

gateway? -> classify from site.shape

ordinary:
  receiver key/class
  site.cache guard
  hit  -> selected activation using site shape/boundary
  miss -> canonical generic resolver using same site -> refill
```

No selector parsing/label allocation.

## Rest path

The site contains caller positional/label shape.

A cached rest method validates its declaration against that prepared caller shape; it does not decode the caller selector again.

## Family path

The call gateway's method/getter/setter/subscript classification comes from the prepared site.

An escaping exact Family may own an `Arc<PreparedInvocationShape>` at acquisition. It cannot borrow a Chunk-local record whose lifetime may not match the Family.

## Selected targets

opt.call.statically-selected-direct-invoke target identity remains a separate executable pool.

A direct instruction logically combines:

```text
prepared invocation site
+
selected executable callable target
```

Do not put every possible target category into the ordinary site record merely for convenience.

## DispatchKey

If opt.runtime.dispatch-key-inline-cache-guard lands, `InlineCache` inside the sparse site uses `DispatchKey` rather than ClassId.

UNKNOWN-key Values retain class derivation/fallback.

## Validation

Because prepared shape is derived rather than independently serialized, there is no selector-vs-shape portable consistency problem in the first version.

Admission still validates:

- selector operand domain;
- arity;
- boundary row ownership;
- environment recipe ownership;
- selected-target reference ownership where applicable.

## Future native tier

A native tier may assign a stable deopt/profile coordinate to the bytecode IP + invoke-site index.

That future requirement does not justify a new portable invocation-site identity today.
