---
ticket_code: T0034
---

# opt.runtime.typing-authority — Unify runtime typing and hierarchy authority

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-core/src/typing/registry.rs::ArtifactReceiverAuthority routes nominal owners; runtime_conformance.rs::reduce_associated_projection_runtime and check_runtime_conformance_constraint still fall back to semantic_snapshots().next().

**Remaining** Route associated projection and conformance checks through the owning admitted authority. Exercise source-denied inherited generic and trait proofs across multiple pools, including conflicting unrelated owners.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: P0 | Classification: reproduced correctness defect + source-confirmed architectural cost | Workstreams: T10, T50.5 | Depends on: none; prerequisite for opt.call.preparation-and-conformance-reuse, opt.runtime.type-relations-and-membership, opt.artifact.installation-and-runtime-projection.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

1. Cross-package specialization selects the newest available semantic snapshot, not an authority proven to cover the receiver, owner and callable. In `typing/runtime_conformance.rs::specialize_callable_ref_environment` (~333), `semantic_snapshots().next()` selects a snapshot that may lack the receiver's inheritance edges. `resolve_runtime_conformance_environment`, `reduce_associated_projection_runtime` and `check_runtime_conformance_constraint` also select snapshots by recency. Audit each consumer; do not infer they all fail identically.
2. The source-denied inherited reflection fixture fails while reifying Universe `Any.doesNotUnderstand(_)`. Provider Child is installed in pool 1 with its generic Parent template, but selected pool 2 lacks Child. Callable pool 0 also lacks Child. Live runtime class edges exist. Selecting a snapshot requiring both receiver and callable membership was tried and failed; no single retained snapshot covered both. This is a concrete authority boundary failure, not just a cache miss.
3. A persistent `RuntimeMetadataHierarchy` baseline already exists in `typing/relation.rs` (~100–200), with paired TypeStore lineage, translation memos and live-edge view. It is used on the metadata-only specialization path; ordinary relation and behavioral queries still build their own hierarchies (opt.runtime.type-relations-and-membership owns migrating those consumers).
4. `RuntimeTypes::new_with_recipes_and_snapshot_mode` (~1116) still builds query-local stores/maps and, for general non-snapshot adapters, walks every registered parameter. `class_behavior_runtime_type` (~95 in runtime_conformance.rs) searches every pool/declaration for reverse metaclass lookup. Cold work should be relevant to the requested operation, not unrelated installed packages.

## Existing work and evidence

- [Metadata hierarchy reuse log](../../logs/opt/2026-12-02-runtime-specialization-reuse-metadata-hierarchy.md): focused fixture observed one hierarchy build for five receiver requests (2 hits, 3 misses); later pool/module publication and static-value template isolation tests 3/3. Retain these improvements.
- [Ordinary source-denied inheritance](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/inherited-source-denied.txt): passes, not proof of reflective path.
- [Failed reflective invocation](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-failure.txt), [edge diagnostic](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-edge.txt), [snapshot coverage diagnostic](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-snapshots.txt), [rejected joint-coverage candidate](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/inherited-reflection-coverage-candidate.txt). The failing test does not reach its performance assertions.

## Implementation scope

- Define one explicit runtime authority contract covering declaration/parameter identity, nominal hierarchy and callable contract/witness authority, including closure across installed packages. Reuse registry-owned indexes, existing metadata baseline and live hierarchy view. Choose stable-identity relocation into a compatible shared type/value arena, or explicit composition of compatible semantic products. Document choice before invasive changes.
- A TypeId, static value ID, or template may only be interpreted in the store lineage that owns it. If hierarchy and contract authorities differ, translate complete type/static arguments through stable identities, preserving nested scopes and exact cases. Do not graft raw IDs from one snapshot into another.
- Replace recency-only authority selection with a coverage-checked resolver. Keep visibility and conformance evidence exact; never silently switch to metadata-only witness resolution when required contract authority is absent.
- Separate immutable graph/index data from per-operation substitution, Self replacement, active recursion and proof scratch. Audit publication paths in registry.rs, loader.rs, class linking and live superclass mutation. Invalidation must account for pool/module/nominal mapping changes and relevant live edges; captured dispatch semantics must remain valid.
- Index reverse nominal/metaclass mapping when publication/lifecycle allows. Do not blindly index a mutable heap field without invalidation.
- Provide the shared relation authority API for opt.runtime.type-relations-and-membership and projected runtime products for opt.artifact.installation-and-runtime-projection. Do not independently rewrite the relation kernel here.

## Acceptance

- Existing `inherited_generic_reflection_runs_across_source_denied_packages` passes with provider/consumer source removed at correct boundaries, asserts actual results, and reaches counter assertions. Preserve ordinary inherited execution, exact-case and unsaturated class behavior.
- Cover disjoint snapshots, shared prefixes, static-value-bearing superclass templates, pool/module/nominal registration, live parent mutation and restoration, conditional implementation and invalidated cache cases. No stale or foreign TypeIds.
- Fixed local cold query: no all-world parameter scan; warmed hierarchy reuse: zero additional full builds under stable authority. Measure unrelated metadata scaling and allocation with opt.runtime.observability-and-performance-qualification.
- Keep snapshot authority defect distinct from Ecom compile-time owner-binding incidents (opt.semantic.package-correctness-blockers).

## Recommended design — an admitted runtime query authority, not a synthetic snapshot

### Context and choice

There is already a concrete composition mechanism: `ComposedArtifactSemanticBase` in telos-core/src/modules/telosc_compiler_wire.rs:106–170 owns the final shared type/value stores, project/module authority and external query catalogue. Its semantic_seed() constructs ExternalSemanticSessionSeed::from_validated_authorities (telos-semantic/src/external_base.rs:111), which merges owner-scoped semantic aggregate tables and rejects duplicate authority. Individual generation snapshots intentionally retain their original query provenance. package_executable.rs:887–965 installs a CompiledProgram with only generation.snapshot. This explains why recency-based runtime selection cannot reliably see a provider declaration and Universe callable together.

Prefer projecting a small immutable runtime view from the validated composed seed over building an independent type universe or selecting a different snapshot. This is a design recommendation, not an implemented API. Expose a read-only projection from telos-semantic rather than making all private seed fields public. For source execution, derive equivalent products from a validated source snapshot; for kernel/metadata-only execution retain RuntimeMetadataHierarchy and explicit unavailable-contract outcomes. Unify access contracts, not necessarily physical representation on day one.

| Alternative | Assessment |
|---|---|
| Pick newest or callable-owner snapshot | Rejected by actual disjoint-coverage fixture; neither is sufficient |
| Merge raw TypeIds or copy tables from arbitrary runtime pools | Unsound across independent lineage; reject |
| Build synthetic full SemanticSnapshot | Duplicates compiler provenance and retains unnecessary source/query products |
| Project validated aggregate, pair with exact stores and publication receipt | Preferred near-term; reuse admitted composition and shared prefixes |
| Storage-independent runtime relation graph | Longer-term if profiling shows semantic-store import remains dominant; not first milestone |

### Proposed interface boundary (illustrative Rust; adapt names to existing modules)

```rust
struct RuntimeQueryAuthority {
    identity: RuntimeAuthorityId, // instance + monotonic publication
    store: Arc<TypeStore>,
    static_values: Arc<StaticValueStore>,
    // exact owner-scoped declarations, hierarchy, signatures,
    // callable definitions/conditional context, trait contracts,
    // conformance index, witness plans and derived rules
}
struct RuntimeQuery<'a> {
    authority: &'a RuntimeQueryAuthority,
    // compatible store fork and lazy stable-reference translation;
    // substitutions, Self, active proof sets and resource control are local
}
```

Authority identity must describe admitted composition, not just a counter equal across two VMs. Arc ownership of one immutable view plus VM-local generation is sufficient if no handles escape that scope. Use existing TypeStore/StaticValueStore::extends_canonical_prefix and fork_from_baseline contracts to verify a paired lineage; prefix check must include associated static values and parameter/scope identities. Never assume independently admitted package sets share lineage. At the boundary translate RuntimeTypeRef (pool + node or context-local overlay) to the selected store with existing adapter import machinery, cache only stable base translations with provenance, and translate successful outputs back transactionally.

### Publication and resolution protocol

1. Validate all generation rows/owner receipts and construct the projection once per admitted prefix, not per package call. Preserve exact ExternalModuleAuthoritySet ownership and the original query catalogue; no fake snapshot ID.
2. Audit AdmittedPackageSet::install_into (package_executable.rs:550) and VM materialization/initializer ordering. An admitted set may include packages not yet installed. Do not allow their executable routes or nominal class bindings prematurely. Either publish a validated prefix per coherent installation boundary (incremental/persistent aggregate, not repeated full recomposition), or publish semantic authority for the entire admitted set while explicitly gating executable availability by installed owner/class receipts. Determine which contract matches existing initialization semantics with tests; the former is conservative default.
3. Resolve receiver origin, exact callable record and owner under that authority. Verify required rows exist (including conditional context and generic owner parameters), then specialize via existing semantic algorithm. Do not conflate a missing row with non-applicability. Metadata-only view can answer nominal hierarchy but must not manufacture trait contract/witness authority.
4. Keep heap live edge lookup separate from immutable generic template authority. A live edge inconsistent with its certified template needs an explicit supported mutation contract (reject unsupported mutation, invalidate/rederive template, or retain captured authority as specified); do not silently combine parent from one world with arguments from another.
5. Publish authority and invalidate dependent caches only after all fallible admission/link steps succeed. Keep old Arc products for captured users if required; never silently bind old IDs to new stores. Pool registration, module and declaration mapping, nominal linking, conditional method publication and superclass mutation must be inventoried. Separate semantic authority epoch from executable dispatch generation and context-local arena identity.
6. Migrate specialization first, then associated projections/conformance, then opt.runtime.type-relations-and-membership operations. Replace recency-based snapshot consumers incrementally, keep source/portable differential tests. Eliminate general adapter preinterning through demand-driven parameter lookup after validating reverse lookup and binder scope behavior.

### Concrete integration and adversarial tests

Use existing inherited_generic_reflection_runs_across_source_denied_packages and ordinary inherited fixture. Add three-package chain with value argument in superclass, conflicting independent pool IDs, distinct package versions with same leaf names, conditional owner, external trait default, and failure after partially installed dependency. Test that a previously captured method still has its documented behavior after later publication, while new lookup sees only the new admitted world. Assert a failed admission does not mutate current authority/epoch or leak provisional handles. Profile one composed projection per admitted prefix; 100 warm calls should show no new baseline creation; local misses with 100/1k/10k unrelated rows should visit only participating owner chain. Keep metadata-only and source snapshot lanes explicit until parity is established.

Non-goal: wholesale rewrite of semantic algorithms or broad snapshot deletion. opt.artifact.installation-and-runtime-projection owns reducing retained products after this boundary is correct. opt.call.preparation-and-conformance-reuse may implement authority-independent fast paths now, but dependent proof caches wait for this contract.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED; the nominal cross-package correctness reproducer is superseded.**

Concurrent source work introduced `ArtifactReceiverAuthority`, an owner-routed nominal authority over the installed artifact prefix. Package installation validates compatible snapshot lineage, publishes the owner map after program materialization, clears specialization caches and advances the binding-recipe epoch. Receiver specialization now prefers this authority for hierarchy traversal and routes owner/callable lookups to the owning snapshot.

A fresh qualified rerun of `inherited_generic_reflection_runs_across_source_denied_packages` selected and executed one test and passed 1/1. The earlier `Child -> Parent -> Any` failure is therefore historical evidence, not a current correctness blocker.

The broader ticket remains active. `reduce_associated_projection_runtime` and `check_runtime_conformance_constraint` still use `semantic_snapshots().next()` directly. The receiver path also retains a recency-selected anchor adapter, and its source explicitly states that the nominal prefix authority does not yet compose trait proof authority. Do not replace `ArtifactReceiverAuthority` with a competing runtime universe; extend or generalize the admitted-prefix authority only where the remaining proof/query consumers require it.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md`.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
