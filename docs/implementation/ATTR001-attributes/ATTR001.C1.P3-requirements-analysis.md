# ATTR001.C1.P3 — Dynamic Attribute Runtime Closure
## Full Requirements Analysis and Implementation Readiness

**Repository:** `telos-lang/telos`  
**Branch:** `feat-attributes`  
**Current branch head:** `77478bd2ab80efda50bd2ae7df6f4dda29847f45`  
**P3 code baseline:** `0604df3fcc879ffbab5afb84d280b0a2f3c218a4`  
**Plan:** `docs/implementation/ATTR001-attributes/ATTR001.C1.P3-luna-patch-grade-implementation-plan.md`  
**Plan state:** `PROPOSED / NOT_STARTED / UNVERIFIED`  
**Prepared:** 2026-11-21

> The current branch is exactly one commit ahead of the P3 code baseline, and that commit changes only implementation documentation (`P3`, `P5`, `P7`, and `CHECKPOINT.md`). No runtime/compiler source has changed since `0604df3f`, so the P3 architectural and source-code grounding remains current.

---

# 1. Executive conclusion

P3 is the next substantive executable plan in ATTR001. It is the **Milestone C closure plan**: it must take the dynamic-attribute machinery from “fixed-shape source execution mostly exists” to a sound, shape-complete declaration-mediation runtime for the supported public API.

The central architectural model is already decided and must not be redesigned:

```text
ordinary typed dispatch
        ↓
one exact declaration / Site / Arm selected
        ↓
frozen declaration-owned dynamic mediator chain
        ↓
frozen implementation transform chain
        ↓
provider / declared body
```

The runtime distinction between `proceed()` and `forward(to:)` is fundamental:

```text
proceed()
    resumes the same frozen chain at the stored next cursor
    does not resolve a route again
    may be called repeatedly

forward(to:)
    performs a fresh ordinary typed send
    re-runs target lookup/arm selection for the new receiver
    preserves the initiating fixed route generics
    must construct evidence for the selected target
```

P3 is not primarily about inventing new machinery. The branch already has the difficult kernel:

- `AttributeInvocationObject` as the shared VM-owned invocation frame;
- fixed-cursor implementation and dynamic continuation;
- actual caller-surface/Site/Arm evidence retained for dynamic calls;
- dynamic hidden layout slot access keyed by application identity;
- forwarding with fresh target selection and dual result boundaries;
- schema-14 send-site metadata and bytecode ABI 7;
- canonical `RuntimeCallEnvironmentRecipe` and conformance-slot recipes;
- selected-send entry through `call_selected_method_at_site`;
- frozen bilateral dispatch worlds.

The remaining work is to connect these existing authorities correctly across five unfinished runtime/shape boundaries:

1. **forwarded target conformance environments;**
2. **bilateral dispatch entry evidence;**
3. **dynamic rest-callable mediation;**
4. **stateless class-side mediation;**
5. **class-wide inherited/effective publication closure.**

P3 should finish by retiring only those `AttributeChainLoweringUnimplemented` guards whose complete source-to-runtime path has been proven by focused tests.

P3 must **not** expand into P5 physical storage or P7 reflection/artifact work.

---

# 2. Why P3 is architecturally important

P3 closes the point where Telos's attribute system intersects its typed dispatch model.

Without P3, declaration mediation can appear to work for simple methods while still being unsound for:

- generic constraints;
- equivalent overrides with differently ordered requirements;
- reflected/bilateral dispatch;
- open positional or labeled Packs;
- inherited class-wide behavior;
- class-side methods;
- calls through different legal caller surfaces.

The danger is not primarily “missing features.” The danger is **losing accepted dispatch evidence and then reconstructing it from weaker facts**.

Telos already has strong typed-dispatch authority:

```text
caller surface S
selected Site
selected Arm
fixed route generics G
selected binding
dispatch world
runtime type environment
runtime conformance environment
```

Dynamic attribute mediation must consume those facts. It must never replace them with approximations such as:

- the runtime receiver's concrete class;
- selector text;
- positional witness arrays;
- another route lookup during `proceed`;
- a local AST member scan;
- an untyped message object.

P3 therefore acts as a runtime-evidence closure plan more than a syntax/API plan.

---

# 3. P3 completion boundary

P3 is complete when source execution satisfies all of the following:

1. dynamic and implementation tiers execute through one VM invocation kernel;
2. repeated `proceed()` resumes the same continuation cursor without redispatch;
3. `forward(to:)` performs a fresh send with initiating fixed generics and a conformance environment valid for the selected target;
4. bilateral dispatch preserves the exact evidence of each orientation;
5. dynamic mediation works for supported exact/getter/setter/index/generic/rest/class-side callables;
6. `interceptAll` freezes the effective class publication closure, not merely owner-local members;
7. dynamic hidden state remains application-owned and safe across inheritance;
8. undecorated calls retain the normal fast path;
9. executable schema 14 and portable bytecode ABI 7 remain unchanged;
10. only proven-supported dynamic compiler guards are removed.

P3 does **not** require:

- `StorageRepresentation<T>`;
- `StorageCell<P>`;
- class-side/metaclass hidden attribute state;
- public attribute provenance reflection;
- semantic artifact persistence;
- executable artifact persistence;
- incremental publication fingerprints;
- whole-workspace release certification.

Those belong to P5/P7 or a future explicit storage-host design.

---

# 4. Existing runtime foundation P3 must preserve

## 4.1 Shared invocation frame

`AttributeInvocationObject` is the canonical VM-owned frame for both implementation-tier and dynamic-tier mediation.

This is an important architectural convergence. P3 must not introduce a second declaration-invocation runtime object model.

The frame/kernel already supports the core continuation semantics needed by:

```text
dynamic mediator
    ↓
dynamic mediator
    ↓
implementation transformer
    ↓
provider / source body
```

The dynamic capability exposed to Telos source is a typed projection of this VM-owned state, not an independent source-level continuation object.

## 4.2 Frozen method chain

The exact selected `MethodObject` owns its `MethodAttributeChain`.

The chain is declaration-owned and frozen before runtime use. Runtime code must not scan `Method.attributes`, staged attribute plans, or registration catalogs to discover behavior on each call.

This property is essential for both correctness and the `FAST-UNDECORATED` performance invariant.

## 4.3 Dynamic call evidence

`AttributeDynamicCallEvidence` already retains the important accepted-call facts, including:

- caller surface;
- fixed route generic arguments;
- selected arm argument/result types;
- selected Arm Pack;
- Site key;
- Arm key.

This means P3 should **propagate** evidence rather than invent additional runtime route representations.

## 4.4 Hidden dynamic state

Dynamic hidden state already uses application-owned slot identity, conceptually:

```text
(AttributeApplicationId, local key)
```

Runtime resolution additionally checks the hidden receiver's nominal hierarchy and actual layout.

P3 must preserve this authority boundary. Neither selector text nor a user-visible offset may become slot authority.

## 4.5 Forward result boundaries

Forwarding already conceptually enforces two result contracts:

```text
fresh target selected Arm result
        AND
initiating declaration Arm result
```

P3 must retain both.

A result accepted by the target but not by the initiating mediation contract must still fail.

---

# 5. Architectural rulings that are fixed

The P3 plan contains seven explicit rulings. They should be treated as architecture, not implementation suggestions.

## P3-R1 — forwarded target evidence uses canonical call-environment recipes

A forwarded target must execute with the exact runtime type and conformance environments required by that target's selected callable specialization.

The authority is:

```text
RuntimeCallEnvironmentRecipe
RuntimeConformanceSlotRecipe
```

not an attribute-specific witness mechanism.

## P3-R2 — proof correspondence is semantic, never positional

Equivalent callables can have semantically identical constraints in different orders.

For example, an initiating declaration and forwarded override may require:

```text
initiating:
    T |= Hash
    T |= Eq

target:
    T |= Eq
    T |= Hash
```

The VM may not assume witness slot 0 still means the same proof.

Any forwarded evidence reuse must come from compiler-certified recipe relationships such as `Forwarded(slot)` after semantic matching.

## P3-R3 — bilateral orientations retain separate send-site evidence

A bilateral operator/protocol call can try more than one orientation.

Each orientation is a separate accepted call boundary and can have a different caller surface.

Each `TryInvokeExact` instruction position must therefore retain its own `ExecutableSendSite`.

## P3-R4 — no executable ABI expansion

P3 must use existing schema-14 executable side tables.

It must not:

- add new `TryInvokeExact` bytecode operands;
- bump portable bytecode ABI 7;
- bump executable schema 14.

If the implementation appears to require an ABI/schema bump, that is a stop/consult condition.

## P3-R5 — dynamic rest mediation is Pack-authoritative

For rest declarations, `Arm::Arguments` is the logical contract.

`InvocationLayout` remains the physical activation/argument-layout contract.

Open positional and labeled remainder lanes must not be represented as an incomplete fixed array.

## P3-R6 — class-side mediation is stateless under the current API

Class-side declaration mediation should execute.

However, an instance-owned `DynamicLayoutSlot<R,T>` must not be silently redirected to class/static/metaclass storage.

If class-side dynamic layout state is currently admitted by staging, it must be rejected before runtime unless the public API/spec is explicitly changed.

## P3-R7 — class-wide mediation freezes effective publication closure

`DynamicClassBehavior<R>.interceptAll` applies to the deterministic set of effective callable identities in the class's frozen semantic publication snapshot.

That set can include inherited/already-admitted behavior.

It does not subscribe to future members or perform runtime enumeration.

---

# 6. Core invariants P3 must enforce

The plan defines sixteen global invariants.

| ID | Requirement |
|---|---|
| `INV-01 SELECT-ONCE` | initiating ordinary dispatch selects once before mediation |
| `INV-02 CURSOR` | `proceed()` resumes stored next cursor and never redispatches |
| `INV-03 REPEATABLE` | one invocation may call `proceed()` zero, one, or many times |
| `INV-04 FORWARD-FRESH` | only `forward` starts a fresh ordinary send |
| `INV-05 G-PRESERVED` | forward preserves already-fixed initiating route generics |
| `INV-06 TARGET-EVIDENCE` | forwarded target gets evidence certified for its own requirements |
| `INV-07 NO-POSITIONAL-PROOF-COPY` | witness meaning is never inferred from slot position |
| `INV-08 DUAL-RESULT-BOUNDARY` | forward result satisfies target and initiating result contracts |
| `INV-09 SURFACE-POLYMORPHIC` | mediation observes the actual caller surface of each invocation |
| `INV-10 BILATERAL-ORIENTATION` | bilateral orientations retain separate surface/binding evidence |
| `INV-11 REST-PACK` | rest calls preserve complete Pack semantics |
| `INV-12 CLASS-WIDE-FROZEN` | `interceptAll` uses deterministic pre-publication closure |
| `INV-13 STATE-AUTHORITY` | hidden state is application-scoped and receiver-hierarchy checked |
| `INV-14 CLASS-SIDE-NO-FABRICATION` | class-side mediation works without fabricating static hidden state |
| `INV-15 ABI-STABLE` | schema 14 / ABI 7 unchanged |
| `INV-16 FAST-UNDECORATED` | undecorated calls do not scan attribute metadata/catalogs |

A P3 implementation that makes tests pass by weakening any of these is not acceptable.

---

# 7. Requirement cluster 1 — forwarded target call environments

## 7.1 Current defect

`DeclarationInvocation.forward(to:)` correctly performs a fresh target lookup/selection, but the selected target is currently activated with an empty runtime conformance environment:

```text
RuntimeConformanceEnvironmentId::EMPTY
```

That is only valid when the target has no conformance requirements.

For constrained generic targets it is unsound/incomplete.

## 7.2 Required semantic flow

Forwarding must behave like:

```text
initiating dynamic invocation
        │
        ├─ retained caller type environment
        ├─ retained caller conformance environment
        ├─ retained dispatch world
        └─ fixed route generics G
                ↓
validate forward target against initiating S
                ↓
fresh ordinary target lookup
                ↓
select exact target arm under fixed G
                ↓
ResolvedTarget {
    arm,
    binding,
    world,
    instantiated environment
}
                ↓
obtain exact RuntimeCallEnvironmentRecipe
for selected target specialization
                ↓
materialize target:
    RuntimeTypeEnvironment
    RuntimeConformanceEnvironment
against retained caller evidence/world
                ↓
selected-send activation
```

The final target activation must use the **target's** call environment, not the initiating declaration's conformance layout.

## 7.3 Existing infrastructure to reuse

P3 already has the right generic/conformance machinery:

```text
RuntimeCallEnvironmentRecipe
RuntimeConformanceSlotRecipe
materialize_single_conformance_slot_against(...)
```

The recipe supports semantic forms such as:

```text
Selection { ... }
Forwarded(slot)
DerivedConditional { ... }
```

The VM should consume these certified recipes.

It must not perform runtime trait/conformance search.

## 7.4 Required implementation shape

A small reusable internal path should produce conceptually:

```rust
(
    RuntimeTypeEnvironmentId,
    RuntimeConformanceEnvironmentId,
)
```

for the exact selected forward target.

The lookup key, if an index is required, must use canonical callable/specialization identity—not selector text.

`forward_attribute_declaration` must then supply those environments to both:

- target execution with an attribute chain;
- ordinary target execution without a chain.

## 7.5 Critical regression

The strongest regression is not a simple constrained target. It is an override whose requirements are semantically equivalent but reordered.

The target body must actually invoke both constrained operations, preventing a false positive where witness corruption remains unused.

A second case should forward into a target that itself owns an implementation/dynamic chain.

## 7.6 Acceptance

Forwarding is complete only when:

- both reordered requirements invoke correctly;
- nested forwarded chains receive correct target environments;
- generic `G` remains the initiating fixed route generic set;
- target result is checked;
- initiating result is checked;
- no positional witness copying occurs.

---

# 8. Requirement cluster 2 — bilateral dispatch evidence

## 8.1 Current defect

`TryInvokeExact` performs bilateral candidate selection and then calls the selected method using a plain method-call path.

That drops information needed by attribute-aware activation:

- the orientation's `ExecutableSendSite`;
- actual caller surface;
- selected binding;
- frozen dispatch world.

As a result, a method selected through bilateral dispatch can enter dynamic mediation with weaker evidence than an ordinary selected send.

## 8.2 Required architecture

Each bilateral orientation must enter through the same selected-send boundary as ordinary typed dispatch:

```text
TryInvokeExact @ IP
    ↓
orientation-specific ExecutableSendSite
    ↓
candidate selection
    ↓
SelectedSend {
    binding,
    world
}
    ↓
call_selected_method_at_site(...)
```

No new dispatch kernel is needed.

## 8.3 Frozen bilateral world

The current bilateral machinery already has a frozen world.

P3 must preserve the current decline semantics:

```text
orientation A
    ↓
selected candidate
    ↓
candidate calls unsupported()
    ↓
decline
    ↓
orientation B
```

Attribute mediation must not accidentally consume/destroy the bilateral probe state.

## 8.4 Distinct orientation sites

The two orientations may have different caller surfaces.

Therefore:

```text
IP-a -> send-site row A
IP-b -> send-site row B
```

A shared row would be incorrect even when both eventually select the same nominal method.

## 8.5 ABI constraint

The orientation distinction belongs in the existing instruction-indexed semantic/send-site side table.

Do not add fields to `TryInvokeExact`.

## 8.6 Acceptance cases

At minimum:

- preferred lhs orientation enters dynamic mediator with correct surface;
- reflected rhs orientation enters dynamic mediator with correct surface;
- first mediated orientation declines with `unsupported()` and second succeeds;
- generic constrained bilateral call retains its evidence.

---

# 9. Requirement cluster 3 — dynamic rest mediation

## 9.1 Why fixed-shape evidence is insufficient

Open rest callables can contain:

- fixed positional parameters;
- positional remainder;
- fixed labeled parameters;
- labeled remainder.

A vector of `Option<RuntimeTypeRef>` is not a complete logical contract for those open lanes.

The canonical contract is the selected:

```text
Arm::Arguments
```

Pack.

## 9.2 Two authorities must be retained

Dynamic rest invocation needs both:

### Logical authority

```text
selected Arm::Arguments Pack
```

Used for:

- `invocation.arguments`;
- `proceed(with:)`;
- `forward(to:with:)`;
- runtime replacement membership validation.

### Physical activation authority

```text
InvocationLayout
```

Used for:

- actual VM argument layout;
- labels;
- rest-capture construction;
- entering the selected declaration body.

Neither replaces the other.

## 9.3 Required replacement flow

Conceptually:

```text
replacement Pack
    ↓
check membership against Arm::Arguments
    ↓
preserve fixed/rest positional boundaries
    ↓
preserve fixed/rest labels
    ↓
unpack into declaration selector order
    ↓
reconstruct ordinary rest capture values
    ↓
resume stored next mediator/body cursor
```

Repeated `proceed()` with different replacement Packs must start from the same continuation position.

## 9.4 Reuse ordinary rest activation

P3 should use existing helpers such as the rest activation path already used by ordinary dispatch/implementation-tier execution.

It must not invent a second “attribute rest ABI.”

## 9.5 Required shapes

The guard can only be retired after classification/verification of all language-supported dynamic rest modes:

- positional remainder;
- labeled remainder;
- split positional+labeled remainder;
- complete mixed form.

## 9.6 Acceptance

Dynamic rest mediation must behave identically to an ordinary rest call with respect to argument shape, except for the added dynamic wrappers.

Labels and remainder lanes must survive observation, replacement, repeated proceed, and forward.

---

# 10. Requirement cluster 4 — stateless class-side mediation

## 10.1 Current limitation

The class compiler's supported source-chain map is largely instance-side.

P3 must make legal class-side callable declarations capable of owning the same frozen attribute-chain metadata.

## 10.2 Required model

The exact class-side `MethodObject` should own a `MethodAttributeChain` in the same way as an instance method.

Ordinary class-side dispatch remains authoritative.

At runtime the receiver is the class object.

## 10.3 No hidden-state reinterpretation

This is the crucial limitation.

Current `DynamicLayoutSlot<R,T>` semantics are instance/nominal-host state semantics.

P3 must not reinterpret these as:

```text
ClassObject.static_slots
metaclass slots
global application state
```

unless a separate public storage-host design is ratified.

## 10.4 Required negative case

If staging currently permits:

```text
class-side dynamic attribute
    +
DynamicContext.layout(...)
```

P3 must reject that combination before runtime using the existing legality/conflict diagnostic family.

## 10.5 Acceptance

- stateless class-side dynamic mediation executes;
- class-side hidden-state request fails before runtime;
- no instance slot is accessed;
- no new public Universe type or metaclass storage contract is introduced.

---

# 11. Requirement cluster 5 — class-wide effective publication closure

## 11.1 Current problem

`InterceptTarget::ClassWide` exists and `DeclarationTransaction::commit` knows how to compose it.

However, the declaration surface currently trends toward owner-local callables rather than a formally frozen **effective publication closure**.

A local AST-member scan is insufficient because effective behavior can include inherited or already-admitted contributions.

## 11.2 Required semantic product

P3 needs a semantic product equivalent to:

```text
ClassWideMediationClosure<R> =
    ordered exact CallableId set
    effective in R's frozen publication snapshot
```

The exact public/internal type name is mechanically flexible.

The ownership is not flexible: this closure belongs to semantic/publication authority, not runtime enumeration.

## 11.3 Inclusion rules

The closure must include:

- effective inherited interceptable declarations;
- owned declarations;
- already-admitted inherent/external contributions if they are part of the class's accepted publication snapshot;
- distinct typed route arms where they are genuinely distinct declarations.

It must exclude:

- abstract/unavailable entries;
- non-interceptable products;
- hypothetical future publications;
- duplicate inherited identities replaced by one effective override.

## 11.4 Override rule

Where normal override semantics replace an inherited declaration with an effective override, class-wide mediation should apply to the effective identity once.

Deduplication must be based on canonical callable/publication semantics—not selector text.

## 11.5 No late subscription

After publication, later/unrelated behavior must not mutate the frozen class-wide chain.

There is no observer/listener model.

## 11.6 Acceptance

Tests must prove:

- inherited effective method is mediated;
- override is mediated exactly once;
- later/unrelated publication does not alter closure;
- a multi-arm/typed-route case does not collapse distinct declaration identities.

---

# 12. Requirement cluster 6 — caller-surface polymorphism

Although much of the fixed-shape evidence path exists, P3 must retain the property that one declaration may be called through different legal surfaces.

The dynamic mediator receives the actual surface of the current call:

```text
DeclarationInvocation<R,S,Site,Arm>
```

`S` is not installation-time metadata.

It must not be reconstructed from:

- receiver concrete class;
- nominal declaration host;
- method owner;
- another route lookup.

A focused P3 case should call the same declaration through two distinct legal surfaces and verify that mediation sees the corresponding per-call `S`.

This is especially important because bilateral and forwarding fixes touch the same evidence pipeline.

---

# 13. Requirement cluster 7 — hidden-state inheritance

P3 does not redesign P4.1/P4 dynamic slot semantics, but it owns dynamic runtime integration.

For an attribute application declared on a base class and invoked on a subclass receiver:

- the same application identity must resolve;
- inherited hidden slot offsets must remain valid;
- the subclass receiver must satisfy nominal hierarchy ownership;
- the hidden state must not be reallocated under a descendant-local textual key;
- dynamic mediation must not expose receiver or offset authority to source.

This is covered by the P3 hidden-state inheritance case.

---

# 14. Requirement cluster 8 — fast undecorated path

P3 should not add a runtime registry scan to normal calls.

The structural fast path must remain:

```text
selected method
    ↓
method.attribute_chain == None
    ↓
ordinary activation
```

Forbidden per-send behavior includes:

- scanning `Method.attributes`;
- scanning class-wide attribute registrations;
- scanning frozen attribute plans;
- selector/application hash-map lookup merely to discover whether the method is decorated.

A direct performance benchmark is not required.

A code-path proof plus focused test/inspection is sufficient.

---

# 15. Expected source-code impact

## `telos-core/src/vm/attribute.rs`

Primary P3 runtime owner.

Expected work:

- materialize forwarded target call environment;
- pass target-correct environments into forwarded activation;
- rest Pack validation/materialization;
- class-side invocation compatibility;
- preserve dual result checks;
- preserve dynamic hidden-state application identity;
- avoid changing continuation semantics.

This file should remain the canonical attribute invocation kernel.

## `telos-core/src/vm/dispatch.rs`

Expected work:

- bilateral `TryInvokeExact` selected-send entry;
- target evidence materialization helper reuse;
- maintain bilateral decline/unwind semantics.

The plain `call_method` entry at the bilateral selected boundary is a key current gap.

## `telos-core/src/vm/send.rs`

Likely small/mechanical reuse only:

- selected-send helper;
- possibly reusable environment activation helper.

P3 should avoid creating a parallel attribute-specific send API.

## `telos-core/src/typing/environment.rs`

Only touch if required to expose/reuse a small canonical recipe lookup/materialization interface.

Do not alter proof semantics.

## `telos-core/src/modules/semantic_lowering.rs`

Likely work:

- publish exact runtime call-environment recipes where forwarding needs them;
- preserve per-send bilateral evidence;
- project class-wide closure.

## `telos-core/src/modules/compile.rs`

Potential owner for executable call-environment recipe indexing/publication.

Any new lookup must remain canonical-callable based.

## `telos-core/src/compiler/lib/expr.rs`

Potential bilateral orientation send-site registration.

No opcode change.

## `telos-core/src/chunk.rs`

Side-table plumbing only if needed.

Schema and ABI remain fixed.

## `telos-core/src/compiler/lib/class_decl.rs`

Expected final-stage work:

- dynamic rest guard retirement;
- class-side chain installation;
- classification of every remaining `AttributeChainLoweringUnimplemented`.

Representation blockers remain.

## `telos-core/src/compiler/attribute_plan.rs`

Expected work primarily around class-wide closure consumption.

It should not become the owner of inheritance/publication inference.

## Semantic staging/publication products

P3 may need a semantic product for the class-wide effective callable closure or class-side state legality.

This is acceptable if it uses existing canonical identities/publication authority.

A new proof/identity authority is not.

---

# 16. Required implementation sequence

The plan's task order is logically correct and should be followed.

## T1 — create causal regressions

Before modifying production behavior, produce:

- constrained forwarded override with reordered requirements;
- nested constrained forward;
- forward result-boundary discriminator;
- bilateral lhs/rhs/decline/generic discriminators.

Tests must exercise the actual proof-bearing operations.

Purpose: establish that later green tests mean the intended soundness gaps were actually fixed.

## T2 — forwarded target call environments

Fix the most direct soundness issue first.

This creates the target-correct environment path that later dynamic/bilateral forwarding can reuse.

Do not continue if target evidence cannot be obtained from canonical recipes without runtime proof search.

## T3 — bilateral selected-send evidence

Once target environment logic is stable, make bilateral entry preserve the same evidence quality as ordinary sends.

Keep the existing bilateral world/decline mechanism.

## T4 — dynamic rest

After fixed-shape/evidence entry is sound, broaden call shapes.

Reuse existing rest activation semantics.

## T5 — class-side

Attach chains to class-side methods and enforce the no-class-side-hidden-state boundary.

## T6 — class-wide closure

This is semantically wider than ordinary method activation and should come after the core runtime evidence paths are stable.

Freeze the effective semantic publication closure.

## T7 — retire guards and stabilize Milestone C

Only after all shape/evidence gates pass:

- remove supported dynamic blockers;
- retain unsupported blockers with named future owners;
- document architecture and verification;
- update checkpoint truthfully.

---

# 17. Required coverage matrix

The P3 plan defines twenty coverage cases.

| ID | Required case | Primary property |
|---|---|---|
| CV-01 | constrained forward with reordered target requirements | semantic evidence mapping |
| CV-02 | forwarded target itself has attribute chain | nested target environment |
| CV-03 | target result passes target but fails initiating contract | dual result boundary |
| CV-04 | bilateral preferred lhs enters mediation | lhs orientation evidence |
| CV-05 | reflected rhs enters mediation | rhs orientation evidence |
| CV-06 | first mediated orientation declines via `unsupported()` | bilateral control continuity |
| CV-07 | generic constrained bilateral arm | generic/evidence retention |
| CV-08 | positional rest | Pack positional remainder |
| CV-09 | labeled rest | Pack labeled remainder |
| CV-10 | split/complete rest | label/order preservation |
| CV-11 | repeated rest `proceed` with original/replacement Pack | cursor + Pack semantics |
| CV-12 | class-side positive | stateless class-side mediation |
| CV-13 | class-side state negative | no fabricated storage host |
| CV-14 | class-wide inherited | effective inherited closure |
| CV-15 | class-wide override | effective identity exactly once |
| CV-16 | class-wide no-late | frozen publication |
| CV-17 | same declaration through two surfaces | actual per-call `S` |
| CV-18 | subclass receiver uses inherited hidden slot | state authority |
| CV-19 | undecorated method | fast path/no scan |
| CV-20 | schema/ABI constants unchanged | compatibility |

P3 should not be marked complete with “representative” tests that omit one of the architectural dimensions above.

---

# 18. Verification gates

## G1 — forwarded evidence

Run CV-01 through CV-03.

Pass condition:

- reordered target requirements execute correctly;
- nested target chain gets target-correct evidence;
- incompatible initiating result is rejected.

## G2 — bilateral evidence

Run CV-04 through CV-07.

Pass condition:

- both orientations preserve exact surface/binding;
- generic evidence works;
- decline still falls through.

## G3 — dynamic shape

Run CV-08 through CV-13.

Pass condition:

- all rest shapes work;
- repeated rest proceed works;
- stateless class-side mediation works;
- class-side hidden-state misuse is rejected before runtime.

## G4 — class-wide closure/state

Run CV-14 through CV-18.

Pass condition:

- inherited/override closure deterministic;
- no late mutation;
- same declaration preserves per-call surface;
- hidden state works on subclass receivers.

## G5 — P3 integration

Run:

- focused P3 tests;
- directly affected pre-existing attribute implementation/dynamic tests;
- `cargo check -p telos-core`.

Do not broaden after a clean pass.

P3 does not own workspace-wide certification.

---

# 19. Verification budget and failure policy

The plan deliberately uses sparse verification.

## Build mode

Use:

- one exact failing/passing discriminator;
- `cargo check -p telos-core` when cross-file signatures require compile feedback.

Avoid broad tests during routine iteration.

## Stabilize mode

Run the small attribute/dispatch family affected by the coherent implementation slice.

## Certification mode

P3's maximum reasonable scope is the owning `telos-core` attribute/dispatch subset.

Workspace-wide and artifact/release certification is P7.

## Failure classification

Classify failures:

```text
A — definitely P3-caused
B — probably P3-caused
C — unclear
D — clearly baseline/unrelated
```

A/B are active work.

C receives one bounded causal classification pass.

D is recorded/deferred.

The checkpoint already records an older broad Universe run with nine unclassified failures. P3 must not absorb them unless a focused P3 gate establishes causal ownership.

---

# 20. Stop/consult boundaries

P3 has several non-negotiable escalation conditions.

Stop implementation rather than improvise if:

1. a forwarded target's conformance environment cannot be built from existing canonical call-environment recipes;
2. runtime trait/conformance search appears necessary;
3. witnesses would need positional copying without semantic certification;
4. `TryInvokeExact` evidence requires an opcode/schema change;
5. class-wide closure cannot be frozen from semantic publication products;
6. class-side mediation requires a new metaclass/static storage model;
7. `proceed()` would need redispatch;
8. rest support requires a second/nonordinary rest ABI;
9. the public `DeclarationInvocation` type/signature would need changing;
10. the same semantic failure survives one serious architectural correction;
11. two candidate fixes imply materially different identity/evidence/lifetime semantics;
12. any listed invariant must be weakened to pass a test.

These are architecture decisions, not local implementation details.

---

# 21. Guard-retirement requirements

The final P3 task must audit every remaining `AttributeChainLoweringUnimplemented`.

Each call site must be classified as:

```text
removed
    complete runtime path proven by P3

retained
    unsupported shape with explicit future owner/reason

unexpected
    requires investigation/consultation
```

P3 must **not** remove a blocker merely because the compiler can construct a plan.

Guard removal requires source-to-runtime acceptance.

In particular:

- physical representation blockers remain;
- artifact blockers remain;
- any non-P3 callable shape remains guarded;
- class-side state remains guarded/rejected under the current API.

---

# 22. Performance/resource requirements

No benchmark campaign is required.

The structural proof is sufficient if:

- `attribute_chain == None` follows the normal call path;
- no `Method.attributes` scan is added;
- no per-call class-wide catalog scan is added;
- bilateral site evidence is O(1) side-table lookup;
- forwarding uses already-published recipes rather than runtime proof search.

If implementation introduces a per-send selector/application map scan, the architecture should be reconsidered.

---

# 23. P3 deliverables

On successful implementation, P3 must leave three durable records.

## Checkpoint update

`docs/implementation/ATTR001-attributes/CHECKPOINT.md`

Must record:

- start/finish SHAs;
- forwarded target environment interface;
- bilateral evidence path;
- rest guard retirement;
- class-side support boundary;
- class-wide closure owner/rule;
- focused verification;
- remaining P5/P7 barriers.

## Walkthrough

`docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md`

Must document:

- final runtime architecture;
- evidence flow;
- call-environment materialization;
- bilateral entry;
- rest path;
- class-side path;
- class-wide closure;
- guards removed/retained;
- exact tests run;
- deferred tests;
- residual risks.

## Handoff

`docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md`

Must tell P5 explicitly:

> dynamic invocation, continuation, caller-surface, forwarding, and declaration-chain semantics are frozen and must not be redesigned while physical representation is added.

---

# 24. Key implementation risks

## Risk 1 — conflating caller evidence with target evidence

This is the central P3 soundness risk.

The initiating conformance environment is evidence for the initiating call layout.

It is not automatically the target's conformance environment.

Mitigation: canonical target `RuntimeCallEnvironmentRecipe`.

## Risk 2 — losing orientation identity in bilateral dispatch

A selected method may be correct while the dynamic `S` is wrong.

Mitigation: per-IP `ExecutableSendSite` + `SelectedSend`.

## Risk 3 — flattening rest calls

A fixed-array implementation can pass simple rest tests while losing labels or open lanes.

Mitigation: make Arm Pack the logical authority and ordinary rest activation the physical authority.

## Risk 4 — class-wide local-member bias

A local AST scan can make simple class-wide tests pass but miss inherited/effective behavior.

Mitigation: semantic publication closure product.

## Risk 5 — accidentally creating a metaclass storage model

Class-side method support can tempt reuse of static slots.

Mitigation: explicitly separate stateless class-side mediation from hidden instance state.

## Risk 6 — premature guard removal

Existing runtime machinery is substantial enough that unsupported paths may compile and then fail deep in VM execution.

Mitigation: removal only after named focused acceptance.

---

# 25. Implementation-ready dependency graph

```text
existing fixed-shape dynamic kernel
    │
    ├── T1 causal regressions
    │
    ▼
T2 target-correct forward environments
    │
    ├──────────────┐
    │              │
    ▼              ▼
T3 bilateral     existing implementation-tier rest
evidence            │
    │               ▼
    └──────────→ T4 dynamic rest
                    │
                    ▼
               T5 class-side
                    │
                    ▼
          T6 class-wide closure
                    │
                    ▼
             T7 guard retirement
                    │
                    ▼
          Milestone C source-runtime complete
                    │
                    ▼
                   P5
```

T6 is mostly semantically independent from the target-evidence mechanics, but keeping it late is appropriate because it broadens the set of declarations that can enter the dynamic runtime.

---

# 26. Recommended execution interpretation

P3 should be executed as **soundness-first runtime closure**, not a breadth-first feature sweep.

The most important order is:

1. make constrained forwarding provably correct;
2. make every ordinary typed-dispatch entry path preserve the same evidence quality;
3. broaden callable shapes;
4. broaden receiver side;
5. broaden class publication scope;
6. remove guards.

This ordering gets the hard evidence/authority issues out of the way before increasing runtime reach.

The correct success criterion is not “more dynamic attributes compile.” It is:

> every newly admitted call shape reaches the existing dynamic invocation kernel with the same canonical typed evidence that ordinary Telos dispatch already proved.

---

# 27. Final Definition of Done for P3

P3 can be marked `IMPLEMENTED / FOCUSED_TESTED` only when all of the following are true:

- [ ] constrained forwarding uses exact target call-environment recipes;
- [ ] reordered requirements do not change witness meaning;
- [ ] no forwarded constrained target receives `EMPTY` conformance environment unless it truly has no requirements;
- [ ] both target and initiating result boundaries remain enforced;
- [ ] bilateral lhs and reflected orientations enter through attribute-aware selected-send activation;
- [ ] bilateral decline still falls through correctly;
- [ ] generic bilateral evidence survives mediation;
- [ ] dynamic positional rest works;
- [ ] dynamic labeled rest works;
- [ ] split/complete rest works;
- [ ] repeated rest `proceed()` preserves cursor semantics;
- [ ] stateless class-side mediation works;
- [ ] class-side hidden-state misuse is rejected before runtime;
- [ ] class-wide mediation includes effective inherited behavior;
- [ ] overrides are mediated exactly once;
- [ ] class-wide closure does not mutate after publication;
- [ ] same declaration called through different surfaces retains actual per-call `S`;
- [ ] dynamic hidden state works through subclass receivers;
- [ ] undecorated call path retains no attribute scan;
- [ ] executable schema remains 14;
- [ ] portable bytecode ABI remains 7;
- [ ] only proven-supported dynamic lowering guards are removed;
- [ ] representation/artifact barriers remain intact;
- [ ] checkpoint, walkthrough, and handoff are updated.

At that point P3 has completed Milestone C **for source execution**.

It does not mean:

```text
P5 representation complete
P7 artifact/reflection complete
ATTR001 release certified
```

Those remain separate milestones.

---

# 28. Immediate implementation starting point

The first implementation session should begin with the two causal regressions specified by T1:

1. **constrained forward with reordered requirements**, where the forwarded target body calls both requirements;
2. **bilateral dynamic mediation**, including first-orientation `unsupported()` decline.

Once those failures are pinned, the first production fix should be the target call-environment path in `forward_attribute_declaration`.

That is the highest-leverage P3 change because it closes the most direct generic soundness hole and establishes a reusable evidence path before broader dynamic shapes are enabled.

---

# 29. Bottom line

P3 is well-scoped and implementation-ready. The key architectural decisions are already made; execution should resist redesign.

The plan's deepest requirement is:

> **Dynamic attributes must preserve Telos's already-proven typed-dispatch evidence rather than reconstructing dispatch facts after the fact.**

Everything else in P3 follows from that:

- `proceed` consumes a frozen continuation;
- `forward` receives a fresh target-certified call environment;
- bilateral orientations preserve their own evidence;
- rest calls preserve the full Pack contract;
- class-wide behavior freezes semantic publication;
- class-side mediation does not fabricate storage;
- runtime reach expands only after each shape is proven end to end.

This makes P3 the correct boundary at which Telos's dynamic-language-style declaration mediation becomes a fully typed runtime facility rather than a fixed-shape special case.
