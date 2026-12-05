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
