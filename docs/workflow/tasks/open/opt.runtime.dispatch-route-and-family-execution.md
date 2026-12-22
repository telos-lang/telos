---
ticket_code: T0044
---

# opt.runtime.dispatch-route-and-family-execution — Move immutable dispatch preparation out of the call hot path

Priority: P0–P1 | State: OPEN / PARTIAL — immutable route-plan prevalidation is closed under [opt.runtime.route-plan-publication-prevalidation](../closed/opt.runtime.route-plan-publication-prevalidation.md); other dispatch and Family costs remain | Evidence: source-confirmed repeated validation/copying; runtime magnitude unmeasured outside opt.runtime.route-plan-publication-prevalidation | Dependencies: opt.runtime.typing-authority/002/004 for typed authority; opt.artifact.installation-and-runtime-projection for publication. Ownership: PERF002/PERF003 and existing route/Family programs.

Audit: 2026-12-02, feat/const-data, HEAD b57dc17db6347a6f4e38e36ee6316f52ebc7a471 plus concurrent dirty source (106 status entries at start). Source review only; no new timing or test result. Names/line ranges refer to inspected checkout. Coordinate existing implementation programs; do not duplicate their completed work.

## Exact findings

- telos-core/src/vm/dispatch.rs::select_route_arms (~1042–1140): for every typed route call, allocate viable Vec; scan every arm, check complete/rank/count, compare diagnostic products, collect/sort slot Vec per arm, validate duplicate/out-of-range slots; scan all diagnostic atom indices and subtype rows; cross-check each predicate with diagnostic product; find each predicate slot linearly again inside admission oracle. These checks concern installed route shape, not actual values. For A arms, S slots and D diagnostic entries, per call includes O(A*S log S + A*D) validation/comparison work in addition to required admission (exact equality costs depend on contents/shortcuts). No evidence all routes hot equally.
- vm/send.rs::check_checked_entry_arguments (~913): decodes selector from symbol text, resolves alias/semantics, clones environment, projects slots; copies argument stack slice for lane contract. Actual value checks are required; immutable projected contract can be reused (opt.call.preparation-and-conformance-reuse/004 own semantic preparation).
- vm/send.rs::selectors_for_bound_method_family (~2170) builds owned label strings/slots, encodes selector, interns, decodes again, clones layouts; activate_bound_method_family (~2307) clones MethodFamily and ArgumentView, then scans rest candidates. Family discovery (~163–209) walks classes and collects each local methods list before filtering; exact named queries may benefit from indexed rows. Capture and viewer authorization are essential.

## Solution

Introduce validated immutable route execution plans at the route installation/capture boundary, not on each invocation. Stage a plan only after every arm is complete; retain ordered exact arm handles, normalized slot order, compact rank x slot predicate matrix, and shared diagnostic product (Arc, not copied per arm). Validate rank/count/slot sets, all atom indices and expected-product consistency once. Make incomplete/corrupt route publication fail closed, preserving existing install semantics. Audit install_route_arm, WorldMethodBinding::capture and captured route metadata; a captured plan must freeze actual predicates, not just live mutable arm membership. Never remove runtime actual-value checks or admission precedence.

    validated capture -> direct predicate matrix indexing -> shared route_kernel::select_least_arm
                      -> selected exact arm OR original first-empty-frontier diagnostic

If mutable route assembly cannot publish complete plans immediately, keep slow validated fallback for assembly only, and count it. Use existing route kernel, bitsets and exact rank rules; no speculative reordering of slots because miss diagnostics are order-sensitive. Memoize nominal class ancestry only under actual class/dispatch authority; no cache of arbitrary mutable guest value admission. Keep old captures valid when new arm membership is published. opt.runtime.type-relations-and-membership handles shared relation/membership proof.

Intern a structural selector shape (base/kind/labels/arity/setter lane) once per installed signature or call-site; use a borrowed exact shape lookup instead of encode/decode cycles. For Family, share immutable method tables and layout descriptors, index exact selectors and named family buckets; preserve wildcard enumeration semantics, shadowing by inaccessible selector, rest precedence and caller capability. Dynamic shape cache must be bounded, capture/viewer-aware and include exact labels/order. Do not cache unauthorized acquisition under another viewer.

Reuse prepared checked-entry contract per exact method, type environment, shape and typing authority; project only once, still check each actual value and return boundary. Avoid copying whole environment/args unless required for reentry; use small owned buffer or safe indexed stack view (no borrowed stack across VM mutation). Share immutable payload with Arc/Rc as appropriate for VM's threading model.

## Delivery and acceptance

1. Counters for route plans built/validated, slots sorted, diagnostic scans, predicate probes, family selectors encoded/decoded, capture reuse and temporary args copied. Compare current unmodified reference on actual typed and family sends.
2. Land route plan and validation at installation, then migrate route hot path. Test corrupt/incomplete rank, wrong arity, expected product mismatch, inherited aliases, exact least rank, diagnostic frontier, capture before/after mutation, source-denied route install. Warm route must revalidate zero immutable arm shape/diagnostic rows; relevant predicate checks remain.
3. Family/selector and checked-entry contract reuse separately measured. Tests: getter vs zero-arg method, setter, rest/labeled packs, private access, overriding, acquired exact Family, native reentry, conditional evidence, captured old world, errors.
4. Bench bare/typed/family/rest sends with 1/8/32/128 arms and fixed actual arity; record cold publish vs warm call latency, allocations, capture retention. Existing inline cache improvements must remain; do not reimplement PERF002. No blanket constant-time dispatch claim.


## 2026-12-03 architecture verification

**Verdict: CONFIRMED.**

`VM::select_route_arms` still performs immutable route-shape validation on every typed route invocation. The live path allocates a viable-arm vector, clones each arm's slot indices into a temporary vector, sorts them, checks duplicate/out-of-range slots, rechecks rank/count and diagnostic-product agreement, validates atom/relation indices, then linearly searches each arm's slot table again while cross-checking diagnostics and during the admission oracle.

The required value-dependent predicate checks remain runtime work. The repeated rank/count/slot/diagnostic consistency checks are publication/capture invariants and are the specific work this ticket should remove. No current release magnitude was measured.

Preserve the ticket's existing capture requirement: a prepared route plan is valid only if it freezes the predicates and diagnostic products whose consistency it certifies. Do not move validation earlier while still reading mutable arm payloads later.

See `../audits/2026-12-03-architecture-verification/runtime-architecture.md`.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/vm/dispatch.rs::select_route_plan and invoke_trait_selected implement route selection and selected activation. Existing route-plan prevalidation has a closed owner.

Measure remaining Family witness/environment composition and repeated preparation separately; preserve live world and admission checks. No tests or builds were run for this review.

## Plan ownership

[Plan](../../plans/optimization/program/README.md) · [Ticket register](../../plans/optimization/program/tickets/README.md)

## Planning links

- [optimization/program/typing/TASKS.md](../../plans/optimization/program/typing/TASKS.md)
