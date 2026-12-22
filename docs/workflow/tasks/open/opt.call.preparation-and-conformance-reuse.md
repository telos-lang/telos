---
ticket_code: T0035
---

# opt.call.preparation-and-conformance-reuse — Consolidate generic call preparation and witness reuse

Priority: P0 | State: OPEN | Classification: source-confirmed repeated work; focused improvements verified | Workstream: T20 | Depends on: opt.runtime.typing-authority for authority-dependent caching; coordinate opt.runtime.metadata-memory-and-resource-lifetime.

Audit revision: `b57dc17db6347a6f4e38e36ee6316f52ebc7a471` + dirty worktree, 2026-12-02. Source locations refer to that inspection; line numbers may drift. No fresh executable measurements in this audit.

## Problem and grouped findings

The call-entry path still reconstructs environments and proof products when it already has stable inputs. Three layers belong to one broader issue: owner specialization, caller-relative type recipe materialization, and conformance witness preparation.

- `vm/dispatch.rs::materialize_type_bindings_against` (~2975) validates parent, returns EMPTY for empty bindings, and caches only entirely Closed binding lists. Every Template miss still builds a Vec, instantiates each recipe, sorts and interns. Parent borrowing and closed cache are already implemented; do not repeat them.
- `typing/environment.rs::instantiate_type_recipe` uses Erased mode; a successful Option can contain an erased or unresolved projection. Existing cache deliberately excludes templates. Treat completion and authority as semantic properties, not a Boolean inferred from successful allocation.
- `runtime_conformance.rs::resolve_runtime_conformance_environment` (~600, 824–865) already skips the adapter for unconstrained non-trait calls and borrows caller/constructor slots. Constrained calls still import bindings into semantic IDs, specialize Self, construct proof contexts per obligation, materialize nested witness nodes and intern evidence. No general cross-call proof/plan cache was found.
- Specialization hits return an existing environment ID but still clone the environment for the current API. The key owns a boxed generic-argument list and cache entries validate consulted live edges. Review hot callers and compact/borrow payloads where sound, rather than deleting necessary validation.
- Cache caps (4096 entries; closed cache max 64 bindings) bound counts, not bytes or arena retention (opt.runtime.metadata-memory-and-resource-lifetime). Clear-all behavior may thrash under polymorphic pressure; measure before changing eviction.

## Existing evidence

[Closed call-entry reuse](../../logs/opt/2026-12-02-runtime-dispatch-reuse-closed-call-entry-recipes.md): 101 requests, 100 hits, one recipe instantiation/intern for closed fixture. [Parent borrow](../../logs/opt/2026-12-02-runtime-dispatch-borrow-parent-environment.md); [specialization ID reuse](../../logs/opt/2026-12-02-runtime-specialization-reuse-environment-identifiers.md); [unconstrained conformance fast path](../../logs/planning/optimization/program/typing/evidence/2026-12-02-closed-recipe-reuse/unconstrained-conformance-adapter.txt): 100 calls, zero adapter/hierarchy builds. [Borrowed evidence slots](../../logs/opt/2026-12-02-runtime-conformance-borrow-evidence-slots.md): full vector copies removed; generic conformance suite only 7/12, five guest compilation failures. opt.semantic.package-correctness-blockers tracks restoring usable fixtures.

## Implementation scope

- Classify preparation lanes: non-generic, closed, caller-relative, receiver projection, forwarded evidence, guarded and reflective/dynamic. Reuse existing recipes/inline caches and environment IDs. Keep closed/empty behavior unchanged.
- Introduce an explicit instantiation outcome/completeness contract (including genuine Dynamic versus erasure, symbolic projections, incomplete/blocked/failure). Memoize only results demonstrably reusable for their exact recipe, mode, parent environment, Self, runtime authority and evidence dependencies. Prefer installed recipe identity or borrowed keys over cloning stable identities on hits. No general successful-result caching until completeness is proven.
- Separate semantic conformance proof reuse from executable witness/route selection. A proof key uses canonical constraints/substitution and authority; executable witness key additionally includes caller and constructor evidence, selected callable, relevant receiver/class and captured dispatch authority. Assumed slots must match exact required evidence, not arbitrary available slots. Audit nested/default/derived/conditional evidence and source-denied behavior.
- Cache compact prepared products, not another copy of all type and conformance data. Store IDs with their owner arena; invalidate on publication, mode change and relevant live/captured world changes. Do not cache cancelled or incomplete outcomes. Use capacity and byte policy from opt.runtime.metadata-memory-and-resource-lifetime.
- Consider compact positional slots/runtime-use summaries only after measured residual work warrants them; preserve externally observable reification and transitive closure captures.

## Acceptance

- Instrument real entry paths, not only data structures: repeated closed, complete template, inherited receiver, exact case, generic trait/default, forwarded and conditional calls have one cold preparation per fixed input/authority, no repeated complete proof or recipe evaluation on hits, no new canonical entries after warmup.
- Test distinct parents/Self, incomplete recipes, missing parent, negative outcomes, conditional guards, nested witness slots, constructor evidence, captured world change, cache eviction and source-denied package execution.
- Retain all current focused regressions; resolve five generic conformance compilation blockers with opt.semantic.package-correctness-blockers and then run complete suite. Compare outputs and error classes with uncached path. No new benchmark claim until matched trials.

## Recommended design — lower reusable preparation, cache only certified completion

### Separate three reusable products

A generic call has a semantic owner projection, a type-binding result and a witness plan. Do not collapse these into a single cache keyed by method/receiver class: a caller-dependent recipe can differ for the same receiver, and a semantic witness can remain valid while executable dispatch changes. Treat existing RuntimeCallEnvironmentRecipe, RuntimeTypeEnvironmentId, RuntimeConformanceEnvironmentId and WorldMethodBinding as the representation anchors.

| Lane | Preparation | Identity and validity |
|---|---|---|
| No bindings/obligations | Existing EMPTY path | Validate parent/entry invariants |
| Entirely closed | Existing closed cache or installed ID | Ordered binding identity, owning arena, typing epoch |
| Caller-relative complete | Cached instantiated environment | Recipe ID, parent ID, mode, arena, semantic authority |
| Receiver owner | Existing specialization cache | Exact owner/callable/receiver, binder mode and args, relevant hierarchy dependencies |
| Semantic witness | Canonical selected proof/slot plan | Constraint + substitution + evidence dependencies + proof authority |
| Executable witness | Resolved route/environment slots | Semantic plan, caller/constructor evidence, selected method, receiver/class if required, captured dispatch world |

### Instantiation completion contract

environment.rs:658 recursively instantiates types. It clones overlay nodes to avoid mutable borrow conflicts; Base Parameter branch (~980) explicitly creates Dynamic for missing erased bindings, and AssociatedProjection branch (~995) can fail to reduce and preserve unresolved forms in non-ground mode. GroundReified deliberately permits explicit Dynamic, unlike Ground. Therefore a final tree scan for Dynamic cannot tell explicit language Dynamic from missing evidence; using the strict Ground path instead would change ordinary call behavior.

Introduce a structured internal outcome, while keeping existing public wrapper behavior initially:

```rust
// Proposed, not current Rust API.
struct InstantiatedRecipe {
    value: RuntimeTypeRef,
    completeness: InstantiationCompleteness,
    dependencies: RecipeDependencies,
}
enum InstantiationCompleteness {
    Complete, // complete for the requested semantic mode
    ErasedMissingBinding,
    ResidualProjection,
    Symbolic,
}
```

Actual failure should carry typed missing authority, invalid reference, budget/cancellation or invalid operation as appropriate; multiple incomplete causes may require a small flags type instead of enum. Propagate completion through every child, including nested record rows, packs, static values, type lambdas, associated projections and Self. Preserve intentional Dynamic as data. Treat incomplete results as existing compatibility output but not cacheable until a sound dependency/completion contract exists. A mode-specific symbolic result may later be cached under a distinct mode/authority if its exact semantics justify it; not initial scope.

### Installed recipe identity and hot path

Find the originating instruction/recipe in compiler lowering and resolved_call_environment_at; prefer a validated installed recipe ID indexed in a VM-owned table. A pointer to a slice is not a stable ID and a hash digest alone is not equality. If an installed ID cannot be introduced without wide changes, use exact ordered slice keys with borrowed lookup first. Include a verified arena/context identity for any overlay refs. Cache only successful complete results after overlay commit and environment intern. For templates with no parent dependencies, prove the dependency summary from all child nodes before treating as closed. Explicitly track Self and associated projection authority even if no parameter is syntactically present.

```text
validate caller → empty/closed fast path → lookup complete recipe cache
  miss → instantiate with completion/dependencies and shared work budget
       → validate/stage canonical nodes → commit → intern environment
       → insert reusable ID only if complete and authority unchanged
```

Do not introduce an unconditional O(binding_count) tree scan on every hit to prove closedness; classify recipes once during installation when possible. Keep exact semantics of RuntimeTypeEnvironment::new and ordering/conflict handling. Borrow parent and cached immutable Arc payload rather than re-clone binding arrays; audit callers that genuinely require owned values.

### Conformance plan and dispatch separation

runtime_conformance.rs:600–865 now borrows parent/receiver slot slices and bypasses adapter creation for empty constraints. Preserve the fast paths; examine modules::compile::callable_generic_evidence for reusable immutable layout products. A complete semantic plan should carry stable selected callable identities, substitutions, slot provenance and nested evidence; not capture ObjRef in an unrooted cache. Translate into executable slots under the actual dispatch capture. Forward only the exact slot for the specialized obligation, including subject, trait application and binding/evidence identity. The no-snapshot fallback returning an available caller/receiver environment requires separate semantic audit; do not encode it as a general proof-cache rule.

If materialization requires heap access, hold needed handles with current GC/root protocol. Cache executable results only with capture generation (or explicit immutable capture identity), receiver evidence, caller evidence and method selection dependencies. Reuse existing environment registry as ID owner. Capture generation changes must miss or revalidate; old captured invocations keep their documented semantics.

### Migration sequence

1. Add completion and counters with no change to external behavior; differential tests compare old/wrapped outcomes.
2. Enable bounded caller-relative cache for complete mode results, initially conservative epoch invalidation. Demonstrate template parent differences and one miss/100 hits. Keep closed cache as existing baseline.
3. Move immutable evidence layout preparation out of call entry where source/portable authority allows; add proof plan cache once opt.runtime.typing-authority coherent authority exists.
4. Cache executable witness materialization separately only after root and dispatch semantics audited with opt.runtime.metadata-memory-and-resource-lifetime. Profile remaining parent/callable clones and key allocation; optimize compact slots only if warranted.

Test matrix: explicit Dynamic vs erased parameter; unresolved projection then authority publication; nested row/value substitutions; class-side Self; same recipe/different parents; invalid parent and failed staged evaluation; same trait subject with different constructor/caller slots; receiver override vs selected type-argument callable; nested derived/default/conditional constraints; captured-world change; two arenas with same numeric ID; capacity/eviction. Add cold/warm counters for actual VM entry, including no proof on repeated exact plan, no interner on hits, cache miss and unavailable separately. Compare against uncached lane; include GC and source-denied package tests.


## 2026-12-03 architecture verification

**Verdict: PARTIALLY CONFIRMED.**

The broad original claim is now too coarse. `materialize_type_bindings_against` has correct empty and all-Closed lanes, including a bounded closed-recipe cache. Monomorphic owner specialization, specialization ID reuse, unconstrained conformance bypass and shared immutable environment/evidence payloads are also present.

The remaining source-confirmed work is narrower. Any Template recipe causes every binding to run through `instantiate_type_recipe` before interning the resulting environment. Constrained conformance still evaluates semantic evidence/layout, builds slot nodes and recursively materializes nested type/conformance environments. No general reusable prepared product for those exact lanes was established in this verification.

Do not add a generic successful-result cache. First measure how often complete Template and constrained lanes execute, then define a completeness key that includes parent/`Self`, semantic authority, evidence dependencies and captured dispatch state.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md` and `../audits/2026-12-03-architecture-verification/performance-attribution.md`.

## Live source reconciliation — 2026-12-21

Lifecycle **OPEN**. Empty bindings and bounded all-Closed recipe reuse already exist. Template recipes still instantiate against the parent and constrained conformance has separate materialization. Restrict further work to measured repeated complete products with exact authority keys.

Source anchors: `telos-core/src/vm/dispatch.rs::materialize_type_bindings_against, materialize_conformance_environment_against_in_world`. Source inspection only in this review. Earlier test and timing results retain their recorded scope.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
