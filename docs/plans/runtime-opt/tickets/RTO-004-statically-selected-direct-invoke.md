# RTO-004 — Lower compiler-proven selected calls into guarded direct activation

Priority: **P0–P1**  
State: **OPEN**  
Depends on: RTO-002 structured call sites; runtime authority audit.  
Existing owners: typed dispatch, executable semantic lowering, PERF002.

## Problem

Telos semantic analysis and artifact metadata can already identify exact callable targets in several contexts, including trait-selected/requirement operations and executable invocation targets. Yet ordinary execution often re-enters a generic dispatch path that must rediscover or revalidate information already carried by the executable.

The type system should become an execution optimization asset.

## Scope

This ticket targets calls where the compiler/artifact can name an exact selected executable target under explicit authority.

It does **not** turn all calls into static calls. Genuinely dynamic sends remain ordinary `Invoke`.

Candidate existing structures to reuse:

- `ExecutableInvocationTarget` and related semantic-lowering records in `chunk.rs` imports;
- `Bytecode::InvokeTraitSelected`;
- `InvokeTraitRequirement` / case-trait variants;
- `ExecutableSendSite::Proven` / `Checked`;
- stable callable identities from `telos_type_meta`;
- dispatch-world capture/generation APIs.

## Target execution shape

Conceptually:

```rust
InvokeSelected {
    site: InvocationSiteId,
    target: ExecutableInvocationTargetId,
    environment: Option<CallEnvironmentRecipeId>,
}
```

Execution should:

1. use the already-evaluated receiver/argument stack window;
2. validate only the guard/authority needed for the selected target;
3. materialize required runtime type/conformance environment only when non-empty;
4. authorize access using existing selected-method authority;
5. enter the known primitive/closure/route target;
6. preserve checked-return/interception behavior specified by the call site.

It should not:

- decode selector text;
- walk the receiver hierarchy;
- perform an ordinary IC probe whose only purpose is to rediscover the exact target;
- reconstruct generic evidence that is already represented by a stable recipe.

## Authority and invalidation

The ticket must document, per selected target category:

- what makes the target exact;
- whether method redefinition can invalidate it;
- whether a captured historical dispatch world freezes it;
- whether an artifact-selected target is tied to a stable semantic callable identity but still requires current runtime method resolution;
- what happens across class replacement/reload.

Possible implementation choices:

### A. Frozen selected target

The executable retains the exact method handle/world lease. Invocation directly activates it. Suitable only where language semantics say the acquisition is historical/frozen.

### B. Guarded current-world target

Executable stores target identity plus generation/epoch. Guard succeeds while current behavior matches; miss resolves generically and may refresh.

### C. Stable semantic target resolved at install

Artifact identifies a stable callable; installation resolves it once to a runtime method handle under admitted authority.

Do not conflate these categories.

## Checked boundaries

A compiler-proven target is not automatically a proven caller contract.

If `ExecutableSendSite::Checked` requires dynamic argument/result enforcement, direct activation still executes those checks. RTO-004 removes target resolution, not caller-contract semantics.

Similarly, interception must remain observable when the spec says selected calls are interceptable.

## Runtime type environments

The current method-entry path can derive runtime generic/conformance environments when needed. Direct invocation should use call-site metadata to skip this machinery when:

- both environment IDs are statically known empty;
- selected target has no runtime environment requirement;
- no checked site needs environment-backed validation.

Where evidence is required, call the same canonical environment materializer. Do not invent a second inference algorithm for direct calls.

## Implementation plan

1. Inventory all call-site metadata that already names exact targets.
2. Classify each target by frozen/current/installed authority.
3. Extend RTO-002 site record with an optional selected target reference.
4. Add one direct activation path that delegates to existing `call_selected_method_at_site` after skipping lookup.
5. Measure remaining overhead.
6. Only then consider a more compact minimal-frame activation that bypasses additional empty checks.

## Verification

Tests must cover:

- selected closure method;
- selected primitive;
- generic selected method requiring environment;
- empty-environment method;
- checked caller boundary;
- interception;
- private/protected access;
- method/world mutation;
- old captured world vs current world;
- source-denied artifact;
- malformed target metadata rejected during admission;
- error/nonlocal return propagation.

Structural gate:

```text
selected direct call:
  ordinary hierarchy lookups == 0
  ordinary IC probes == 0
  selector decodes == 0
```

while canonical environment/checked-boundary counters remain when required.

## Expected payoff

Ecom uses precise nominal/generic APIs heavily. Even if the three initial benches are not dominated by selected trait calls, this optimization is strategically important: it ensures richer static typing can reduce runtime work instead of increasing metadata overhead.

Performance acceptance still requires measured benefit on at least one representative real or micro workload.


## Why the current executable semantic pool matters

The runtime already contains a strong precedent for this ticket.

`ExecutableTraitInvocationSpec` converts checker-level semantic selection into a runtime projection containing:

- selected callable/data component target;
- requirement identity and slot;
- requirement target map;
- antecedent slots;
- type bindings;
- optional call-environment recipe.

Its documentation explicitly says the VM should not retain checker search state.

That is precisely the architecture RTO-004 should extend: **semantic proof becomes compact executable target metadata, not repeated runtime proof search.**

## Candidate first target categories

Rank by implementation risk:

### 1. Existing trait-selected callable

Best initial candidate because runtime projection already names the selected `CallableId`.

Questions:

- how is `CallableId` resolved to installed `MethodObject`?
- can resolution be cached in the executable semantic pool?
- what world/version guard is required?

### 2. Data component target

Potentially combines RTO-004 and RTO-006: a selected trait requirement may resolve directly to a data component.

Prefer a shared direct-component primitive rather than synthesizing a fake method.

### 3. Associated invocation

`ExecutableSemanticPool.associated_targets` and `AssociatedTargetCache` already cache receiver/method/world version. Audit whether this path can supply the generic model for direct selected calls.

### 4. Ordinary nominal statically exact call

Potentially broadest payoff but may require new semantic lowering proof/product. Do this after existing exact-target categories are proven.

## Runtime target cache

If portable metadata names a stable semantic callable rather than a raw heap method, materialization can either:

- resolve once during artifact/module install; or
- lazily resolve into a `Cell<Option<ResolvedSelectedTarget>>`.

A lazy cache should store enough authority:

```rust
struct ResolvedSelectedTarget {
    method: ObjRef,
    world_version: u64,
    receiver_behavior: Option<DispatchKey/ClassId>,
}
```

Exact fields depend on target semantics.

Do not store an `ObjRef` without ensuring the method remains rooted for the cache lifetime.

## Activation reuse before new fast frame

The first implementation should bypass **resolution**, not rewrite **activation**.

That is:

```text
site -> selected target
     -> existing call_selected_method_at_site(...)
```

Measure.

Only if activation remains dominant should a later slice introduce a compact activation helper for common empty-environment/proven-boundary cases.

This staging makes correctness much easier to isolate.

## Empty environment optimization

Many exact calls may have:

- `RuntimeTypeEnvironmentId::EMPTY`;
- `RuntimeConformanceEnvironmentId::EMPTY`;
- no checked caller contract.

Represent this explicitly in site/target flags so the direct path can avoid:

- recipe lookup;
- environment interning;
- vector construction;
- merge.

But do not infer emptiness from "generic parameter count = 0" alone if trait/default evidence can still require runtime conformance slots.

## Interception and checked boundary matrix

For every direct-call category document:

| Property | Can direct path bypass? |
|---|---|
| method lookup | yes if target authority exact |
| access check | only if acquisition/site already authorizes it |
| interception | only if spec says this invocation category is non-interceptable |
| argument checked boundary | no when site is Checked |
| return checked boundary | no when site is Checked |
| runtime generic environment | no when target requires it |
| dispatch world capture | depends on target authority |
| dNU | irrelevant only when exact target authority guarantees existence |

Do not rely on a blanket "proven call" flag.

## Artifact/source-free requirement

The portable artifact must include enough stable target identity to reconstruct direct execution without source semantic DB.

A source-denied test should:

1. compile producer/consumer artifact;
2. remove provider source as existing project fixtures do;
3. load artifact;
4. execute direct-selected call;
5. verify no checker/source fallback is attempted.

## Malformed artifact cases

Add validator negatives for:

- target index out of range;
- target callable owner inconsistent with requirement;
- data component used where callable expected;
- recipe index from wrong pool;
- missing admitted runtime target;
- target/cache world version impossible if serialized (prefer not serializing mutable cache state).

## Performance decomposition

Measure separately:

```text
generic exact call:
  target resolution + activation

direct selected:
  guard + activation
```

If activation dominates, RTO-004 still succeeds structurally but points to RTO-007 or a later activation specialization.


## Existing direct-call architecture precedent: module `CallFunction`

The callable/module-function implementation plan already specifies the architecture RTO-004 needs for statically selected module functions:

```text
StableModuleRef + StableCallableRef
 -> executable target-pool entry
 -> materialized module object + exact Method
 -> compact CallFunction operand
 -> selected Method activation
```

Its required hot-path properties are also directly applicable:

```text
no selector lookup
no method-table lookup
no Family creation
no per-call heap allocation
no argument vector solely for activation
```

RTO-004 should reuse the target-pool/materialized-target abstraction if that implementation exists at landing time.

If `CallFunction` has not landed, design the shared target representation so the module-function program and RTO-004 can converge on one mechanism.

## Stable identity rule

Portable direct targets should use stable semantic identity, never:

- raw `ObjRef`;
- runtime method table index;
- current ClassId alone;
- source text/name lookup.

The artifact/materializer resolves stable identity into VM-local handles.

This follows existing artifact architecture and lets source-free execution use the same direct path.

## Generalized direct-target categories

A shared executable target layer should be capable of representing at least:

```text
ModuleFunctionTarget
TraitSelectedCallableTarget
AssociatedCallableTarget
ConditionalFallbackTarget
possibly ordinary statically exact callable target later
```

Do not force DataComponent into the callable target shape. Data components use RTO-006's projection path.

## Activation API goal

The runtime should converge on one explicit selected activation seam:

```rust
activate_selected_method(
    receiver,
    method_or_frozen_binding,
    invocation_shape,
    source_range,
    caller_authority,
    type_environment,
    conformance_environment,
    boundary,
)
```

The exact API can differ. The important property is that lookup and activation are separate.

Ordinary IC hits, `CallFunction`, selected trait calls and exact bound methods should eventually reuse this activation seam.

## Resolution cache lifecycle

A portable exact target may be materialized:

### Eagerly

At artifact/module installation:

```text
StableCallableRef -> Method ObjRef
```

Advantages:

- no first-call resolution cost;
- validation can fail before execution.

### Lazily

Store stable target plus a per-VM cache.

Advantages:

- avoids installation work for never-used targets;
- supports runtime dependencies that only exist after initialization.

Choose per target category. Do not force one policy globally.

In either case, mutable cache state is not serialized.

## World semantics classification

Before adding a target category, classify it:

| Target | Current-world live? | Frozen capture? | Guard |
|---|---:|---:|---|
| module function in closed module | likely stable after install | no | installation/module authority |
| associated exact current invocation | depends on semantics | maybe live | world version/target cache |
| trait-selected callable | may preserve override behavior | often live | dispatch/world authority |
| BoundMethod | no current-world relookup | yes | frozen binding roots |
| Family exact | yes, live selector capability | no | current world + exact authority |

RTO-004 should not use one generic "exact target" flag for all of these.

## Selected direct call does not imply no runtime checks

A direct target can still require:

- checked argument contract;
- checked result contract;
- access/viewer provenance;
- runtime type environment;
- conformance environment;
- route-arm selection;
- interception if that category remains interceptable.

The optimization removes **target discovery**, then measures what remains.

## Recommended first implementation

Prefer an already-existing runtime projection such as `ExecutableTraitInvocationSpec::selection = Callable`.

Implementation sequence:

1. identify exact stable callable identity;
2. add/reuse per-VM materialized method cache;
3. preserve world/override semantics;
4. invoke selected activation;
5. count skipped lookup work;
6. only afterward optimize empty environment/boundary cases.

This gives a small, testable first direct-call patch.
