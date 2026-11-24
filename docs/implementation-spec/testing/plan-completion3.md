# **Telos —&#x20;**`feat-attributes`**&#x20;completion requirements and architectural audit**

Post-implementation audit · November 24, 2026 · ATTR001 / Semantic DB / Testing Architecture / Archon / Package Stabilization

# **1. Executive assessment**

The `feat-attributes` branch has progressed beyond its original feature-development phase. The foundational attribute architecture, semantic registration system, artifact-backed test execution, and workspace-wide test planning mechanisms are substantially implemented.

The remaining work should be treated as a **compiler correctness, architectural convergence, and release stabilization program**, rather than a continuation of attribute feature development.

The latest changes are particularly significant because they address several previously independent architectural problems:

- Semantic query invalidation and current-revision dependency validation.
- Infinite recursion in typed module-function route analysis.
- Separation of local semantic products from externally admitted artifact authority.
- Canonical testing-framework registration authority.
- Property-policy reconstruction during artifact import.
- Workspace-wide test selection before execution.
- Package integration with attribute-driven testing.

Nevertheless, the current branch cannot yet be considered implementation-complete. Some of the latest fixes address symptoms of deeper architectural inconsistencies, particularly around semantic dependency ownership, cyclic declaration analysis, callable result knowledge, and the equivalence of cold, incremental, and artifact-imported semantic products.

The attached handoff estimates completion at approximately 70–75%. That is a reasonable qualitative estimate of engineering progress, but it should not be interpreted as a measure of correctness or release readiness. The remaining semantic issues carry substantially greater architectural risk than the remaining package syntax fixes.&#x20;

Pasted text.txt



## **1.1. Repository baseline**

I confirmed the remote branch through GitHub.

Repository

[telos-lang/telos](https://github.com/telos-lang/telos?utm_source=chatgpt.com)

Branch

`feat-attributes`

Current remote HEAD

`d25717f6c`

Commits ahead of `33140ea54`

**3**

Audit methodology

Static repository inspection

The remote HEAD is exactly the commit identified in the handoff:

```
d25717f6ccdd0e6752ea44086a342a6c679591c3
```

| Commit                                                                                     | Description                                                             |
| ------------------------------------------------------------------------------------------ | ----------------------------------------------------------------------- |
| [`c5bc03f5a`](https://github.com/telos-lang/telos/commit/c5bc03f5a?utm_source=chatgpt.com) | Semantic correctness, testing registration, artifact and module changes |
| [`42ce608c7`](https://github.com/telos-lang/telos/commit/42ce608c7?utm_source=chatgpt.com) | Archon planning, harness and package changes                            |
| [`d25717f6c`](https://github.com/telos-lang/telos/commit/d25717f6c?utm_source=chatgpt.com) | Addition of the completion requirements document                        |

[Complete comparison of the three commits](https://github.com/telos-lang/telos/compare/33140ea54...d25717f6c?utm_source=chatgpt.com)

The test results in this report are distinguished between those reported by the local implementer and findings from static inspection. I have not independently executed the Rust or Telos test suites.

## **1.2. Revised scope**

The URL/URI package design and implementation are explicitly excluded from the remaining stabilization program.

This changes the original plan in three places:

| Original requirement             | Revised disposition                                            |
| -------------------------------- | -------------------------------------------------------------- |
| C8 — Finish or retract URL split | Deferred                                                       |
| C9 — Package acceptance          | Exclude URL/URI packages                                       |
| C12 — Release certification      | Certify the supported scope with an explicit URL/URI exclusion |

The exclusion must not result in special-case compiler behavior, weaker semantic validation, or a general-purpose mechanism that silently ignores failing packages. URL and URI can remain an independent library-development program.

The central architectural principle established by `plan-completion2.md` remains correct:

> Do not add new semantic authorities while completing the branch. Finish the existing ones, make source/incremental/artifact/runtime paths converge on them, and freeze selection/identity boundaries before execution.

That principle should govern every remaining implementation task.&#x20;

plan-completion2.md



# **2. Revised closure status — C0 through C12**

The most important correction to the original completion plan is that several of its findings are now historical. In particular, §3, §8, §9 and §13 describe implementation gaps that the latest commits have directly addressed, although some of those fixes are not yet sufficiently complete or certified.

| Stage                                    | Implementation status                       | Remaining requirements                                              |
| ---------------------------------------- | ------------------------------------------- | ------------------------------------------------------------------- |
| **C0 — Failure classification**          | Substantially complete                      | Refresh failure inventory against exact HEAD                        |
| **C1 — Testing registration authority**  | Implemented, hardening required             | Source/artifact trust parity, inferred result validation            |
| **C2 — Workspace catalog**               | Substantially implemented                   | Inspection-mode convergence and complete discovery semantics        |
| **C3 — Workspace plan**                  | Substantially implemented                   | Replay, run identity, history and selector consistency              |
| **C4 — Selection-free execution**        | Implemented for modern runtime/source lanes | Eliminate residual authority duplication; isolate legacy exceptions |
| **C5 — Semantic dependency correctness** | Incomplete                                  | Currentness guarantees, hierarchy cycles, external ownership        |
| **C6 — Cold/warm/source-free parity**    | Incomplete                                  | Nine identified residual semantic test failures or pending reruns   |
| **C7 — Universe authority**              | Previously verified                         | Recertify after final semantic changes                              |
| **C8 — URL/URI**                         | Deferred                                    | Outside the current scope                                           |
| **C9 — Package acceptance**              | Partial                                     | Six remaining in-scope packages                                     |
| **C10 — Legacy compatibility**           | Incomplete                                  | Mixed-lane validation, protocol isolation, stale artifact handling  |
| **C11 — Full crate certification**       | Pending                                     | Rust and Telos regression suites                                    |
| **C12 — Release certification**          | Pending                                     | Workspace checks, lifecycle documentation, reproducible acceptance  |

### **Reported package acceptance — revised scope**

# **2/8**

25% passing

testkit

infra

weave

hypothesis

attributes

cli

slotmap

uuid

Based on the supplied verification handoff. URL/URI development is excluded.

## **2.1. Highest-priority remaining findings**

| ID      | Severity     | Finding                                                                                         |
| ------- | ------------ | ----------------------------------------------------------------------------------------------- |
| SEM-01  | P0           | Declaration-surface dependency revalidation can report success without establishing currentness |
| SEM-02  | P0           | Parent surface availability can influence declaration-surface construction                      |
| SEM-03  | P0           | Callable return knowledge and DB publication may diverge                                        |
| SEM-04  | P1           | Synthetic module declaration suppression needs dependency-completeness verification             |
| SEM-05  | P1           | Incremental invalidation precision and presentation parity remain unresolved                    |
| SEM-06  | P1           | Parity test normalization can conceal genuine semantic differences                              |
| REG-01  | P0           | Testing-framework authority remains asymmetric between source resolution and artifact admission |
| REG-02  | P1           | End-to-end inferred-return registration correctness needs certification                         |
| ART-01  | P1           | Imported registration reconstruction still relies on descriptive callable matching              |
| ART-02  | P1           | Property-policy reconstruction requires strict completeness and consistency checks              |
| ARC-01  | P1           | Static inspection modes bypass the canonical workspace plan                                     |
| ARC-02  | P1           | Replay target resolution is not fully frozen and validated                                      |
| ARC-03  | P1           | Successful-artifact history needs execution-domain separation                                   |
| ARC-04  | P2           | Duplicate planned/prepared state and residual planner functions                                 |
| PKG-01  | P1           | Remaining package compilation and runtime acceptance failures                                   |
| CERT-01 | Release gate | Exact-HEAD workspace and artifact certification remains outstanding                             |

P0 findings concern semantic correctness or authority integrity. P1 findings affect reliable functionality and equivalence. P2 findings concern architectural consolidation and maintainability.

# **3. Target architecture after the latest implementation**

The branch should preserve the following architecture. No new subsystem is needed to close the remaining work.

The critical distinction is between **producing semantic authority** and **consuming previously established authority**.

| Layer                     | Owns                                                  | Must not independently reconstruct              |
| ------------------------- | ----------------------------------------------------- | ----------------------------------------------- |
| `telos-modules`           | Project/module identity and topology                  | Testing registrations                           |
| `telos-semantic`          | Typing, dispatch, staged effects and registrations    | Runtime capabilities                            |
| `telos-compiler-artifact` | Portable representation and validation                | Semantic decisions absent from source authority |
| `telos-core`              | Compilation, artifact admission and runtime execution | Testing registration semantics                  |
| Archon                    | Workspace selection, execution policy and supervision | Callable authority or semantic registrations    |
| Testkit/Hypothesis        | Library-level testing protocols                       | Host lifecycle truth                            |

This separation is already established in the plan. The remaining work is largely about enforcing it consistently at the boundaries.&#x20;

plan-completion2.md



# **4. Semantic DB and incremental compilation — C5–C6**

This is the most important remaining engineering slice. An incremental compiler cannot be considered stable simply because its cold compilation path succeeds. In Telos, semantic products feed dispatch, conformance, attributes, lowering, artifact serialization, and source-free execution. A stale semantic product can consequently propagate beyond diagnostics into executable behavior.

The required invariant is:

```
Cold analysis(S)
    ≡ Incremental analysis(S₀ → ... → S)
    ≡ Source-free reconstruction(Artifact(S))
```

Equivalence here concerns the semantic products shared by those modes. Source-only analysis and presentation data have their own, explicitly defined persistence dispositions.

## **4.1. SEM-01 — Dependency revalidation must guarantee currentness**

P0 · Correctness

**Primary implementation:** [`telos-semantic/src/db/query.rs#L2293-L2310`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/query.rs?utm_source=chatgpt.com#L2293-L2310)

One of the new changes in `ensure_semantic_dependency_current` is particularly concerning:

```
crate::checker::analysis::SemanticDependency::DeclarationSurface(declaration) => {
    let key = QueryKey::DeclarationSurface(declaration.clone());

    if db.query_state(&key).is_some() && !db.is_dependency_current(&key) {
        let mut visiting = BTreeSet::new();

        let _ = revalidate_existing_query_dependency(
            db,
            &key,
            &mut visiting,
        );
    }

    QueryOutcome::Ready(())
}
```

The implementation attempts to revalidate a declaration surface, discards the outcome, and unconditionally returns `Ready(())`.

That means the following states are not adequately distinguished:

| Dependency state                   | Required behavior                        |
| ---------------------------------- | ---------------------------------------- |
| Current validated product          | Return ready                             |
| Reusable previous-revision product | Revalidate, then return ready            |
| Changed dependency                 | Recompute through its canonical producer |
| Missing dependency                 | Propagate absence or suppression         |
| Dependency cycle                   | Apply the defined cycle policy           |
| Cancelled query                    | Propagate cancellation                   |
| Failed revalidation                | Do not claim currentness                 |

The central issue is not whether the revalidation succeeds in typical cases. It is that the function's contract permits the consumer to proceed without knowing whether it succeeded.

### **Required implementation**

The declaration-surface branch should follow the same currentness contract as other formal semantic dependencies. A successful result must establish that the dependency is current and usable, unless the dependency is explicitly classified as external immutable authority or an intentionally absent product.

Conceptually:

```
// Illustrative control flow, not a drop-in patch.

match resolve_dependency_for_current_revision(db, &key) {
    DependencyResolution::Current => {
        QueryOutcome::Ready(())
    }

    DependencyResolution::RequiresRecompute => {
        recompute_canonical_dependency(db, &key)
    }

    DependencyResolution::Suppressed => {
        QueryOutcome::Blocked(
            BlockReason::SuppressedDependency,
        )
    }

    DependencyResolution::Cancelled => {
        QueryOutcome::Cancelled
    }

    DependencyResolution::Failed(error) => {
        QueryOutcome::Failed(error)
    }
}
```

The actual implementation should reuse the existing query outcome types and canonical producers, rather than introduce another dependency-resolution framework.

The following invariant should be enforced at the point where a consumer records a dependency:

```
record_dependency(consumer, dependency)
    ⇒ dependency is current
      OR dependency is admitted external authority
```

### **Relevant implementation surfaces**

| File                             | Symbols                                                                                                                   |
| -------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `telos-semantic/src/db/mod.rs`   | `SemanticDb`, `record_dependency`, `validate_ready`, `is_dependency_current`                                              |
| `telos-semantic/src/db/query.rs` | `ensure_semantic_dependency_current`, `ensure_formal_semantic_dependency_current`, `revalidate_existing_query_dependency` |
| `telos-semantic/src/db/state.rs` | Query state and revision semantics                                                                                        |
| `telos-semantic/src/session.rs`  | Semantic work scheduling and product publication                                                                          |

The fix should not be a blanket invalidation of all semantic products. Nor should a previous-revision `Ready` product automatically become current merely because it still exists.

## **4.2. SEM-02 — Parent declaration-surface construction is potentially revision-dependent**

P0 · Correctness

**Primary implementation:** [`query_declaration_surface`, db/query.rs#L3029-L3200](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/query.rs?utm_source=chatgpt.com#L3029-L3200)

The latest implementation introduces this guard:

```
let parent_product = hierarchy.superclass(&decl_id).and_then(|parent| {
    if !db.is_dependency_current(
        &QueryKey::DeclarationSurface(parent.clone())
    ) {
        return None;
    }

    let product = db
        .product(&QueryKey::DeclarationSurface(parent.clone()))?
        .as_declaration_surface_product()?;

    // Populate the inherited dispatch information.

    // ...
});
```

This prevents the query from reading an unvalidated parent product. That is an improvement over consuming stale authority.

However, returning `None` when a parent is not current introduces a potentially more subtle correctness problem: **parent surface availability can become an input to semantic construction even when it is not a semantic property of the program.**

Consider:

```
base class Parent {
    value() -> Int { 42 }
}

class Child is Parent {}
```

The meaning of `Child` must not depend on whether the parent surface happened to be recomputed earlier in the current revision.

The distinction is:

| State                           | Meaning                       |
| ------------------------------- | ----------------------------- |
| No superclass                   | Valid semantic absence        |
| Invalid superclass              | Diagnosed semantic invalidity |
| Cyclic superclass               | Diagnosed cycle               |
| Parent surface not computed yet | Query scheduling condition    |
| Parent surface current          | Valid semantic dependency     |

These are not interchangeable.

### **Required architecture**

Hierarchy validation should determine whether the parent is semantically valid. Query scheduling should then ensure that valid parent products are available before constructing dependent surfaces.

Reuse the existing hierarchy graph and component-analysis infrastructure wherever possible. If the existing cycle representation is sufficient, there is no reason to build another graph.

### **Known failing regression**

[`a6_incremental_cross_module_inheritance_cycle_matches_cold_analysis`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/recomputation_metrics.rs?utm_source=chatgpt.com#L234-L280)

The test constructs an initially valid hierarchy, then introduces a cycle:

```
Revision 1

A ──inherits──▶ B


Revision 2

A ──inherits──▶ B
▲               │
└───────────────┘
```

The reported diagnostics differ:

```
Incremental:
    AnnotationUnresolved

Cold:
    AnnotationUnresolved
    ClassNotBase
```

The exact desired diagnostics must be determined from Telos's hierarchy semantics. In particular, both declarations are now written as `base class` in the fixture, so an additional `ClassNotBase` diagnostic warrants investigation rather than automatic acceptance as the correct cold result.

Cold compilation is the equivalence reference, but it is not automatically the language specification.

### **Acceptance requirements**

The cycle test should prove initial valid inheritance, cycle introduction, deterministic invalidity propagation, recovery after removing the cycle, retirement of invalid inherited routes, and preservation of unrelated semantic products.

Test both module-analysis orders. A different module traversal order must not alter the outcome.

## **4.3. SEM-03 — Callable return knowledge and query publication have diverged**

P0 · Correctness

This is one of the strongest concrete candidates for the reported `Established` versus `Assumed` parity failure.

The latest changes remove calls to `refresh_callable_signature_in_db` from two revalidation functions:

- [`revalidate_downstream_callable_body`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/session.rs?utm_source=chatgpt.com#L16245-L16270)
- [`revalidate_conformance_witness_body`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/session.rs?utm_source=chatgpt.com#L16390-L16420)

The resulting pattern is approximately:

```
if sig.return_validation != analysis.return_validation {
    sig.return_validation = analysis.return_validation;

    dispatch.update_callable_return_type(
        callable,
        sig.published_return_knowledge(),
    );
}

// No immediate refresh of the corresponding DB signature product.
```

A related change in `refresh_inferred_callable_results` now distinguishes inferred-return mutation from return-validation mutation, refreshing the DB only in some of those cases.

That distinction is potentially incorrect because return validation is part of the published callable knowledge.

### **Repository evidence**

[`CallableSemanticSignature::published_return_knowledge`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/signature.rs?utm_source=chatgpt.com#L527-L549) contains:

```
if self.declared_return.is_known() {
    let declared = self.declared_return.to_knowledge();

    if self.declared_return.basis == DeclaredTypeBasis::SourceAnnotation
        && self.return_validation
            == ReturnContractValidation::Satisfied(
                EvidenceStatus::Established
            )
    {
        if let Some(ty) = declared.ty() {
            return TypeKnowledge::established(
                ty,
                EvidenceOrigin::CallableSignature,
            );
        }
    }

    return declared;
}
```

Therefore:

```
Declared type: Int
Validation: Unchecked

Published knowledge:
    Assumed(Int)
```

is different from:

```
Declared type: Int
Validation: Satisfied(Established)

Published knowledge:
    Established(Int)
```

The canonical `TypeId` has not changed, but the semantic evidence has.

Furthermore, [`telos-semantic/src/db/fingerprint.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/fingerprint.rs?utm_source=chatgpt.com#L820-L845) explicitly includes:

```
hash_return_contract_validation(
    signature.return_validation,
    hasher,
);
```

The DB product fingerprint therefore recognizes return-contract validation as meaningful signature state.

### **Consequence**

The following representations can become inconsistent if mutation is not followed by eventual canonical publication:

```
CallableSignatureTable
    Established(Int)

SurfaceDispatchResolver
    Established(Int)

SemanticDb::CallableSignature product
    Assumed(Int)

Existing dependent CallableBody
    Previously observed knowledge
```

This is not simply a cosmetic diagnostic issue. Evidence status participates in Telos's reasoning about type knowledge, and potentially in downstream conformance, call analysis and artifact equivalence.

### **Required implementation**

There should be one authoritative publication operation for a changed callable signature.

Conceptually:

```
fn publish_callable_signature_change(
    // Existing semantic context.
    previous: &CallableSemanticSignature,
    next: &CallableSemanticSignature,
) {
    // 1. Compare semantic product fingerprints.
    // 2. Publish the new canonical signature.
    // 3. Update the dispatch projection.
    // 4. Refresh affected dependent products.
}
```

This does not mean every body edit must invalidate every caller. A body edit that preserves the final return knowledge should reuse the existing signature product and avoid downstream recomputation.

The correct condition is **a change in the semantic product**, not simply a change in the inferred type or a change in source text.

| Mutation                                                        | Signature product expected to change? |
| --------------------------------------------------------------- | ------------------------------------- |
| `1` → `1 + 1`, identical established result                     | No                                    |
| Inferred `Int` → `String`                                       | Yes                                   |
| `Assumed(Int)` → `Established(Int)`                             | Yes                                   |
| Established result becomes invalid                              | Yes                                   |
| Source-only offset movement                                     | No semantic change                    |
| Body implementation changes but published contract is identical | No                                    |

The implementation must also avoid transient invalidation caused by publishing provisional `Assumed` knowledge before immediately restoring `Established` knowledge within the same semantic transaction.

If the latest removals were intended to eliminate such transient invalidation, the correct replacement is deferred final publication or an existing fixed-point mechanism—not permanent omission of the publication.

### **Related failing test**

```
cold_and_incremental_snapshots_have_presentation_parity_across_mutations

Step 1:
Consumer.read
Established vs Assumed
```

The failure directly corresponds to this semantic distinction, although the exact causal path still needs tracing in a local run.

## **4.4. SEM-04 — Synthetic module declarations need their own exact dependency routing**

**Primary implementation:** [`telos-semantic/src/checker/context.rs#L194-L220`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/checker/context.rs?utm_source=chatgpt.com#L194-L220)

The new guard:

```
fn is_synthetic_module_declaration(
    declaration: &DeclarationId,
) -> bool {
    matches!(
        declaration.name.as_ref(),
        crate::identity::MODULE_BEHAVIOR_DECLARATION_NAME
            | "<main>"
    )
}
```

prevents synthetic module owners from being recorded as ordinary source-declaration dependencies.

That is architecturally correct insofar as `<module-behavior>` and `<main>` do not have normal parsed declaration surfaces.

However, removing an invalid dependency edge is only half of the fix. The legitimate dependency must still exist through the appropriate semantic authority.

For module behavior, the relevant authorities are:

```
QueryKey::ModuleBehaviorCatalog(module)

QueryKey::ModuleBehaviorRoute(module, selector)

QueryKey::PublicExport(module, name)

QueryKey::CallableSignature(callable)

QueryKey::CallableBody(callable)
```

### **Required dependency model**

| Operation                                 | Appropriate dependency                                 |
| ----------------------------------------- | ------------------------------------------------------ |
| Resolve exported module function          | `PublicExport` and exact route                         |
| Resolve receiverless internal function    | `ModuleBehaviorRoute`                                  |
| Inspect module-wide behavioral shape      | `ModuleBehaviorCatalog`                                |
| Validate callable arguments/result        | `CallableSignature`                                    |
| Evaluate a body-dependent static function | `CallableBody` or static callable program authority    |
| Reanalyze top-level initialization        | `<main>` callable analysis and its actual dependencies |

The implementation should use existing canonical identity predicates where possible instead of scattering checks for the textual names `<module-behavior>` and `<main>`.

The required end state is not that synthetic owners are invisible to incremental analysis. It is that they participate in incremental analysis through the correct products.

## **4.5. SEM-05 — Module initializer recomputation and invalidation precision**

**Primary implementation:** [`telos-semantic/src/session.rs#L9493-L9530`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/session.rs?utm_source=chatgpt.com#L9493-L9530)

The new `main_work_modules` set is a useful optimization. It prevents unchanged module initialization from being reanalyzed merely because some other semantic work occurs in the same module.

Its selection currently considers changed modules, incomplete old analyses, invalidated keys and query keys recomputed in the current revision.

Two aspects need further scrutiny.

**First, recomputation is not equivalent to semantic change.** A query can be recomputed and produce an identical product fingerprint. Reanalyzing `<main>` because any dependency was recomputed is conservative, but can undermine the intended incremental precision.

**Second, scheduling order matters.** A dependency may become recomputed or change its product after `main_work_modules` is formed. The correctness of the gating depends on whether the subsequent session phases guarantee another opportunity to refresh the initializer.

The implementation must demonstrate that:

```
Changed semantic dependency
    → dependent <main> analysis refreshed
```

and:

```
Recomputed dependency with identical semantic product
    → dependent <main> remains reusable
```

where permitted by the existing precision contracts.

There is also a potential performance improvement: repeated iteration over `revision_recomputed_keys()` for each initializer dependency can become expensive in large workspaces. Use existing indexed membership or a suitable stable set if profiling confirms this is material.

### **Regression requirements**

The initializer tests should include module-function addition and removal, absent route becoming present, private function becoming exported, return type changing, a body-only edit that preserves the callable contract, and an unrelated declaration edit.

Do not treat `Arc::ptr_eq` as the sole correctness criterion. Retaining an allocation is valuable only if the retained product is semantically current.

## **4.6. SEM-06 — Cold/incremental comparison must be structural**

**Primary implementation:** [`telos-semantic/tests/semantic/incremental/module_functions.rs#L107-L200`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/module_functions.rs?utm_source=chatgpt.com#L107-L200)

The latest implementation introduces:

```
fn normalize_analysis_debug(
    snapshot: &SemanticSnapshot,
    text: &str,
) -> String
```

This replaces debug-formatted `TypeId(...)` values with formatted types and normalizes `CopyRange` structures.

The motivation is legitimate. `TypeId` and `KindId` are store-local identities and cannot generally be compared numerically across independent semantic sessions.

However, parsing `Debug` output is not a durable semantic equivalence mechanism.

| Approach                          | Limitation                                                            |
| --------------------------------- | --------------------------------------------------------------------- |
| Raw `TypeId` comparison           | Fails for structurally equivalent types allocated differently         |
| Formatted type comparison         | May collapse distinct semantic identities with identical presentation |
| Normalized debug comparison       | Fragile and potentially conceals fields                               |
| Portable structural fingerprint   | Suitable for semantic products                                        |
| Dedicated presentation projection | Suitable for diagnostics and source positions                         |

The plan already identifies structural fingerprint infrastructure. That should be the foundation of the final parity comparisons.

The test helper should distinguish:

```
assert_semantic_equivalence(&incremental, &cold);
assert_presentation_equivalence(&incremental, &cold);
assert_dependency_equivalence(&incremental, &cold);
```

These are illustrative test-helper responsibilities, not a requirement to introduce exactly those functions.

`CopyRange` normalization can be valid for semantic comparisons, but presentation tests should separately confirm that ranges refer to the correct source after edits. Erasing every range from the only comparison would permit stale source locations to pass unnoticed.

# **5. Typed module-function routes — complete the remaining regression**

## **5.1. The recursion fix is architecturally justified**

[`telos-semantic/src/checker/call.rs#L5480-L5530`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com#L5480-L5530)

The original recursion problem occurred because a selected route arm could have a primary `CallableLocalId`, causing the ordinary callable application path to rediscover the module route.

The old behavior was effectively:

```
Apply module route
    → select arm
        → apply selected callable
            → discover module route
                → select same arm
                    → ...
```

The new `allow_route_dispatch` parameter explicitly prevents that recursive rediscovery, and selected arm/residual targets have their embedded route cleared.

This is a reasonable bounded fix.

The architectural distinction is:

```
Route entry
    owns candidate selection.

Selected route arm
    owns application against a selected callable contract.
```

A primary local callable identity is not sufficient evidence that application should restart route selection.

For future maintainability, a typed application mode such as `RouteEntry` versus `SelectedCallable` would communicate that distinction more clearly than a Boolean. This is optional cleanup, not a stabilization blocker.

## **5.2.&#x20;**`module_functions::f4`**&#x20;is not merely an assertion update**

[`module_functions.rs#L913-L1000`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/module_functions.rs?utm_source=chatgpt.com#L913-L1000)

The v5 fixture currently introduces:

```
export fn decode(_ value: Int) -> Int {
    value
}

export fn decode(_ value: String) -> String {
    value
}
```

and still expects `DeclarationDuplicateSelector`, removal of the public route, retirement of the signature and failure at the consumer.

Under the typed-route architecture, this is no longer the intended meaning. Both functions may legitimately contribute to the same selector-fixed route with different parameter domains.

The test should be split into two distinct semantic scenarios.

| Scenario                        | Required behavior                                                              |
| ------------------------------- | ------------------------------------------------------------------------------ |
| Valid heterogeneous route arms  | Retain route, select appropriate arm                                           |
| Actually conflicting route arms | Diagnose according to route-conflict rules; do not publish ambiguous authority |

An updated revision sequence should test:

```
V1  Initial function
V2  Selector rename
V3  Function removal
V4  Function restoration
V5  Addition of a valid typed route arm
V6  Introduction of genuinely conflicting arms
V7  Recovery
```

The valid overload addition should verify the exact selected arm, callable result type, route product, public-export behavior and cold parity. It should include consumers for both `Int` and `String`.

For the negative case, use arms that genuinely violate the current typed-route conflict rules, such as identical parameter domains if those are prohibited. Do not assume that all shared selectors are conflicts.

The recent fixture helper also filters duplicate selectors when `InterfaceBuilder::build` fails. That fallback needs review because it risks stripping valid typed-route contributions from the fixture's interface representation.

Prefer using the production module-interface construction path. If a synthetic test fixture must construct a tolerant interface, it should preserve the same route candidate groups and collision semantics as production.

# **6. Remaining semantic regression inventory**

The handoff's residual counts amount to **ten identified failing or pending-rerun test cases** across the following suites, rather than nine. One of those, the high-fanout test, may already be resolved by the fixture correction; this requires a fresh run.&#x20;

Pasted text.txt



| Suite                   | Outstanding | Classification                               |
| ----------------------- | ----------- | -------------------------------------------- |
| `module_functions`      | 1           | Stale typed-route expectations               |
| `recomputation_metrics` | 3           | Hierarchy, evidence parity and precision     |
| `pack_types`            | 1           | Static binder-mode fixture or implementation |
| `traits`                | 2           | Conformance and callable evidence            |
| `derived_conformance`   | 1           | Derived evidence invalidation                |
| `generic_contracts`     | 1           | Generic contract invalidation                |
| `type_store_revisions`  | 1           | Data-case identity and selection retirement  |
| **Total**               | **10**      | Mixed fixture and compiler issues            |

## **6.1. Fix invalid fixtures before changing compiler semantics**

The changes replacing some `class` declarations with `base class` are correct when those declarations are used as superclasses.

I identified another relevant fixture in [`recomputation_metrics.rs#L1450-L1520`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/recomputation_metrics.rs?utm_source=chatgpt.com#L1450-L1520).

The `parity_input` function still constructs ordinary `class Base` and `class Alt` declarations, then generates:

```
class Child is Base {}
```

or:

```
class Child is Alt {}
```

If the current Telos inheritance contract requires `base class`, this fixture contains the same stale language assumption that was fixed in the high-fanout and inheritance-cycle fixtures.

Correct it before drawing conclusions about the `Consumer.read` evidence divergence. That evidence mismatch may still be a real compiler problem, but invalid fixture declarations complicate the diagnostic and dependency state.

This should be part of a bounded fixture sweep across the affected incremental suites.

## **6.2. Static positional and labeled pack binder modes**

[`pack_types.rs#L200-L300`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/pack_types.rs?utm_source=chatgpt.com#L200-L300)

The current failing test changes:

```
type Worker<*Ts> = Pack<*Ts>

class Consumer {
    Self.use(_ p: Worker<*(Int, String)>) -> Int {
        1
    }
}
```

to:

```
type Worker<**Ts> = Pack<**Ts>

class Consumer {
    Self.use(
        _ p: Worker<**(x: Int, y: String)>
    ) -> Int {
        1
    }
}
```

The intended test is valuable: changing the binder mode should invalidate dependent static definitions and applications while preserving unrelated products.

The implementation decision depends on the supported language grammar.

If the second form is already a valid supported Telos static type application, fix its semantic handling. If the second form is not yet supported, rewrite the fixture using existing supported pack-mode constructs that exercise the same incremental contract.

Do not implement a new static pack feature solely to satisfy an incorrectly authored regression test.

Relevant existing tests include:

```
p3_mode_only_pack_binder_edit_invalidates_dependents_to_cold_parity

p3_pack_concat_and_tuple_edit_matches_cold_canonical_form

p3_callable_from_packs_edit_matches_cold_metadata
```

These can be found in [`type_store_revisions.rs#L901-L1065`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/type_store_revisions.rs?utm_source=chatgpt.com#L901-L1065).

## **6.3. Traits, derived conformance and generic contracts**

These failures should be investigated together after callable publication and dependency currentness are corrected.

The relevant regression inventory includes:

| File                                                                                                                                                                               | Important symbols/tests                                                                                                                   |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| [`incremental/traits.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/traits.rs?utm_source=chatgpt.com)                           | `class_side_requirement_edit_rebuilds_reused_conformance_module`, `inferred_trait_result_replaces_conformance_plans_and_rechecks_clients` |
| [`incremental/derived_conformance.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/derived_conformance.rs?utm_source=chatgpt.com) | `trait_contract_edit_invalidates_derived_evidence`, `derived_rule_incremental_matches_cold`                                               |
| [`incremental/generic_contracts.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/generic_contracts.rs?utm_source=chatgpt.com)     | `constructor_generic_bound_edit_invalidates_dependent_call_and_matches_cold`, generic setter and variant contract tests                   |

The handoff identifies the failing counts, but does not provide complete failure output for these suites. It would therefore be premature to identify a definitive root cause for each remaining test.

The dependency path that should be audited is:

```
Trait declaration / generic contract
    ↓
Requirement surface
    ↓
Conformance header and proof
    ↓
Witness selection
    ↓
Effective callable signature
    ↓
Conformance dispatch
    ↓
Dependent call-site analysis
```

A change must invalidate precisely the affected semantic evidence and witness products. Negative conformance results must also participate in dependency tracking: adding a previously missing conformance can make an existing failed resolution valid.

Avoid creating another conformance cache or a second invalidation graph.

## **6.4. Data-case rename and source selection**

[`data_case_rename_invalidates_source_selection_and_preserves_unrelated_member`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/tests/semantic/incremental/type_store_revisions.rs?utm_source=chatgpt.com#L635-L705)

A data-case rename is a structural identity change, not simply a presentation update.

The compiler must establish that:

```
Old case identity
    → retired

New case identity
    → published

Old constructor / selection authority
    → unavailable

Affected consumers
    → reanalyzed

Unrelated data member
    → retained
```

Investigate both primary case authority and any derived selection indexes, constructor signatures, associated surfaces and pattern-match resolution products.

The retained old snapshot must continue to describe its original semantic world. Mutating an interned type or declaration in place to make the new revision pass would violate snapshot immutability.

# **7. Testing registration authority — C1**

The latest implementation substantially improves testing registration correctness. However, there are two different notions of authority involved, and they must not be conflated:

```
A package has an authenticated resolved identity.

A package is authorized to define compiler-recognized testing keys.
```

The first is necessary for the second, but is not sufficient by itself.

## **7.1. Effective callable result validation is implemented**

**File:** [`telos-semantic/src/testing_attribute.rs#L1630-L1650`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/testing_attribute.rs?utm_source=chatgpt.com#L1630-L1650)

The original plan correctly identified that an unannotated callable was accepted without validating its inferred result. The latest implementation replaces that behavior with:

```
let published = signature.published_return_knowledge();

if published.ty() != Some(store.unit()) {
    let reason = if published.is_unknown() {
        "must return `Unit` \
         (its return type could not be verified as `Unit`)"
    } else {
        "must return `Unit`"
    };

    return Err((
        illegal_code,
        format!("testing registration `{name}` {reason}"),
    ));
}
```

This addresses the central issue from §8 of the original plan.

The registration authority now checks the callable's published semantic result rather than accepting arbitrary unannotated declarations.

### **Remaining requirements**

The new unit tests construct signatures with inferred and unknown return knowledge. The new package-level custom attribute test, however, uses explicitly annotated `Unit` and `Int` functions.

Consequently, the exact end-to-end scenario that motivated the original change still needs coverage:

```
@customTest
fn accepted() {
    ()
}

@customTest
fn rejected() {
    42
}
```

The first should be registered. The second should be rejected.

The compiler must demonstrate that registration validation happens after the relevant inferred-result authority has stabilized. Otherwise, an unannotated but valid `Unit` callable could be rejected simply because the registration phase observed it before body inference completed.

| Test shape                                        | Expected result                                           |
| ------------------------------------------------- | --------------------------------------------------------- |
| Explicit `Unit`                                   | Accepted                                                  |
| Inferred `Unit`                                   | Accepted                                                  |
| Explicit `Int`                                    | Rejected                                                  |
| Inferred `Int`                                    | Rejected                                                  |
| Unresolved result                                 | No executable registration                                |
| Dynamic result                                    | Rejected unless explicitly permitted by the specification |
| Invalid annotated body                            | Compilation fails                                         |
| Result changes from `Unit` to `Int` incrementally | Registration retired                                      |
| Result changes from `Int` to `Unit` incrementally | Registration published                                    |

Test, Example and Property should all exercise the relevant return contract. Bench must retain its separately defined shape and result policy.

## **7.2. REG-01 — Canonical testing-framework authority is still asymmetric**

P0 · Authority integrity

**Primary implementation:** [`telos-modules/src/project.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-modules/src/project.rs?utm_source=chatgpt.com)

The new `TestingFrameworkPackage` enumeration and `ProjectUniverse::testing_framework_projects` registry are useful abstractions.

```
pub enum TestingFrameworkPackage {
    Testkit,
    Hypothesis,
}
```

```
testing_framework_projects:
    BTreeMap<
        TestingFrameworkPackage,
        BTreeSet<ResolvedProjectId>,
    >
```

`TestingPackageAuthority::from_projects` now consumes those authorized project IDs instead of simply enumerating projects with the names `testkit` and `hypothesis`.

That part is a significant architectural improvement.

### **Source-resolution authority**

The source path checks whether a resolved framework corresponds to the canonical package location derived from `universe_source_root()`:

```
fn canonical_testing_framework_root(
    kind: TestingFrameworkPackage,
) -> Option<PathBuf> {
    let packages_dir =
        crate::builtin::universe_source_root()
            .parent()?
            .parent()?
            .to_path_buf();

    packages_dir
        .join(kind.package_name())
        .canonicalize()
        .ok()
}
```

This is a workable initial solution for a repository-local toolchain. It rejects an arbitrary source package that merely calls itself `testkit`.

There is nevertheless a deployment limitation: when a toolchain is relocated or distributed without the repository source tree, canonical authority should not depend on discovering the original checkout.

That should be addressed through existing toolchain/package resolution authority, not by introducing a network trust infrastructure at this stage.

### **Artifact-admission authority**

The more immediate concern is in [`register_package_authority_receipt`, project.rs#L472-L503](https://github.com/telos-lang/telos/blob/d25717f6c/telos-modules/src/project.rs?utm_source=chatgpt.com#L472-L503).

After validating the package receipt, the implementation authorizes testing frameworks using descriptive package and namespace checks:

```
match package.as_ref() {
    "testkit" if project.namespace.as_str() == "testkit" => {
        self.testing_framework_projects
            .entry(TestingFrameworkPackage::Testkit)
            .or_default()
            .insert(project_id);
    }

    "hypothesis" if project.namespace.as_str() == "hypothesis" => {
        self.testing_framework_projects
            .entry(TestingFrameworkPackage::Hypothesis)
            .or_default()
            .insert(project_id);
    }

    _ => {}
}
```

The receipt validation establishes that the artifact has been admitted under an exact package identity. It does not, on its own, establish that the package is the canonical framework installation.

The resulting trust paths are different:

**Source admission**

Resolved source project

Canonical framework location

Authorized project ID

**Artifact admission**

Validated package receipt

Package name and namespace

Authorized project ID

This creates a potential authority-escalation path where a noncanonical package denied testing authority during source analysis could acquire it when admitted as a dependency artifact. Whether that path is reachable depends on the upstream trusted resolver's policy, which must be audited and explicitly tested.

### **Required implementation**

Framework designation should come from trusted resolution configuration or an authenticated framework designation associated with an exact resolved package.

A general package receipt registration operation should not infer compiler-recognized framework status from a name.

A suitable final authority flow is:

```
Toolchain's canonical framework configuration
    ↓
Exact resolved framework package
    ↓
Validated source/artifact realization
    ↓
Authorized ResolvedProjectId
    ↓
Canonical registration-key DeclarationId
```

Do not place an unauthenticated `is_testing_framework` flag in an ordinary package manifest and trust it. Do not treat artifact self-description as proof of framework privilege.

The existing `authorize_testing_framework_project` operation also needs a clear trust contract. Its current persistence and stable-ID checks are structural prerequisites, not authentication.

### **Required regression**

The newly added spoof-package tests cover source admission. Extend them to cover the complete source-free path:

```
1. Construct a noncanonical package named testkit.
2. Compile it as an ordinary package.
3. Admit its artifact through the dependency-loading path.
4. Import its custom registration key into a consumer.
5. Apply an attribute that publishes that key.
6. Verify that no compiler-recognized test registration appears.
```

Run the corresponding positive test against canonical Testkit and Hypothesis artifacts.

This is the principal outstanding C1 authority requirement.

# **8. Artifact persistence and source-free reconstruction**

## **8.1. Property-policy persistence is materially improved**

The earlier plan identified two independent property-policy representations: one in `TestRegistration` and another reconstructed by runtime execution from privileged attribute state.

The latest changes address this directly.

### **Import side**

[`telos-semantic/src/artifact/import.rs#L8581-L8605`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/artifact/import.rs?utm_source=chatgpt.com#L8581-L8605)

Artifact import now passes framework authority, imported privileged attributes and the static-value store into `import_catalog_product`.

### **Execution side**

[`telos-core/src/modules/package_executable.rs#L1359-L1390`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-core/src/modules/package_executable.rs?utm_source=chatgpt.com#L1359-L1390)

The property adapter now reads:

```
owner_gen
    .snapshot
    .testing_registrations
    .entries
    .iter()
    .find(|entry| {
        entry.kind == TestRegistrationKind::Property
            && &entry.callable == callable
    })
```

and obtains the effective property policy from that registration.

This is the correct direction. Runtime execution is now consuming the canonical registration product rather than independently extracting attribute policy.

The intended invariant is:

```
Source registration product
    ↓
Artifact projection
    ↓
Imported registration product
    ↓
Private property adapter
```

The runtime adapter should not need to know how the semantic registration policy was produced.

## **8.2. ART-01 — Imported registration identity is still reconstructed descriptively**

**Primary implementation:** [`telos-semantic/src/testing_attribute.rs#L22-L100`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/testing_attribute.rs?utm_source=chatgpt.com#L22-L100)

The import implementation currently searches callable signatures using a combination of:

```
callable.local == local

callable.selector.encode() == selector_text

callable.module().path.components()
    // rendered and joined
    == row.module

signature.owner.name.as_ref() == row.owner

signature.parameters.len()
    == row.parameter_count as usize
```

It rejects zero matches and ambiguous matches, which is appropriate defensive behavior.

However, this is still identity reconstruction from descriptive catalog fields.

It conflicts with one of the central design invariants of the completion plan:

```
Public catalog descriptor
    ≠
Private executable callable authority
```

The compiler already has:

```
TestEntryAuthorityV1

TestEntryAuthoritySectionV1

StableCallableRef

TestEntryId
```

Those structures should provide the exact callable binding used by source-free semantic reconstruction.

### **Recommended final contract**

```
TEST_CATALOG_V2 row
    │
    │ TestEntryId
    ▼
TEST_ENTRIES authority
    │
    │ StableCallableRef
    ▼
Canonical imported CallableId
    │
    ▼
Imported TestRegistration
```

Catalog fields should subsequently be cross-checked against that exact callable. They should not be the primary means of discovering it.

If the private entry-authority section is not currently available at the point where the semantic snapshot is reconstructed, adjust the existing admission order or pass a validated binding into the importer.

There is no need to expose private callable authority through the public catalog.

### **Why this matters**

Consider two package dependencies containing identically named modules, owners and selectors. Descriptive matching can become ambiguous even though their canonical package and callable identities are distinct.

Exact authority resolution also avoids making artifact compatibility dependent on how module paths and selector display strings are encoded.

## **8.3. ART-02 — Property-policy completeness and registration cross-validation**

The new import implementation performs:

```
let property_policy = if kind == TestRegistrationKind::Property {
    extract_property_policy_for_callable(
        authority,
        privileged,
        values,
        callable,
    )
} else {
    EffectivePropertyPolicy::default()
};
```

This reconstructs property policy from persisted attribute effects without replaying source hooks. That is architecturally sound.

The remaining concern is whether reconstruction can silently produce a default or partial policy when expected authority or persisted metadata is absent.

For example, if an artifact's original property options included 25 generated examples and explicit examples, an imported registration should not silently execute with default settings because framework authority was unavailable during import.

The distinction must be explicit:

```
No property policy declared
    → valid default policy.

Property policy declared and persisted
    → reconstruct exact policy.

Required property metadata missing or invalid
    → reject inconsistent artifact.
```

Review the behavior of `extract_property_policy_for_callable` under missing, malformed, duplicate or unauthorized policy contributions.

The current round-trip test introduced in `package_artifact.rs` covers settings and the presence of one explicit example. Expand it to verify:

| Surface                         | Acceptance criterion                          |
| ------------------------------- | --------------------------------------------- |
| Settings                        | Every effective field survives import         |
| Explicit examples               | Exact values and ordering survive             |
| Strategy configuration          | Exact binding and static values survive       |
| Tags and timeout                | Catalog and canonical policy agree            |
| Isolation and skip              | Same effective policy before and after import |
| Duplicate or conflicting policy | Deterministic rejection                       |
| Unauthorized registration key   | No compiler registration authority            |
| Missing persisted policy        | No silent semantic degradation                |

The existing design intentionally excludes some source-only details, such as ranges, from imported registrations. Semantic equivalence therefore should compare the relevant canonical projection, not demand literal equality of every source-only field.

## **8.4. ATTR001 artifact and runtime certification**

The attached plan's sections concerning staging, publication, representation and VM capability ownership remain applicable. There is no evidence in these three commits that those subsystems require a redesign.

The architectural responsibilities remain:

| Subsystem                | Canonical implementation                      |
| ------------------------ | --------------------------------------------- |
| Attribute phase ordering | `telos-semantic/src/attribute_staging.rs`     |
| Effect recording         | `telos-semantic/src/attribute_context.rs`     |
| Publication              | `telos-semantic/src/attribute_publication.rs` |
| Declaration transaction  | `telos-core/src/compiler/attribute_plan.rs`   |
| Artifact representation  | `telos-compiler-artifact/src/attribute.rs`    |
| Runtime capabilities     | `telos-core/src/vm/attribute.rs`              |

Required final certification must prove that imported attribute effects are equivalent to the frozen source compilation result, that loading does not replay hooks, and that private mediation/storage capabilities cannot be fabricated through public descriptive metadata.

The existing snapshot-field manifest should remain exhaustive. Update stale comments and persistence dispositions where necessary, but do not mark a field `SourceOnly` merely to avoid fixing incomplete reconstruction.&#x20;

plan-completion2.md



# **9. Archon workspace planning — C2–C4**

The latest Archon changes are substantial. This is no longer the incomplete planner described in the original document.

The earlier plan proposed:

```
struct WorkspaceTestPlan {
    packages: Vec<CatalogedPackage>,
    source_shard_cursor: usize,
}
```

as the problematic previous state.

The current implementation has actual planned target types.

## **9.1. Implemented architecture**

[`archon/src/cli.rs#L5435-L5555`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L5435-L5555)

```
struct PlannedRuntimeTest {
    stable_test_id: StableTestId,
    entry_id: TestEntryId,
    ordinal: u32,
}
```

```
struct PlannedV2Target {
    package_name: String,
    package_version: String,
    target_id: target::TargetId,

    // Presentation and artifact locations.

    artifact_identity: ArtifactIdentity,
    selected_tests: Vec<PlannedRuntimeTest>,
    loaded: LoadedPackageArtifact,
    execution: PreparedDirectTestExecution,

    // Runtime policy and history bookkeeping.
}
```

```
struct WorkspaceTestPlan {
    run_identity: String,
    root_seed: i64,
    packages: Vec<PlannedPackage>,
}
```

The source lane has also been split into explicit discovery, planning and execution:

```
pub fn discover_source_tests(...) -> Result<...>

pub fn plan_source_tests(...) -> PlannedSourceSuite

pub fn execute_source_plan(...) -> SourceLaneReport
```

This directly addresses the original C2–C4 architectural requirements.

### **What is now correctly implemented**

| Requirement                                           | Current state                  |
| ----------------------------------------------------- | ------------------------------ |
| Collect runtime descriptors before selection          | Implemented                    |
| Discover source fixtures before execution             | Implemented                    |
| Validate explicit IDs globally                        | Implemented for execution mode |
| Share a workspace shard cursor                        | Implemented                    |
| Move `--changed` decisions into planning              | Implemented                    |
| Prepare V2 executable entries before first invocation | Implemented                    |
| Execute source selections without rediscovery         | Implemented                    |
| Move legacy capability checks before execution        | Substantially implemented      |
| Separate cataloged from planned target state          | Implemented                    |

The appropriate next step is targeted correctness hardening, not another wholesale planner rewrite.

## **9.2. ARC-01 — Static inspection bypasses canonical planning**

P1 · CLI consistency

**Primary implementation:** [`WorkspaceTestCatalog::collect_package`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L5573-L5750)

The normal execution path constructs cataloged targets and subsequently calls `WorkspaceTestCatalog::plan`.

By contrast, `--list` and `--catalog` take early-return paths during collection:

```
if request.catalog {
    let printed = print_test_catalog(
        // ...
    )?;

    // ...

    continue;
}
```

```
if request.list && print_test_catalog(...) ? {
    // ...
    continue;
}
```

Later, `WorkspaceTestCatalog::plan` returns an empty execution plan for both inspection modes.

Explicit-ID validation is also disabled for those modes:

```
let validate_ids = !args.list && !args.catalog;
```

This means the branch still contains separate modern selection paths for inspection and execution.

### **Required distinction**

`--catalog` may intentionally expose the complete descriptive catalog. `--list` may intentionally expose the selected test population. Those do not need identical output semantics.

They should nevertheless share the same authoritative descriptor set, identity validation and selector definitions.

The recommended model is:

A modern `--list` should never invoke guest test code. Legacy reflective listing should remain explicitly classified as a compatibility exception.

### **Required acceptance cases**

```
archon test --list

archon test --list --filter parser

archon test --list --id <known-id>

archon test --list --id <unknown-id>

archon test --list --shard 1/2

archon test --catalog

archon test --filter parser
```

For selection-aware listing, the displayed test IDs should correspond to the actual planned execution population.

Define and document which selectors are supported by `--catalog`. Reject unsupported combinations rather than silently applying inconsistent semantics.

## **9.3. ARC-02 — Replay must resolve one exact property before execution**

**Files:**

`archon/src/cli.rs`

- [`parse_replay_test_id`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L4696-L4713)
- [`WorkspaceTestCatalog::plan`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L5755-L6050)
- [`run_test_command`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L6385-L6410)

The current replay preprocessing extracts the stable test ID from the token and adds it to the explicit-ID selection when no IDs were supplied.

However, this logic accepts multiple explicit IDs as long as one of them matches the replay ID:

```
if !ids.is_empty()
    && !ids.iter().any(|id| {
        id.eq_ignore_ascii_case(&replay_id)
    })
{
    return Err(/* conflicting ID */);
}

if ids.is_empty() {
    ids.push(replay_id);
}
```

The planner then checks whether the matching selected registration is a property. It does not establish that exactly one final selected registration corresponds to the replay token.

Furthermore, `parse_replay_test_id` validates the token prefix and ID but does not validate the actual choice payload; it binds that part as `_choices`.

### **Required replay semantics**

A replay request is not simply another textual filter.

```
Replay token
    ↓
Decode token format
    ↓
Resolve exact StableTestId
    ↓
Resolve exactly one property registration
    ↓
Validate artifact and private entry
    ↓
Validate replay payload
    ↓
Freeze one replay invocation
```

The existing Hypothesis replay codec should own token interpretation. Archon should not implement a second incompatible codec.

The planner must reject contradictory filters, explicit IDs or shard selection that remove the replay target. It must not report successful execution of zero tests.

| Request                                        | Expected behavior                            |
| ---------------------------------------------- | -------------------------------------------- |
| Valid token for one property                   | Execute exact replay                         |
| Token for ordinary `@test`                     | Reject                                       |
| Unknown stable ID                              | Reject before execution                      |
| Malformed choice payload                       | Reject                                       |
| Multiple incompatible explicit IDs             | Reject                                       |
| Filter excludes replay property                | Reject                                       |
| Selected shard excludes replay property        | Reject or disallow combination               |
| Token refers to a skipped property             | Explicitly report that replay cannot execute |
| Token valid across compatible artifact rebuild | Resolve current private entry                |

The choice sequence's compatibility with a particular property-generation structure may require runtime validation. Structural token validation and target resolution, however, should occur before unrelated test execution.

## **9.4. ARC-03 — Test and benchmark history require separate execution domains**

The current persisted successful-artifact history is keyed through:

[`test_state_target_key`, cli.rs#L5397-L5411](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com#L5397-L5411)

```
format!("{package}::lib")
```

or a corresponding structured target projection.

In planning, `record_passed_artifact` is derived from whether explicit filters, IDs, kinds, tags, replay, failed-history or shard restrictions were supplied.

But default kind selection is different between:

```
archon test
```

and:

```
archon bench
```

The default execution populations are:

```
test:
    Test ∪ Example ∪ Property

bench:
    Bench
```

A default run can therefore be considered nonpartial even when it executes only one of those populations.

This creates a potential history collision if both operations persist the same target artifact identity under the same state key.

### **Example**

```
Artifact A contains:
    10 tests
    2 properties
    3 benchmarks

archon bench
    → benchmarks pass
    → artifact A recorded as passed

archon test --changed
    → artifact A appears unchanged
    → test population may be skipped
```

The reverse direction is equally problematic.

A successful-artifact record must represent what was actually certified.

### **Required state model**

Keep the current modest history scope, but include the execution domain.

Conceptually:

```
struct PassedTargetKey {
    package: PackageIdentity,
    target: TargetId,
    domain: ExecutionDomain,
}

enum ExecutionDomain {
    RuntimeTests,
    RegisteredBenchmarks,
}
```

The serialized implementation can remain simple. A schema change is justified only if required to distinguish the domains safely.

Do not expand this into per-test changed analysis, benchmark baseline storage or flakiness tracking.

The acceptance test should prove that passing benchmarks cannot certify normal tests and vice versa, and that partial runs cannot falsely mark a complete target population successful.

## **9.5. ARC-04 — Run identity and planned/prepared authority**

The new `WorkspaceTestPlan` contains:

```
run_identity: String
```

but the planner initializes it to:

```
let run_identity = "archon:run".to_string();
```

while V2 execution requests use:

```
run_identity: format!(
    "archon:{}",
    v2.display_prefix,
),
```

These are different identity sources. The workspace field is currently not used as the single run identity governing all prepared entries.

The planner also retains both:

```
selected_tests: Vec<PlannedRuntimeTest>

execution: PreparedDirectTestExecution
```

The execution phase uses the prepared representation.

Retaining both is defensible if one is a descriptive projection and the other is executable authority. It is unnecessary if both independently encode the same selection without an enforced correspondence.

### **Required final shape**

Use one run identity generated according to the existing execution protocol. Preserve the root seed separately so deterministic property behavior does not depend on an ephemeral run ID.

The relationship should be:

```
Workspace run
    ├── Runtime target A
    │     ├── Test ID 1 / ordinal 0
    │     └── Test ID 2 / ordinal 0
    ├── Runtime target B
    └── Source fixture suite
```

The run identity, stable test ID and invocation ordinal must have clearly defined meanings. A constant string is acceptable only if the protocol deliberately treats it as a label rather than a unique run identifier; in that case, name it accordingly.

There is also residual planner logic in `prepare_v2_direct_plan`. The latest implementation has effectively moved much of its responsibility into `WorkspaceTestCatalog::plan`.

Audit its remaining call sites. Consolidate duplicated planning logic rather than leave two independently maintained V2 selection implementations.

This cleanup should follow functional stabilization.

# **10. Legacy compatibility and source-lane isolation — C10**

Legacy support is the area where the new selection-free execution guarantee requires the most qualification.

## **10.1. Distinguish cataloged legacy from uncataloged legacy**

| Lane               | Catalog available           | Host can freeze exact test selection? |
| ------------------ | --------------------------- | ------------------------------------- |
| Modern V2          | Yes                         | Yes                                   |
| Cataloged V1       | Yes                         | Within legacy protocol limits         |
| Uncataloged legacy | No                          | Not necessarily                       |
| Source fixture     | Yes, discovered descriptors | Yes                                   |

The new mixed legacy/modern explicit-ID validation is an improvement: when a missing requested ID cannot be proven globally unknown because an uncataloged legacy target exists, the planner reports a catalog capability error.

The latest commit adds relevant vertical tests:

- [`mixed_modern_and_legacy_explicit_id_reports_no_catalog_before_execution`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/tests/vertical.rs?utm_source=chatgpt.com#L1311)
- [`workspace_sharding_partitions_across_v2_and_source_lanes_deterministically`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/tests/vertical.rs?utm_source=chatgpt.com#L1363)

These are important additions and should remain.

### **Residual requirements**

A V1 plan may still transport `ARCHON_TEST_FILTER` and selected-test environment variables to a guest harness. That is legacy protocol compatibility, not a guarantee that the guest obeys an exact modern private-entry plan.

The documentation should make that limitation explicit rather than claim every legacy lane is fully selection-free.

Additionally, legacy artifacts are reread during planning for verification and then subsequently launched from paths. Ensure that a changed artifact cannot be substituted after plan validation without detection.

For modern V2 execution, the already admitted `LoadedPackageArtifact` and exact entry authority should remain authoritative. For subprocess isolation, any necessary artifact reopening must revalidate the same planned generation.

## **10.2. Source fixtures must remain independent of runtime compilation**

[`archon/src/source_test/mod.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/source_test/mod.rs?utm_source=chatgpt.com)

The new split into `discover_source_tests`, `plan_source_tests` and `execute_source_plan` correctly moves source selection outside execution.

However, source discovery in `collect_package` currently follows runtime artifact construction. Consequently, a combined-lane invocation that fails while building a runtime target may terminate before source fixtures have been cataloged.

The existing invariant is:

```
ARCH-TEST-SOURCE-PRE-ARTIFACT
```

Source-only commands should remain fully functional even when a package's runtime target is invalid. For combined-lane execution, decide whether a runtime build failure aborts the entire invocation or is reported alongside source-lane results.

Both are defensible policies, but source catalog discovery itself should not require successful runtime artifact construction.

Do not hide the distinction behind an automatic fallback.

## **10.3. Host lifecycle remains authoritative**

Preserve the direct execution lifecycle:

```
Host prepares invocation
    ↓
Host records TestStarted
    ↓
Guest executes
    ↓
Host records exactly one terminal outcome
```

The following terminal states must remain distinct:

```
Passed
Failed
Skipped
TimedOut
Crashed
Cancelled
```

Guest output such as:

```
##archon-test ...
```

must remain ordinary guest output in V2. It cannot manufacture a passing result, create an unplanned test identity or overwrite a host-recorded terminal outcome.

Test malformed guest output, duplicate terminal notifications, timeouts, crashes, partial subprocess results, and cancellation after a test starts.

# **11. Package stabilization and acceptance — C9**

Package compilation is now one of the most productive ways to expose integration defects in Telos. Unlike synthetic Rust fixtures, the packages exercise realistic combinations of generic typing, module resolution, static evaluation, attribute protocols, dispatch, artifact generation and runtime behavior.

The important rule is to distinguish three types of failures:

| Category                                                  | Resolution                                                        |
| --------------------------------------------------------- | ----------------------------------------------------------------- |
| Package uses obsolete or invalid Telos syntax             | Fix package source                                                |
| Package uses valid Telos syntax but compiler rejects it   | Fix compiler                                                      |
| Package depends on a language feature not yet implemented | Rewrite using supported semantics or explicitly defer the feature |

Do not make the compiler progressively more permissive merely to get the packages compiling.

## **11.1. Recommended package completion order**

1

**testkit**

Passing

Foundational testing framework

2

**infra**

Passing

Regression sentinel

3

**slotmap**

Next

Import selector corrections

4

**attributes**

Next

Syntax and protocol conformance

5

**cli**

Open

Parse and interface corrections

6

**uuid**

Open

Inference, equality and hashing

7

**hypothesis**

Open

Generator and property runtime typing

8

**weave**

Open

Complex attribute and mediation integration

The package ordering reflects implementation complexity, not package dependency order. The Hypothesis package will need to be stabilized earlier wherever its production artifact blocks another required integration test.

The original failure inventory is supplied by the handoff. The exact current compiler diagnostics for every package still need to be reproduced locally.&#x20;

Pasted text.txt



## **11.2.&#x20;**`slotmap`**&#x20;— immediate package migration fix**

**Priority:** High immediate return; low expected implementation complexity.

The remaining reported issue is selector-aware import syntax.

The existing source reportedly contains:

```
from testkit.assertions import expect, expectEqual
```

Where those declarations expose callable selectors, the import should use their actual callable shape:

```
from testkit.assertions import expect(_), expectEqual(_, _)
```

Verify the declaration signatures in:

[`packages/testkit/src/assertions.telos`](https://github.com/telos-lang/telos/blob/d25717f6c/packages/testkit/src/assertions.telos?utm_source=chatgpt.com)

The newly added `packages/slotmap/tests/.telos` marker addresses directory participation in the normal module graph.

### **Completion requirements**

Check that the test root is recognized, that assertions resolve through exported selectors, and that `@test` declarations are registered through the semantic product.

Then verify the slot-map behavioral contract, particularly stale handle rejection, generation changes after slot reuse, removal, insertion, capacity growth and iteration.

`slotmap` should not require another testing abstraction or dedicated harness implementation.

## **11.3.&#x20;**`attributes`**&#x20;— finish syntax and protocol migration**

**Priority:** High architectural value; initially straightforward.

The handoff reports remaining standalone opening braces in the following modules:

```
packages/attributes/src/
    trace.telos
    dynamic_trace.telos
    route.telos
    clamped.telos
    default_int.telos
    counted.telos
    registered_test.telos
    deprecated.telos
```

The latest commit already fixes the corresponding syntax in `traced_getter.telos`.

Start with a targeted migration to the current parser-supported declaration layout:

```
impl SomeProtocol<SomeTarget> for SomeAttribute {
    // ...
}
```

Do not globally change parser newline behavior for this package. If multiline declaration headers are meant to support a detached opening brace according to the language specification, treat that as a separate parser defect with a dedicated grammar regression.

### **Beyond parsing**

This package should serve as the basic executable acceptance suite for ATTR001.

| Module            | Required behavioral proof                                             |
| ----------------- | --------------------------------------------------------------------- |
| `trace`           | Invocation interception or tracing follows the declared protocol      |
| `dynamic_trace`   | Dynamic mediation is installed and invoked correctly                  |
| `route`           | Route-sensitive behavior preserves selector and callable authority    |
| `clamped`         | Storage/value transformation respects logical field typing            |
| `default_int`     | Default initialization is applied through the correct attribute phase |
| `counted`         | Repeated invocation and hidden state behave correctly                 |
| `registered_test` | Typed registration keys produce canonical testing entries             |
| `deprecated`      | Deprecation behavior follows the intended diagnostic/runtime contract |
| `traced_getter`   | Getter mediation preserves the original result                        |

The exact behavioral assertions should follow each package declaration's existing contract.

For attributes that affect executable behavior, test both source execution and artifact-backed execution.

## **11.4.&#x20;**`cli`**&#x20;— parsing and public interface stabilization**

**Priority:** Moderate immediate implementation complexity.

The latest commit changes the multiline implementation header in `packages/cli/src/command.telos`, but the handoff still reports a parse failure in `cli.telos`.

Relevant source:

```
packages/cli/src/cli.telos
packages/cli/src/command.telos
packages/cli/src/.telos
packages/cli/tests/
```

The first pass should repair the parser-level errors without redesigning the CLI abstraction.

Then validate:

- Public exports and exact callable selectors.
- Generic command and argument definitions.
- Construction and dispatch of command abstractions.
- Argument validation and error reporting.
- Test-target discovery and registration.
- Compilation when consumed as an external package artifact.

An important distinction: the `cli` Telos package is itself a library under test. Its acceptance must not be confused with the correctness of the Rust implementation of Archon or `telos-cli`.

## **11.5.&#x20;**`uuid`**&#x20;— contextual inference and hash conformance**

**Priority:** Moderate; may expose genuine compiler or type-model defects.

The reported failures in `representation.telos` concern an underconstrained `None` value and missing `Hash` conformance for `UUID`.

These should be investigated separately.

### **A. Underconstrained&#x20;**`None`

A generic absence value requires enough contextual type information to determine the intended optional type.

The desired semantic behavior is approximately:

```
Expected result type: Option<T>

Expression: None

Resolution:
    None instantiated in Option<T>
```

If the enclosing return contract or assignment already provides a complete expected optional type, rejecting the expression may indicate a contextual type propagation defect.

If the source provides no such context, fix the source by supplying the supported explicit type information.

Do not introduce an arbitrary default generic argument for `None`.

### **B. UUID hashing**

`UUID` equality and hashing must describe the same value identity.

```
a == b
    ⇒ hash(a) == hash(b)
```

A UUID's canonical binary representation is generally the appropriate basis for these operations.

Inspect the existing UUID representation and Universe hash protocol before implementing the conformance. Do not hash a process-local object identity or a noncanonical display string if equality is defined structurally.

### **Acceptance requirements**

Test canonical parse/render behavior, byte representation round-tripping, equality, equal-value hash consistency, inequality, dictionary/set participation where applicable, and invalid input handling.

The newly added test directory marker should enable these tests to participate through ordinary topology.

## **11.6.&#x20;**`hypothesis`**&#x20;— generator typing and private property execution**

**Priority:** High architectural importance.

The handoff identifies two immediate source/type-checking failures in `dynamic.telos`.

### **A. Integer division returning&#x20;**`Float`

The reported expression:

```
b / 16
```

produces `Float` where an integer result is required.

If this is a hexadecimal or byte decomposition operation, the intended computation is integer quotient and remainder.

Mathematically:

```
quotient  = floor(b / 16)
remainder = b mod 16
```

For unsigned byte decomposition, those operations produce integer nibble values.

Use the canonical integer-division or bitwise API supported by Universe. Do not alter the semantics of `/` globally to make this expression compile.

### **B. String equality versus&#x20;**`Object`

The handoff also reports an equality call where a `String` operand is rejected against an expected `Object`.

This deserves compiler-level investigation if it occurs in ordinary, well-typed String equality.

Before changing the package, establish the exact resolved callable and relation:

```
Receiver type:
    String

Argument type:
    String

Selected equality signature:
    ==(_ other: Object) -> Bool

Required semantic proof:
    Argument assignability to Object
```

Possible causes include an incorrect route selection, missing nominal assignability, stale external hierarchy facts, an inappropriate native signature projection, or a genuine mismatch between the intended and declared equality interface.

These are different defects. Do not blanket-cast every String to `Object` or weaken assignability.

### **C. Property registration and generation**

Relevant files:

```
packages/hypothesis/src/property/property.telos

telos-semantic/src/testing_attribute.rs

telos-core/src/modules/package_executable.rs

telos-core/src/modules/package_artifact.rs
```

Once Hypothesis compiles, use it to certify:

| Property subsystem          | Required acceptance                                |
| --------------------------- | -------------------------------------------------- |
| Registration                | Recognized typed key publishes property entry      |
| Argument generation         | Parameter types determine valid generator bindings |
| Explicit examples           | Executed with correct argument packs               |
| Settings                    | Effective policy honored                           |
| Random generation           | Deterministic given the seed contract              |
| Shrinking                   | Produces valid smaller failing examples            |
| Replay                      | Reproduces an exact failed property                |
| Artifact import             | Restores equivalent registration policy            |
| Failure reporting           | Host records correct terminal result               |
| Unsupported parameter shape | Rejected before unsafe invocation                  |

The newly added property-policy round-trip test in `package_artifact.rs` itself builds the real Hypothesis package. Its successful execution therefore depends on closing the package's current production compilation failures.

This is a strong reason to stabilize Hypothesis before treating C1 and artifact-policy certification as closed.

## **11.7.&#x20;**`weave`**&#x20;— final complex ATTR001 acceptance package**

**Priority:** High architectural value; comparatively complex.

The external `DeclarationSurface(Object)` fingerprint mismatch is reported as resolved. The package now reaches semantic analysis of:

```
aspects_test.telos
cache_attributes_test.telos
```

That is significant progress, but not successful package acceptance.

Weave is especially valuable because it exercises attribute composition as a library feature rather than a compiler special case.

Relevant implementation surfaces include:

[`packages/weave/src/attributes/`](https://github.com/telos-lang/telos/tree/d25717f6c/packages/weave/src/attributes?utm_source=chatgpt.com)

```
@lru
@cached
@retry
@metered
@circuitBreaker
@rateLimit
```

The completion requirements should focus on the semantic and runtime contracts these features already intend to provide.

### **Required behavioral invariants**

| Feature            | Core acceptance                                         |
| ------------------ | ------------------------------------------------------- |
| Caching            | Repeated equivalent calls reuse cached results          |
| LRU                | Eviction follows capacity and recency policy            |
| Retry              | Invocation count and termination follow policy          |
| Metering           | Correct invocation and measurement state                |
| Circuit breaker    | State transitions follow failure/recovery policy        |
| Rate limiting      | Limits are enforced consistently                        |
| Composition        | Staging and mediation order remain deterministic        |
| Class/instance use | State belongs to the correct receiver or declared owner |
| Artifact execution | Behavior matches source execution                       |

Weave should also test failure paths: forwarding failures, reentrant behavior where supported, and cleanup after unsuccessful invocation.

The architectural requirement remains that these attributes are expressed through generic Telos attribute protocols. Do not introduce compiler or VM special cases for individual Weave attributes.

# **12. Universe and external semantic authority — C7**

The regenerated Universe artifact passed:

```
TELOS_UNIVERSE_ARTIFACT_STRICT=1 \
TELOS_UNIVERSE_SOURCE=embedded \
cargo test -p telos-core \
    --test core \
    committed_universe_artifact_is_current
```

This is a reported successful local check and should be preserved as a milestone.&#x20;

Pasted text.txt



However, the semantic fixes remaining in C5–C6 may change compiler metadata or artifact fingerprints. C7 must therefore be reopened for final recertification after those changes.

## **12.1. External declaration-surface ownership**

The handoff documents the `DeclarationSurface(Object)` external fingerprint mismatch encountered while building Weave.

The latest commit prevents several bootstrap publication paths from overwriting already-current external query products:

```
if self.db.is_dependency_current(&key) {
    self.db.metrics().record_hit();
    continue;
}
```

It also restricts inherent-implementation surface publication:

```
if current_modules.contains(&target.module) {
    let _ = query_bootstrap_declaration_surface(
        // ...
    );
}
```

These guards address the immediate symptom.

The deeper architectural distinction is:

```
External canonical declaration authority
    ≠
Current workspace's effective view of that declaration
```

If the current workspace legitimately contributes behavior affecting an externally defined declaration, that contribution should be represented through the appropriate workspace-owned implementation or dispatch product—not by rewriting the original admitted declaration authority.

### **Completion requirements**

Establish an explicit distinction between:

| Product                                       | Owner                                |
| --------------------------------------------- | ------------------------------------ |
| Imported declaration shell                    | External artifact                    |
| Imported declaration surface                  | External artifact                    |
| Imported callable signature                   | External artifact                    |
| Current workspace implementation contribution | Current semantic session             |
| Effective receiver-relative dispatch          | Appropriate derived semantic product |

Test the case where two independently compiled consumer packages import the same Universe artifact but contribute different legitimate implementation contexts.

Neither should mutate the other package's external semantic authority.

The source, warm-session and source-free fingerprints of the shared external products must remain stable.

## **12.2. Universe catalog and resolver certification**

The relevant source ownership remains:

```
telos-modules/src/builtin.rs
telos-modules/src/builtin_interface.rs
telos-modules/src/resolver.rs
```

Verify that root convenience imports, relative imports, canonical declarations and re-exports refer to the same Universe-owned identities.

The following must not become separate semantic authorities:

```
Embedded Universe source
Repository Universe source
Generated declaration catalog
Committed Universe artifact
```

They are different realizations or projections of the same defined standard-library authority.

Artifact regeneration should happen once the remaining semantic and compiler changes stabilize. Repeated regeneration after every partial change can obscure the distinction between a corrected artifact and a newly blessed inconsistent artifact.

# **13. Heap representation and the&#x20;**`Object`**&#x20;invariant**

The original plan's requirement that `Object` remain 48 bytes should be retained.

Relevant files:

[`telos-core/src/heap/object.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-core/src/heap/object.rs?utm_source=chatgpt.com)

[`telos-core/src/heap/persistent_hash.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-core/src/heap/persistent_hash.rs?utm_source=chatgpt.com)

```
object_slot_size_is_unaltered
```

Boxing `BoundMethodObject` restores the desired size of the general heap object representation, at the expense of a potential allocation and indirection cost when bound methods are created.

This is an appropriate architectural trade-off because increasing the size of the general object enum affects every heap slot, while boxing a particular variant localizes the cost.

The remaining requirement is performance certification, not redesign.

### **Heap object-slot footprint**

Illustrative comparison using a hypothetical larger object representation. Excludes separately allocated payloads and allocator overhead.

Object slots

## **2,800,000**

Hypothetical alternative object size

56 B64 B72 B

Current 48-byte representation

128.17 MiB

Alternative 64-byte representation

170.90 MiB

Object-slot memory saved by the 48-byte representation

# **42.72 MiB**

A focused bound-method performance benchmark should measure allocation count, method binding throughput, garbage collection pressure and invocation overhead.

That is a useful performance sentinel but is not as urgent as semantic correctness and package acceptance.

# **14. Recommended implementation program**

I would replace the remaining portion of the original C0–C12 sequence with seven bounded completion work packages.

The original stage design remains useful for tracking closure, but the actual implementation order should group related defects rather than require every stage to be completed strictly numerically.

## **S1 — Baseline and immediate corrections**

**Objective:** Remove stale fixtures and low-complexity package errors before investigating deeper compiler behavior.

| Task | Implementation requirement                                       |
| ---- | ---------------------------------------------------------------- |
| S1.1 | Capture exact HEAD failure inventory                             |
| S1.2 | Correct `module_functions::f4` for typed routes                  |
| S1.3 | Correct stale non-base superclass fixtures                       |
| S1.4 | Rerun high-fanout, PA9 and nominal binder tests                  |
| S1.5 | Fix Slotmap assertion imports                                    |
| S1.6 | Fix remaining Attributes implementation-header syntax            |
| S1.7 | Fix reported CLI parser errors                                   |
| S1.8 | Determine whether the labeled pack fixture uses supported syntax |

**Exit criterion:** All remaining failures represent genuine unresolved implementation behavior rather than known obsolete fixtures or straightforward syntax migration.

## **S2 — Semantic dependency correctness**

**Objective:** Establish deterministic canonical semantic publication.

| Task | Implementation requirement                                     |
| ---- | -------------------------------------------------------------- |
| S2.1 | Enforce declaration-surface revalidation postconditions        |
| S2.2 | Resolve hierarchy cycles and parent-surface scheduling         |
| S2.3 | Unify callable return knowledge publication                    |
| S2.4 | Verify synthetic module-owner dependencies                     |
| S2.5 | Correct initializer refresh ordering and precision             |
| S2.6 | Retire obsolete module-route and declaration products          |
| S2.7 | Close trait, conformance and generic-contract regressions      |
| S2.8 | Close data-case identity invalidation                          |
| S2.9 | Replace fragile parity comparisons with structural projections |

**Exit criterion:** All incremental semantic regression suites pass without global invalidation, weakened assertions or stale semantic products.

## **S3 — Testing authority and artifact equivalence**

**Objective:** Complete C1 and the source-free registration contract.

| Task | Implementation requirement                                             |
| ---- | ---------------------------------------------------------------------- |
| S3.1 | Remove name-derived artifact framework authorization                   |
| S3.2 | Unify canonical framework designation across source and artifact paths |
| S3.3 | Add source-free spoof-package negative tests                           |
| S3.4 | Certify inferred `Unit` registration end-to-end                        |
| S3.5 | Resolve imported registrations through exact private callable bindings |
| S3.6 | Validate complete property-policy reconstruction                       |
| S3.7 | Certify external semantic authority preservation                       |
| S3.8 | Run ATTR001 artifact and runtime parity suites                         |

**Exit criterion:** A testing registration has the same semantic meaning and authorization regardless of whether it originates from source or a validated artifact.

## **S4 — Archon planning and compatibility completion**

**Objective:** Establish one authoritative workspace planning boundary.

| Task | Implementation requirement                                           |
| ---- | -------------------------------------------------------------------- |
| S4.1 | Consolidate modern static inspection with catalog/planning authority |
| S4.2 | Complete replay target resolution                                    |
| S4.3 | Validate malformed replay payloads                                   |
| S4.4 | Separate test and benchmark successful-artifact history              |
| S4.5 | Establish a coherent run identity contract                           |
| S4.6 | Consolidate duplicate V2 planning helpers                            |
| S4.7 | Certify deterministic mixed runtime/source sharding                  |
| S4.8 | Isolate cataloged and uncataloged legacy behavior                    |
| S4.9 | Certify host lifecycle and stale artifact rejection                  |

**Exit criterion:** Every modern invocation is fully selected and validated before execution starts, and legacy limitations are explicitly isolated.

## **S5 — Package acceptance**

**Objective:** Make all eight in-scope packages functional.

| Package    | Target completion                               |
| ---------- | ----------------------------------------------- |
| Testkit    | Preserve passing state                          |
| Infra      | Preserve passing state                          |
| Slotmap    | Compile and execute registered tests            |
| Attributes | Compile and certify generic attribute protocols |
| CLI        | Compile, link and execute tests                 |
| UUID       | Resolve contextual typing and hash conformance  |
| Hypothesis | Complete generator/property/replay acceptance   |
| Weave      | Complete complex attribute/runtime acceptance   |

Package corrections from S1 can proceed in parallel with S2–S4 where they do not depend on unresolved compiler changes.

**Exit criterion:** All eight packages successfully exercise the current testing architecture through Archon.

## **S6 — Integrated certification**

**Objective:** Verify the complete compiler, VM, artifacts and testing stack.

Run the focused crate suites, cross-layer integration tests, source-free execution tests, Universe artifact verification and package acceptance matrix.

Regenerate Universe only after the relevant semantic changes have stabilized.

**Exit criterion:** No known correctness or integration failures remain inside the supported scope.

## **S7 — Release and lifecycle closure**

**Objective:** Make the completion claim reproducible and accurate.

Perform final workspace verification, update lifecycle documentation and record the exact final commit and verification commands.

The URL/URI exception should be documented once as a deliberate scope exclusion, not scattered across implementation workarounds.

# **15. Testing and verification requirements**

The final certification should be substantially stronger than the currently reported `cargo check`.

## **15.1. Focused semantic verification**

Begin with the incremental suite:

```
cargo test -p telos-semantic --test semantic incremental::
```

During development, run affected subsets independently:

```
cargo test -p telos-semantic --test semantic \
    incremental::module_functions

cargo test -p telos-semantic --test semantic \
    incremental::recomputation_metrics

cargo test -p telos-semantic --test semantic \
    incremental::pack_types

cargo test -p telos-semantic --test semantic \
    incremental::traits

cargo test -p telos-semantic --test semantic \
    incremental::derived_conformance

cargo test -p telos-semantic --test semantic \
    incremental::generic_contracts

cargo test -p telos-semantic --test semantic \
    incremental::type_store_revisions
```

Then run the entire semantic crate:

```
cargo test -p telos-semantic --all-targets
```

Focused passing tests are not a substitute for this final full run.

## **15.2. Compiler, artifact and module verification**

```
cargo test -p telos-modules --all-targets

cargo test -p telos-compiler-artifact --all-targets

cargo test -p telos-core --all-targets

cargo test -p archon --all-targets

cargo test -p telos-cli --all-targets
```

The following cross-layer scenarios deserve explicit regression coverage:

| Scenario                     | Required verification                    |
| ---------------------------- | ---------------------------------------- |
| Source testing registration  | Canonical semantic product               |
| Imported registration        | Equivalent callable and policy           |
| Malformed artifact           | Fail-closed admission                    |
| External semantic products   | Fingerprints preserved                   |
| Typed route addition/removal | Cold and warm parity                     |
| Attribute mediation          | Source/artifact behavioral parity        |
| Physical storage             | Logical and physical type separation     |
| Private test invocation      | Exact artifact-bound entry authorization |
| Property replay              | Deterministic reproducibility            |
| Bound methods                | Heap representation invariant preserved  |

## **15.3. Universe verification**

```
TELOS_UNIVERSE_ARTIFACT_STRICT=1 \
TELOS_UNIVERSE_SOURCE=embedded \
cargo test -p telos-core \
    --test core \
    committed_universe_artifact_is_current
```

Also run the existing repository-source and embedded-source verification suites using the supported configuration values.

Do not allow implicit fallback to source rebuilding to conceal an invalid committed artifact.

## **15.4. Real package verification**

Build a fresh release toolchain:

```
cargo build --release -p archon -p telos-cli
```

Use exact binary paths during certification to avoid inadvertently executing stale installed tools.

An illustrative package acceptance driver:

```
#!/usr/bin/env bash

set -euo pipefail

ROOT="$(pwd -P)"
ARCHON="$ROOT/target/release/archon"

packages=(
    testkit
    infra
    slotmap
    attributes
    cli
    uuid
    hypothesis
    weave
)

for package in "${packages[@]}"; do
    printf '\n=== Testing %s ===\n' "$package"

    (
        cd "$ROOT/packages/$package"

        "$ARCHON" test \
            --toolchain "$ROOT"
    )
done
```

This deliberately does not include URL or URI.

Additional acceptance should exercise registered benchmarks where present:

```
archon bench --toolchain "$ROOT"
```

For packages that do not define benchmarks, verify the documented empty-selection behavior.

## **15.5. CLI acceptance matrix**

The final vertical CLI tests should establish the following behavior:

| CLI operation    | Required assertion                          |
| ---------------- | ------------------------------------------- |
| `archon test`    | Test, Example and Property population       |
| `archon bench`   | Registered Bench population                 |
| `--lib`          | Correct library unit variant                |
| `--tests`        | Integration test targets only               |
| `--test NAME`    | Exact named integration target              |
| `--bin NAME`     | Correct binary unit target                  |
| `--lane source`  | Source fixtures without runtime dependency  |
| `--lane runtime` | Runtime registrations only                  |
| `--lane all`     | Canonical combined population               |
| `--filter`       | Correct presentation-based selection        |
| `--id`           | Exact stable identity                       |
| Unknown `--id`   | Fail before invocation                      |
| `--kind`         | Correct registration-kind intersection      |
| `--tag`          | Effective typed metadata selection          |
| `--failed`       | Exact previously failed identities          |
| `--changed`      | Correct target and execution-domain history |
| `--shard`        | Stable, disjoint partitioning               |
| `--list`         | Static selected population                  |
| `--catalog`      | Correct descriptive catalog                 |
| `--no-run`       | Build without invocation                    |
| `--replay`       | One exact property replay                   |
| `--timeout`      | Host-owned timeout result                   |
| Isolation policy | Correct process/VM boundaries               |

Particularly valuable is a vertical test that constructs an invocation with a valid first target and an invalid selection in a later target, then proves that the first target was never executed.

That test directly verifies the global planning boundary.

# **16. Architectural DOs and DON'Ts**

| DO                                                  | DON'T                                               |
| --------------------------------------------------- | --------------------------------------------------- |
| Revalidate exact semantic dependencies              | Globally invalidate the semantic DB                 |
| Compare structural semantic products                | Compare raw store-local type identities             |
| Publish callable knowledge canonically              | Mutate signature projections independently          |
| Resolve hierarchy cycles explicitly                 | Treat unavailable parents as absent parents         |
| Preserve exact module-route dependencies            | Suppress dependencies without replacement           |
| Authenticate framework authority through resolution | Authorize packages solely by name                   |
| Preserve typed registration-key ownership           | Recognize tests by attribute spelling               |
| Use private callable bindings on artifact import    | Reconstruct callable authority from display strings |
| Freeze selections before execution                  | Select additional tests during execution            |
| Maintain separate execution-domain history          | Allow benchmark success to certify tests            |
| Keep legacy compatibility explicit                  | Fall back silently from V2 to legacy reflection     |
| Fix package source where syntax is invalid          | Weaken compiler rules to accept invalid packages    |
| Preserve the 48-byte `Object` invariant             | Regress general heap footprint for convenience      |
| Regenerate artifacts after stabilization            | Repeatedly bless changing semantic outputs          |
| Keep URL/URI explicitly deferred                    | Expand the current program into library design work |

# **17. Consolidated implementation file map**

The following are the primary files and symbols an implementation agent should investigate during closure. This list prioritizes the remaining work rather than repeating every already-completed ATTR001 subsystem.

## **17.1. Compiler and semantic authority**

| File                                                                                                                                                       | Critical symbols                                                                                                                       |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| [`telos-semantic/src/db/mod.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/mod.rs?utm_source=chatgpt.com)                   | `SemanticDb`, `record_dependency`, `is_dependency_current`, `validate_ready`                                                           |
| [`telos-semantic/src/db/query.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/query.rs?utm_source=chatgpt.com)               | `query_declaration_surface`, `query_hierarchy_edge`, `ensure_semantic_dependency_current`, `refresh_callable_signature_in_db`          |
| [`telos-semantic/src/db/fingerprint.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/db/fingerprint.rs?utm_source=chatgpt.com)   | Callable, declaration-surface and effective-route fingerprints                                                                         |
| [`telos-semantic/src/session.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/session.rs?utm_source=chatgpt.com)                 | `main_work_modules`, `revalidate_downstream_callable_body`, `revalidate_conformance_witness_body`, `refresh_inferred_callable_results` |
| [`telos-semantic/src/signature.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/signature.rs?utm_source=chatgpt.com)             | `CallableSemanticSignature`, `published_return_knowledge`, `ReturnContractValidation`                                                  |
| [`telos-semantic/src/checker/context.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/checker/context.rs?utm_source=chatgpt.com) | Synthetic declaration dependency recording                                                                                             |
| [`telos-semantic/src/checker/call.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/checker/call.rs?utm_source=chatgpt.com)       | `apply_route_call`, `apply_resolved_callable_unnormalized_inner`                                                                       |
| [`telos-semantic/src/dispatch.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/dispatch.rs?utm_source=chatgpt.com)               | `SurfaceDispatchResolver`, callable result projections                                                                                 |
| [`telos-semantic/src/effective_route.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/effective_route.rs?utm_source=chatgpt.com) | Effective receiver-relative route authority                                                                                            |

## **17.2. Registration and artifact authority**

| File                                                                                                                                                                         | Critical symbols                                                                                                          |
| ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------- |
| [`telos-modules/src/project.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-modules/src/project.rs?utm_source=chatgpt.com)                                     | `TestingFrameworkPackage`, `ProjectUniverse`, `authorize_testing_framework_project`, `register_package_authority_receipt` |
| [`telos-semantic/src/testing_attribute.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/testing_attribute.rs?utm_source=chatgpt.com)               | `TestingPackageAuthority`, `build_registration_product`, `import_catalog_product`, `validate_primary_registration_shape`  |
| [`telos-semantic/src/artifact/import.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/artifact/import.rs?utm_source=chatgpt.com)                   | Imported semantic snapshot reconstruction                                                                                 |
| [`telos-semantic/src/artifact/manifest.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-semantic/src/artifact/manifest.rs?utm_source=chatgpt.com)               | `SNAPSHOT_FIELD_MANIFEST`                                                                                                 |
| [`telos-compiler-artifact/src/test_catalog_v2.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-compiler-artifact/src/test_catalog_v2.rs?utm_source=chatgpt.com) | `StableTestId`, `ArtifactIdentity`, `TestEntryId`                                                                         |
| [`telos-compiler-artifact/src/test_entries_v1.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-compiler-artifact/src/test_entries_v1.rs?utm_source=chatgpt.com) | Private entry binding and validation                                                                                      |
| [`telos-core/src/modules/package_artifact.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-core/src/modules/package_artifact.rs?utm_source=chatgpt.com)         | Catalog projection and new registration regression tests                                                                  |
| [`telos-core/src/modules/package_executable.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-core/src/modules/package_executable.rs?utm_source=chatgpt.com)     | `LoadedPackageArtifact`, `PreparedDirectTestExecution`, private property adapter                                          |

## **17.3. Archon and testing infrastructure**

| File                                                                                                                                               | Critical symbols                                                                                  |
| -------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| [`archon/src/cli.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/cli.rs?utm_source=chatgpt.com)                                 | `WorkspaceTestCatalog`, `WorkspaceTestPlan`, `execute_plan`, `run_test_command`, `TestStateStore` |
| [`archon/src/test_plan.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/test_plan.rs?utm_source=chatgpt.com)                     | `TestPlanV2`, `TestPlanOptions`, `TestShardSpec`, common selection                                |
| [`archon/src/source_test/mod.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/source_test/mod.rs?utm_source=chatgpt.com)         | `PlannedSourceSuite`, discovery, planning and execution                                           |
| [`archon/src/source_test/fixture.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/source_test/fixture.rs?utm_source=chatgpt.com) | `SourceTestId`, `DiscoveredFixture`                                                               |
| [`archon/src/harness.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/harness.rs?utm_source=chatgpt.com)                         | `CaseRecord`, `EventRecord`, `HarnessSink`, `TargetReport`                                        |
| [`archon/src/supervise.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/supervise.rs?utm_source=chatgpt.com)                     | Watchdog, timeout, crash and restart behavior                                                     |
| [`archon/src/target.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/src/target.rs?utm_source=chatgpt.com)                           | `TargetId`, `SelectedBuildTarget`                                                                 |
| [`telos-modules/src/testing.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/telos-modules/src/testing.rs?utm_source=chatgpt.com)           | `PackageTestTopology`, `EffectiveTestsWorld`, target discovery                                    |
| [`archon/tests/vertical.rs`](https://github.com/telos-lang/telos/blob/d25717f6c/archon/tests/vertical.rs?utm_source=chatgpt.com)                   | End-to-end CLI, replay, history and sharding tests                                                |

# **18. Lifecycle documentation and final certification — C11–C12**

The lifecycle documentation should be reconciled only after the implementation and acceptance results are established.

Relevant records from the original plan:

```
docs/implementation/ATTR001-attributes/
    PROGRAM.md
    CHECKPOINT.md

docs/spec/arch/testing/
    implementation-map.md
    invariants.md

docs/implementation-spec/testing/
    plan-completion.md
    plan-completion2.md
```

The latest commit adds the 2,400-line `plan-completion2.md` document, but parts of it describe the repository state preceding the latest implementation. It should now be treated as a requirements baseline rather than an authoritative live implementation report.

In particular, update its claims about the former minimal `WorkspaceTestPlan`, syntactic return validation, default imported property policy, and selection occurring during execution.

### **Recommended lifecycle distinctions**

Use the project's existing lifecycle vocabulary, but distinguish these states clearly:

| State              | Meaning                                     |
| ------------------ | ------------------------------------------- |
| Implemented        | Required production code exists             |
| Focused tested     | Targeted regressions pass                   |
| Integration tested | Cross-layer behavior passes                 |
| Workspace verified | Full required verification passes           |
| Deferred           | Explicitly excluded from current scope      |
| Complete           | All in-scope closure requirements satisfied |

A clean Git worktree does not imply a complete implementation. A successful `cargo check` does not imply semantic parity. A committed artifact does not imply successful source-free behavior.

## **18.1. Final workspace gates**

```
cargo fmt --all -- --check

cargo clippy --workspace --all-targets -- -D warnings

cargo test --workspace --all-targets

cargo build --release -p archon -p telos-cli
```

Follow these with strict Universe verification and the supported-package acceptance matrix.

If a Rust test explicitly builds the deferred URL/URI package, document the scope conflict and classify it separately. Do not silently exclude arbitrary failing workspace tests or mark an unqualified full-workspace gate as passing when it was not.

The final verification report should capture exact commit SHA, commands executed, results, artifact identity or digest, package acceptance, and explicitly deferred work.

# **19. Final closure checklist**

The following checklist represents the completion requirements for the revised, URL/URI-excluded program.

### **Completion tracker**

2/36 closed

Initialized conservatively using the reported passing package acceptance results. Mark additional requirements when independently certified.

**Semantic compiler**

0/7

Dependency revalidation guarantees currentness

Hierarchy cycles match cold analysis

Callable return evidence is published consistently

Typed module routes pass addition/removal/conflict tests

Incremental trait and generic regressions pass

Data-case identities retire correctly

All semantic crate suites pass

**Registration and artifacts**

0/7

Canonical framework authority is source/artifact symmetric

Source-free spoof packages cannot acquire testing authority

Inferred Unit registration is certified end-to-end

Imported registrations use exact callable authority

Property-policy reconstruction is complete

ATTR001 source/artifact execution parity passes

External semantic fingerprints remain immutable

**Archon**

0/7

Modern listing and execution share selection authority

Replay resolves exactly one property

Test and benchmark history cannot collide

Run identity semantics are consistent

Global sharding is deterministic

Legacy compatibility is isolated

Host lifecycle produces exactly one terminal result

**Package acceptance**

2/8

Testkit passes

Infra passes

Slotmap passes

Attributes passes

CLI passes

UUID passes

Hypothesis passes

Weave passes

**Release certification**

0/7

Strict Universe artifact currency passes

Object remains 48 bytes

Workspace formatting passes

Workspace Clippy passes

Full supported workspace tests pass

Release toolchain builds and runs

Lifecycle documents reflect exact final state

&#x20;Copy checklist

Reset

The checklist deliberately measures closure requirements rather than implementation volume. A requirement already implemented but not fully certified remains open.

# **20. Overall assessment and recommendation**

## **20.1. Implementation maturity**

| Subsystem                               | Maturity assessment                            |
| --------------------------------------- | ---------------------------------------------- |
| ATTR001 core architecture               | Substantially implemented                      |
| Attribute staging and publication       | Mature architecture; certification required    |
| Runtime mediation and storage           | Substantially implemented                      |
| Typed testing registrations             | Implemented with remaining authority hardening |
| Public/private test artifact separation | Strong design; importer identity issue remains |
| Workspace planning                      | Substantially implemented                      |
| Modern direct execution                 | Substantially implemented                      |
| Incremental semantic correctness        | Principal compiler blocker                     |
| Source-free semantic parity             | Incomplete certification                       |
| Package acceptance                      | Incomplete                                     |
| Legacy compatibility                    | Requires isolation verification                |
| Release readiness                       | Not yet established                            |

## **20.2. What should be implemented next**

The next implementation slice should be deliberately bounded to **semantic correctness and low-complexity stabilization**, rather than spreading work over every remaining subsystem.

My recommended immediate sequence is:

1. Correct stale typed-route and inheritance fixtures, and finish straightforward package syntax/import repairs.
2. Reproduce the complete remaining semantic failure inventory against `d25717f6c`.
3. Fix declaration-surface currentness and hierarchy-dependent product construction.
4. Fix callable return-knowledge publication, particularly the `Assumed` versus `Established` divergence.
5. Close the remaining incremental conformance, generic-contract and declaration-identity regressions.
6. Complete source/artifact testing-framework authority equivalence and imported registration bindings.
7. Close Archon replay, inspection and history consistency.
8. Finish Hypothesis and Weave acceptance, then perform final certification.

## **20.3. What should not be expanded during this program**

The following should remain out of scope until the branch has a stable foundation:

| Feature                                        | Disposition                   |
| ---------------------------------------------- | ----------------------------- |
| URL/URI public interface and implementation    | Explicitly deferred           |
| Additional privileged attribute protocols      | Deferred                      |
| New physical storage representation mechanisms | Deferred                      |
| Per-test semantic changed analysis             | Deferred                      |
| Statistical benchmarking framework             | Deferred                      |
| Distributed test execution                     | Deferred                      |
| Flakiness and timing databases                 | Deferred                      |
| Major semantic DB redesign                     | Avoid unless proven necessary |
| Full Archon orchestration rewrite              | Unnecessary                   |
| New testing topology mechanism                 | Unnecessary                   |

The existing architecture is sufficiently sophisticated. The remaining work is to make it dependable.

## **Final conclusion**

The most significant remaining problem on `feat-attributes` is not incomplete attribute syntax, registration ergonomics, package migration or CLI feature breadth. It is **semantic coherence across compilation modes and authority boundaries**.

Three findings deserve particular attention:

- The semantic DB can currently report declaration-surface revalidation success without establishing its postcondition.
- Callable return-validation changes affect published evidence and product fingerprints, yet some of the latest revalidation paths no longer immediately publish those changes into the DB.
- Testing-framework authorization has been improved on the source path, but artifact admission still contains descriptive name-based designation logic.

Closing those issues will do more for the correctness of Telos than adding further features or individually suppressing the remaining package errors.

The architecture established during ATTR001 should be preserved. Finish the current semantic authorities, certify the imported products, complete the workspace plan contract, and use the existing Telos packages as real-world acceptance evidence.

**The remaining program should end with a stable compiler and toolchain, not merely a branch on which the original attribute features happen to work.**