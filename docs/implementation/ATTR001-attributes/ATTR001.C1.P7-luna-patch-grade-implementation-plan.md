---
id: ATTR001.C1.P7
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - ATTR001.C1.P3
  - ATTR001.C1.P5
  - ATTR001.C1.P4.2
follows: ATTR001.C1.P5
supersedes: null
repository: telos-lang/telos
branch: feat-attributes
prepared: 2026-11-21
prepared_against_revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
title: "Attribute Reflection, Artifact, Incremental and Certification Closure — Luna Patch-Grade Implementation Plan"
---

# ATTR001.C1.P7 — Attribute Reflection, Artifact, Incremental and Certification Closure
## Luna Patch-Grade Implementation Plan

## 0. Executor contract

P7 is the ATTR001 **Milestone E and promotion/release closure plan**. P3 and P5 establish source-runtime behavior; P7 makes that behavior descriptive, durable, importable, incrementally stable and certifiable.

The implementer works under strict ownership rules:

- attribute reflection enriches existing canonical declaration/method/type identities; it does not create decorated identities or executable capabilities;
- artifacts persist normalized semantic/runtime recipes, never live VM \`Value\` graphs, continuation cursors, \`StorageCell\` activations or raw hidden offsets;
- semantic artifact import must restore enough normalized attribute authority for downstream source-free compilation to produce the same lowering as a clean source build;
- executable artifact materialization restores hidden-layout identities, pending chain/representation recipes and registration publication inputs, then uses the same runtime installation/publication paths as source compilation;
- the approved executable compatibility remains schema 14 / portable bytecode ABI 7 unless an unavoidable incompatibility is proven and escalated;
- structural type/surface/route/callable identity fingerprints are not polluted by behavior-only attribute metadata; attribute publication receives its own normalized durable identity;
- source, incremental, semantic-artifact and executable-artifact execution are differential oracles for one another;
- undecorated dispatch must remain free of runtime attribute scans.

P7 is intentionally broad because splitting persistence from incremental identity or reflection would allow one of those surfaces to stabilize against an incomplete serialized ontology. The tasks below stage the work so the public descriptor model is fixed before codecs/fingerprints are committed.

### 0.1 Architectural rulings adopted by P7

**P7-R1 — one reflection ontology.**

Existing \`TypeConstructor\`, \`Behavior\`, \`Method\`/method descriptor, structural surface, route, product and variant identities remain canonical. Attributes add immutable descriptive metadata keyed to those identities. There is no \`DecoratedMethod\`, \`AttributeSurface\`, alternate route identity or executable reflection handle.

**P7-R2 — preserve existing callable attribute querying while adding provenance.**

The live Universe currently exposes typed \`Method.attributes<T>() -> PositionalPack<T>\`. P7 does not remove a functioning ratified/current method API merely because the candidate attribute reflection document discusses a descriptor-Pack alternative. P7 first reconciles the specs to the live accepted callable reflection owner. Passive values remain available through the existing method attribute query; new provenance descriptors are additive and observational.

If the accepted reflection owner at P7 execution time has moved to a different canonical method descriptor API, adapt mechanically but preserve the rule: one existing callable identity plus additive provenance.

**P7-R3 — decomposed provenance descriptors, not a universal effect bag.**

Use immutable descriptive products with one application descriptor and effect-specific descriptors:

\`\`\`text
AttributeApplicationDescriptor
HiddenSlotDescriptor
StorageRepresentationDescriptor
MediationDescriptor
RegistrationDescriptor (if public registration provenance is exposed)
\`\`\`

An application descriptor identifies the source application/value/target/protocols. Effect descriptors reference that application. This avoids a growing untyped \`effects: Any\` bag while preserving zero-or-many effects per application.

**P7-R4 — reflection exposes logical facts only.**

Ordinary reflection may expose:

- application order/value;
- canonical target;
- privileged protocol categories;
- hidden-state key + logical type;
- representation target + representation type identity;
- mediation tier/order;
- registration target/key/metadata where visibility permits.

Ordinary reflection may not expose:

- raw hidden/physical offset;
- hidden receiver;
- \`LayoutSlot\`, \`DynamicLayoutSlot\`, \`StorageCell\`;
- continuation cursor;
- selected Site/Arm capability;
- runtime conformance environment;
- compiler-issued staging context;
- mutable live policy state.

**P7-R5 — persist recipes, not activated runtime state.**

Artifacts serialize canonical identities and lowering recipes:

\`\`\`text
AttributeApplicationId / argument identity
hidden slot reservations
executable chain descriptors + witness recipes
representation descriptors + witness recipes
registration descriptors
semantic applicability/provider products
\`\`\`

Artifact load reconstructs runtime pending plans and lets existing source-runtime materialization make live values.

**P7-R6 — physical offsets are recomputed/validated.**

Artifacts persist hidden/storage identities and logical layout order, not trusted raw offsets. The loader rebuilds the layout under the same inherited-prefix/product-layout rules and rejects mismatches.

**P7-R7 — semantic artifacts are downstream compilation authority.**

Imported \`SemanticSnapshot\` must no longer initialize attribute analyses, privileged attributes and pending providers to empty when the artifact contains them. The normalized imported product must be sufficient to reproduce target applicability, provider obligations and lowering without source hook re-execution.

**P7-R8 — raw static evaluator traces are not durable products.**

Do not serialize evaluator machine state, budgets, stack traces or compiler-issued context objects. Persist accepted results: reduced static values/identities, selected protocols/targets, normalized staged effects, plans and witness evidence/recipes.

**P7-R9 — registrations replay through the same atomic publication path.**

Artifact-loaded registration recipes feed \`VM::publish_module_attribute_registrations\` (or its live equivalent) after successful module initialization. Do not deserialize directly into the public runtime catalog.

**P7-R10 — attribute publication has a separate stable fingerprint.**

Structural declaration/surface/callable fingerprints remain based on structural/type semantics. A normalized attribute-publication fingerprint covers publication-affecting applications/effects/witnesses. Incremental dependencies consume that fingerprint where behavior/metadata publication depends on it.

**P7-R11 — executable schema 14 and bytecode ABI 7 remain fixed.**

Attribute persistence is added through versioned module-owned semantic/executable sections and existing semantic pools/recipes. If the current artifact container cannot carry the required section without changing top-level executable schema, STOP AND CONSULT before bumping compatibility.

**P7-R12 — source/artifact equivalence is the final oracle.**

For each representative attribute family compare:

\`\`\`text
A clean source build
B second incremental build
C semantic artifact reconstruction
D executable artifact materialization
\`\`\`

Observable declaration identity, runtime behavior, reflection/provenance and registration results must match.

---

## 1. Goal

Complete ATTR001 by reconciling and implementing public provenance reflection, persisting/importing normalized attribute semantic and executable products, integrating precise incremental fingerprints, proving clean/incremental/artifact equivalence, and running the scoped release certification and performance gates.

## 2. Checkpoint acceptance objective

P7 is the **Milestone E + ATTR001 promotion closure**.

P7 is complete only when:

1. the public reflection descriptor model is singular, typed and authority-safe;
2. method/declaration/storage/component/variant attribute metadata observes frozen application/provenance order;
3. semantic artifacts reconstruct attribute analysis/privilege/provider/publication products instead of dropping them;
4. executable artifacts restore hidden layout, method chains, representations and registrations without serializing live VM authority;
5. stale or malicious attribute artifact identities/witnesses are rejected;
6. incremental fingerprints invalidate exactly when normalized attribute publication changes;
7. clean, incremental, semantic-artifact and executable-artifact behavior is equivalent for the reference matrix;
8. artifact determinism passes;
9. the undecorated-send no-scan invariant is proven;
10. remaining broad failures are classified truthfully and the checkpoint records release status accurately.

## 3. Repository grounding

Prepared against the pre-P3/P5 planning revision:

\`\`\`text
repository: telos-lang/telos
branch: feat-attributes
planning revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
execution predecessors:
  ATTR001.C1.P3
  ATTR001.C1.P5
\`\`\`

Verified persistence/reflection gaps at that revision:

- \`telos-core/src/artifact/capture.rs\` rejects any \`ClassLayout\` with hidden attribute slots via \`UnsupportedAttributeLayout\`.
- method constant capture rejects any method with \`attribute_chain.is_some()\` as unsupported \`"attribute executable chain"\`.
- retained passive method attribute values themselves are already serializable through ordinary constant capture.
- semantic artifact import constructs snapshots with \`attribute_analyses\`, \`privileged_attributes\` and \`pending_attribute_providers\` as empty maps.
- executable schema 14 already persists caller receiver surfaces; portable bytecode ABI 7 is current.
- semantic world artifacts already have versioned aggregate sections and portable call-environment recipes.
- module registration publication already occurs atomically after successful initializer execution; artifact persistence is the missing part.
- \`packages/universe/src/callable/method.telos\` currently provides \`Method.attributes<T>()\`.
- \`packages/universe/src/reflect/metadata_attribute.telos\` describes source/module metadata literals and must not be overloaded as the new privileged-attribute provenance ontology.
- candidate \`docs/spec/next/attributes/reflection.md\` and the later verification decision differ in exact descriptor shape and must be reconciled before public implementation.
- the completion requirements explicitly require source/incremental/semantic-artifact/executable-artifact equivalence, negative artifact validation, artifact determinism and no attribute scan on undecorated sends.
- the checkpoint records an earlier broader Universe run with nine failures whose predecessor/baseline status remains unclassified.

P7 execution must re-ground all paths against the P3/P5 completion SHA before editing codecs.

## 4. Required reads before implementation

\`\`\`text
AGENTS.md
docs/workflow/implementation-record-lifecycle-convention.md
docs/workflow/luna-patch-grade-plan-schema.md
docs/workflow/shared-consultation-escalation-protocol.md
docs/workflow/commit-and-push-discipline.md

docs/implementation/ATTR001-attributes/CHECKPOINT.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P5-walkthrough.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P5-handoff.md

docs/spec/next/attributes/reflection.md
docs/spec/next/attributes/model.md
docs/spec/next/attributes/lifecycle.md
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/next/attributes/case-metadata-registration.md
docs/spec/next/attributes/case-representation-and-provision.md
docs/spec/arch/attributes/telos-attributes-completion-requirements.md
docs/spec/lang/reflection/README.md
docs/spec/lang/reflection/runtime-typing.md
docs/spec/lang/reflection/metadata.md
docs/spec/lang/dispatch/callable-reflection.md
docs/spec/lang/dispatch/surfaces.md
docs/spec/lang/structural/reflection.md

packages/universe/src/callable/method.telos
packages/universe/src/object/behavior.telos
packages/universe/src/reflect/type_descriptor.telos
packages/universe/src/reflect/metadata_attribute.telos
packages/universe/src/attribute.telos

telos-semantic/src/attribute_analysis.rs
telos-semantic/src/attribute_staging.rs
telos-semantic/src/attribute_context.rs
telos-semantic/src/snapshot.rs
telos-semantic/src/artifact/projection.rs
telos-semantic/src/artifact/import.rs
telos-semantic/src/db/fingerprint.rs

telos-core/src/compiler/attribute_plan.rs
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/initialize.rs
telos-core/src/modules/materialize.rs
telos-core/src/artifact/capture.rs
telos-core/src/artifact/project.rs
telos-core/src/artifact/semantic.rs
telos-core/src/artifact/semantic_materialize.rs
telos-core/src/method/object.rs
telos-core/src/primitive/attribute.rs
telos-core/src/primitive/reflection.rs
telos-core/src/heap/trace.rs

telos-compiler-artifact/src/semantic/**
telos-compiler-artifact/src/executable/**
telos-type-meta/src/** identity/fingerprint/metadata owners

artifact determinism tests
semantic artifact import/export tests
module registration tests
reflection tests
\`\`\`

## 5. Normative authority

| Authority | P7 dependency |
|---|---|
| accepted reflection specs | existing canonical identities, viewer/access authority, immutable descriptors |
| attribute reflection candidate after T1 reconciliation | application/effect provenance, no live authority |
| attribute lifecycle | frozen publication/snapshot semantics |
| artifact architecture/specs | versioned validated portable products, stable identities |
| incremental semantic DB rules | portable product fingerprints and dependency-driven invalidation |
| P3/P5 walkthroughs | source-runtime oracle for chains, slots, representations and registrations |
| checkpoint P7 approval | schema 14 / ABI 7; versioned module-owned semantic section |

Where a candidate attribute spec conflicts with an accepted reflection owner or landed public API, T1 resolves it explicitly and records the amendment before production code.

## 6. Takeover state

After P3/P5, the following interfaces must be treated as stable inputs:

| Concept | Expected P3/P5 symbol/owner | P7 invariant |
|---|---|---|
| application identity | \`AttributeApplicationId\` | stable owner/declaration/name/occurrence |
| frozen plan | \`FrozenAttributePlan\` | normalized pre-publication semantic effects |
| executable chain | \`AttributeExecutableChainLoweringSpec\` | exact callable + mediators/provider recipes |
| runtime method chain | \`MethodAttributeChain::Pending/Ready\` | artifact restores Pending, not Ready live values |
| hidden slot | \`HiddenSlot\` / ClassLayout mapping | artifact stores identity/order, recomputes offset |
| representation plan | \`AttributeRepresentationLoweringSpec\` | artifact stores descriptor/witness recipe, not cell |
| runtime representation | P5 registry | materialized live state rebuilt from pending recipe |
| registration | \`AttributeRegistrationLoweringSpec\` | replay through atomic publication |
| passive method attrs | \`MethodObject.attributes\` | remain ordinary reflected values |
| call environment recipe | \`RuntimeCallEnvironmentRecipe\` | artifact portable proof authority |
| source runtime oracle | P3/P5 focused tests | artifact paths must be observationally equal |

## 7. Architecture

### 7.1 Canonical provenance model

T1 should ratify an additive Universe model equivalent to:

\`\`\`telos
intrinsic data AttributeApplicationDescriptor internal(
  sourceOrdinal: Int,
  value: Any,
  target: AttributeTargetDescriptor,
  protocols: PositionalPack<TypeConstructor>,
)

intrinsic data HiddenSlotDescriptor internal(
  application: AttributeApplicationDescriptor,
  key: Symbol,
  logicalType: TypeDescriptor,
)

intrinsic data StorageRepresentationDescriptor internal(
  application: AttributeApplicationDescriptor,
  storage: AttributeTargetDescriptor,
  representation: TypeDescriptor,
)

intrinsic data MediationTier {
  Dynamic
  Implementation
}

intrinsic data MediationDescriptor internal(
  application: AttributeApplicationDescriptor,
  tier: MediationTier,
  ordinal: Int,
)

intrinsic data RegistrationDescriptor internal(
  application: AttributeApplicationDescriptor,
  target: RegistrationTargetIdentity,
  key: Any,
  metadata: Any,
)
\`\`\`

Exact target enum/product structure may reuse existing declaration descriptors rather than inventing a parallel type constructor hierarchy. The important shape is application identity separated from effect-specific facts.

Declaration metadata then exposes immutable Packs of these descriptors as applicable. Method reflection should expose the application/effect descriptors for that exact arm while retaining existing \`attributes<T>()\`.

### 7.2 Semantic durable attribute section

Add one versioned semantic artifact family owned by the module, conceptually:

\`\`\`rust
AttributeSemanticSectionV1 {
    applications: Vec<PortableAttributeApplicationV1>,
    analyses: Vec<PortableAttributeAnalysisV1>,
    privileged: Vec<PortablePrivilegedAttributeV1>,
    pending_providers: Vec<PortablePendingProviderV1>,
    plans: Vec<PortableFrozenAttributePlanV1>,
}
\`\`\`

Do not copy Rust internal structs blindly. Portable rows use stable module/declaration/callable/storage/parameter identities and portable static values/type references.

Required contents must be sufficient to reconstruct:

- application/source occurrence identity and static arguments/value reference;
- exact target view and selected privileged protocols;
- pending-provider status;
- normalized effects/plan;
- witness/evidence fingerprints or portable proof recipes needed by lowering;
- provenance spans only where durable diagnostics/reflection require them.

### 7.3 Executable attribute section

The executable image needs module-owned installation recipes, conceptually:

\`\`\`rust
ExecutableAttributeSectionV1 {
    hidden_slots: Vec<PortableHiddenSlotRecipeV1>,
    chains: Vec<PortableAttributeChainRecipeV1>,
    representations: Vec<PortableAttributeRepresentationRecipeV1>,
    registrations: Vec<PortableAttributeRegistrationRecipeV1>,
}
\`\`\`

This may live in the existing semantic pools/module recipe structure rather than a literal new top-level type. Preserve schema 14 by adding a versioned optional/module-owned section inside a compatibility envelope that already supports semantic pool extension.

### 7.4 Materialization order

Artifact loading must mirror source publication order:

\`\`\`text
decode + validate portable identities
    ↓
import semantic attribute products
    ↓
materialize declaration/class/data layouts
    ↓
recompute hidden/represented physical mappings
    ↓
install MethodAttributeChain::Pending recipes
    ↓
install P5 representation Pending recipes
    ↓
run module initializer
    ↓ success
publish registration recipes atomically
    ↓
freeze public reflection snapshot/provenance
\`\`\`

No registration publishes before initializer success.

### 7.5 Fingerprint architecture

Keep structural fingerprints separate:

\`\`\`text
DeclarationSurfaceFingerprint
CallableSignatureFingerprint
Route/Type identity
    ← unchanged by behavior-only publication
\`\`\`

Add/extend an attribute-publication product fingerprint:

\`\`\`text
owner declaration
ordered AttributeApplicationId
reduced static value identity
selected target view
privileged protocol identity
normalized effect sequence
hidden slot key + logical type
representation storage + representation/witness identities
chain target + tier/order + provider
registration key/metadata identities
relevant witness/proof fingerprints
\`\`\`

Source ranges/comments are input/provenance fingerprints where needed but not semantic product identity unless observable.

### 7.6 Differential equivalence harness

Build one reusable test helper that compiles/runs the same package through four paths:

\`\`\`text
source-clean
incremental-second
semantic-artifact dependency reconstruction
executable-artifact materialization
\`\`\`

Capture a normalized observable result:

- program output/result;
- reflected attribute/provenance metadata;
- registration catalog;
- selected declaration/type identities where exposed.

Compare these rather than creating four unrelated tests.

## 8. Ownership boundaries

### Owns

- public attribute provenance descriptor reconciliation/implementation;
- semantic attribute artifact projection/import;
- executable attribute recipe capture/materialization;
- hidden slot/chain/representation/registration persistence;
- negative artifact validation;
- attribute publication fingerprints/incremental invalidation;
- differential equivalence harness;
- artifact determinism;
- performance no-scan proof;
- final ATTR001 checkpoint certification/status.

### Does not own

- changing P3 dynamic semantics;
- changing P5 logical/physical representation laws;
- new late decoration;
- changing structural type identity to include attribute effects;
- public live-state debugger APIs;
- optimizer/JIT-specific attribute lowering;
- broad unrelated compiler cleanup.

### Source-of-truth table

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| attribute source application | semantic attribute analysis | reflection/artifact/fingerprint | reconstruct from retained runtime value class |
| privileged applicability | semantic staging | frozen plan/import | rediscover during artifact load |
| normalized effects | FrozenAttributePlan | lowering/artifact/provenance | rerun hooks from artifact |
| physical offset | live layout reconstruction | VM | trusted serialized offset |
| chain target/order | lowering spec | MethodAttributeChain Pending | derive from Method.attributes |
| representation physical type/witness | lowering spec/P5 plan | runtime registry | infer from stored P |
| registration publication timing | module initializer lifecycle | source/artifact runtime | direct catalog deserialize |
| reflection visibility | existing reflection authority/viewer | provenance queries | attribute-specific bypass |
| attribute publication fingerprint | semantic DB normalized product | incremental deps/artifacts | whole-source hash as semantic identity |

## 9. Global invariants

- **INV-01 — ONE-ONTOLOGY.** Attribute metadata annotates existing canonical declaration/method/type identities.
- **INV-02 — OBSERVATIONAL.** Reflection grants no execution, continuation, hidden receiver or compiler context authority.
- **INV-03 — LOGICAL-REFLECTION.** Representation provenance never replaces reflected logical \`T\` with physical \`P\`.
- **INV-04 — NO-OFFSETS.** Ordinary reflection and portable semantic provenance expose no raw hidden/physical offsets.
- **INV-05 — SNAPSHOT.** Reflected attribute metadata follows the same publication-world/snapshot immutability rules as its owning descriptor.
- **INV-06 — VIEWER.** Private/internal storage/member provenance obeys existing reflection viewer/access filtering.
- **INV-07 — PORTABLE-IDENTITY.** Artifacts use stable canonical identities, never raw arena IDs or heap handles.
- **INV-08 — RECIPE-NOT-LIVE.** Artifacts persist pending recipes/plans, never Ready chains, live cells, invocation frames or runtime Values without portable constant recipes.
- **INV-09 — REBUILD-OFFSETS.** Hidden/physical layout offsets are recomputed and validated from identities/order.
- **INV-10 — INIT-ATOMIC-REG.** Artifact registrations publish only after successful module initialization through the normal publication path.
- **INV-11 — SEMANTIC-IMPORT.** Imported snapshots retain attribute analyses/privilege/provider authority sufficient for downstream lowering.
- **INV-12 — NO-HOOK-REPLAY.** Artifact import does not re-execute privileged hook source to recover accepted effects.
- **INV-13 — FINGERPRINT-SEPARATION.** Behavior/provenance attributes do not perturb unrelated structural type/surface identity.
- **INV-14 — ATTRIBUTE-FINGERPRINT.** Any semantic publication change that affects runtime/reflection/registration changes the attribute publication fingerprint.
- **INV-15 — DETERMINISTIC.** Equal normalized attribute products serialize/fingerprint byte-for-byte independent of process/checkout path/allocation order.
- **INV-16 — SOURCE-ARTIFACT-EQUIVALENT.** Source/incremental/semantic-artifact/executable-artifact observable behavior matches.
- **INV-17 — VALIDATE-FAIL-CLOSED.** Stale target/witness/storage/application identities are rejected during artifact validation/materialization.
- **INV-18 — ABI-STABLE.** Executable schema 14 and portable bytecode ABI 7 remain unchanged under P7-R11.
- **INV-19 — FAST-UNDECORATED.** Undecorated calls never scan \`Method.attributes\` or provenance tables.
- **INV-20 — PASSIVE-COMPAT.** Existing passive method attribute queries remain valid and preserve attachment order.

## 10. Non-goals

- Debugger-only live hidden state.
- Serialized continuation/invocation state.
- Late dynamic redecorating.
- New distributed artifact cache protocol.
- Reworking generic artifact architecture unrelated to attributes.
- Replacing existing method reflection APIs wholesale.
- New framework duplicate-registration policy.
- Performance optimization beyond protecting the undecorated fast path.

## 11. Expected impact map

### Specs/Universe

- \`docs/spec/next/attributes/reflection.md\` and verification companion — descriptor convergence.
- \`packages/universe/src/**\` reflection declarations — additive descriptors/accessors.
- native metadata catalog/generated Universe artifact if required.

### Semantic artifacts

- \`telos-semantic/src/artifact/projection.rs\`
- \`telos-semantic/src/artifact/import.rs\`
- \`telos-semantic/src/snapshot.rs\`
- \`telos-semantic/src/db/fingerprint.rs\`
- \`telos-compiler-artifact/src/semantic/**\`

### Executable artifacts

- \`telos-core/src/artifact/capture.rs\`
- \`telos-core/src/artifact/semantic.rs\`
- \`telos-core/src/artifact/semantic_materialize.rs\`
- \`telos-core/src/modules/materialize.rs\`
- \`telos-core/src/modules/initialize.rs\`
- \`telos-compiler-artifact/src/executable/**\`

### Runtime reflection

- method/declaration/behavior reflection primitives;
- immutable descriptor construction/packing;
- viewer filtering;
- P5 registry descriptive projection.

### Tests

- semantic artifact round trips;
- executable artifact capture/materialization;
- negative validation;
- registration artifact load;
- reflection provenance;
- incremental invalidation;
- determinism;
- four-path differential matrix;
- focused performance/path inspection.

### Unexpected-touch rule

STOP AND CONSULT before changing top-level executable compatibility, generic stable identity formats, unrelated semantic world schemas globally, or P3/P5 runtime semantics.

## 12. Implementer decision authority

### 12.1 FIXED

- additive existing-identity reflection;
- decomposed provenance descriptors;
- no authority leakage;
- persist normalized recipes;
- no hook replay;
- recompute offsets;
- same registration publication path;
- fingerprint separation;
- schema 14 / ABI 7 unless escalated;
- differential equivalence requirement.

### 12.2 MECHANICALLY FLEXIBLE

- exact portable row names;
- whether attribute section is physically a dedicated aggregate or module semantic-pool table;
- descriptor packing representation;
- internal reflection primitive helper decomposition;
- fingerprint function naming;
- equivalence harness module placement.

### 12.3 VERIFY-FIRST

| Assumption | Verify | If false |
|---|---|---|
| accepted callable reflection still permits current \`Method.attributes<T>()\` | live accepted spec + Universe | reconcile spec; STOP only if removal is normative and migration is material |
| artifact container can add a versioned module-owned section without executable schema bump | compiler-artifact executable/module format | use supported extension; STOP before compatibility bump |
| stable identities exist for all \`AttributeStorageId\` variants | type-meta/semantic stable identity exporters | add portable stable representation; STOP if source-local identity has no durable form |
| static attribute values already have portable constant recipes | static constant/artifact projection | reuse; add narrowly missing immutable product support |
| semantic snapshot artifact aggregate can carry attribute rows | semantic world aggregates | add versioned family |
| P5 representation runtime can be restored from Pending lowering recipe | P5 handoff | preserve its interface; do not serialize Ready |
| class-wide closure identity is durable | P3 semantic product | persist exact callable list/plan |
| existing module registration publication is callable after artifact materialization | \`modules/initialize.rs\` | route through same function; do not duplicate |
| current determinism harness has package/source-artifact modes suitable for extension | artifact tests | extend mechanically |

## 13. Global STOP / CONSULT triggers

Stop if:

1. public provenance would require a parallel method/type identity;
2. a descriptor needs to expose hidden receiver/offset/live capability to be useful;
3. semantic import cannot reconstruct downstream lowering without replaying hook bodies;
4. a stable identity for storage/application/target cannot be represented without changing global identity policy;
5. attribute persistence requires serializing live VM \`Value\` identity rather than portable constant recipes;
6. top-level executable schema or bytecode ABI must change;
7. artifact load would have to publish registrations before initializer success;
8. physical offsets must be trusted from serialized bytes rather than reconstructed;
9. behavior-only attributes would need to change structural route/type fingerprints;
10. deterministic serialization depends on arena/allocation order;
11. source and artifact behavior diverge after one serious corrective attempt;
12. a broad release failure is soundness-related and cannot be classified without architecture work;
13. two fixes have materially different compatibility/identity semantics;
14. an invariant above must be weakened.

## 14. Debugging budget

Mechanical codec/version errors: up to three coherent correction cycles.

Semantic/artifact equivalence failures: record Observed/Hypothesis/Evidence/Prediction/Test, one serious correction per root cause, then consult if persistent.

Architectural compatibility issue: zero speculative schema/identity redesigns.

Never "fix" determinism by sorting on unstable debug strings or filesystem paths.

## 15. Testing surface analysis

| Coverage ID | Dimension | Invariant(s) | Required case |
|---|---|---|---|
| CV-01 | method passive attrs | INV-20 | existing typed attribute query order unchanged |
| CV-02 | application provenance | INV-01/02/05 | exact source order/value/target reflected |
| CV-03 | hidden slot provenance | INV-02/03/04 | key/logical T visible; offset/capability absent |
| CV-04 | representation provenance | INV-03/04 | logical storage/T + representation type; no P value/offset |
| CV-05 | mediation provenance | INV-01/02 | tier/order/application reflected; no cursor/Arm |
| CV-06 | component/variant metadata | INV-01/03/06 | data metadata preserves logical shapes and access |
| CV-07 | viewer filtering | INV-06 | private storage metadata filtered consistently |
| CV-08 | snapshot immutability | INV-05 | captured descriptor does not mutate after later publication |
| CV-09 | semantic attr roundtrip | INV-07/11/12 | analyses/privilege/providers/plans import equal |
| CV-10 | hidden slot executable roundtrip | INV-08/09/16 | source/artifact hidden state behavior equal |
| CV-11 | chain executable roundtrip | INV-08/16 | implementation/dynamic/provision chain equal |
| CV-12 | representation roundtrip | INV-03/08/16 | P5 represented storage behavior equal |
| CV-13 | registration roundtrip | INV-10/16 | artifact-loaded registration publishes after success |
| CV-14 | initializer failure | INV-10 | failed artifact-loaded module publishes no registrations |
| CV-15 | stale target negative | INV-17 | chain/registration target mismatch rejected |
| CV-16 | stale witness negative | INV-17 | witness fingerprint/recipe mismatch rejected |
| CV-17 | hidden identity mismatch | INV-09/17 | wrong app/key/order rejected |
| CV-18 | representation storage mismatch | INV-17 | wrong storage/logical target rejected |
| CV-19 | invalid relocation | INV-07/17 | bad semantic pool/type/constant relocation rejected |
| CV-20 | passive metadata fingerprint | INV-13/14 | relevant metadata change affects attribute product, not structural identity |
| CV-21 | dynamic config invalidation | INV-14 | \`@retry(maximum:3)\`→4 invalidates publication product |
| CV-22 | unrelated edit stability | INV-13/15 | comment/source movement does not perturb semantic product |
| CV-23 | witness invalidation | INV-14 | privileged conformance/protocol implementation change invalidates dependent plan |
| CV-24 | incremental equivalence | INV-16 | clean vs second build match |
| CV-25 | four-path lazy/config | INV-16 | implementation/provider/slot family |
| CV-26 | four-path retry/trace | INV-16 | dynamic family |
| CV-27 | four-path representation | INV-16 | P5 family |
| CV-28 | four-path registration | INV-16 | catalog family |
| CV-29 | artifact determinism | INV-15 | fresh processes/checkouts produce equal attribute sections/digests |
| CV-30 | undecorated dispatch | INV-19 | no attribute/provenance scan |
| CV-31 | decorated cost shape | INV-19 | one/two mediator costs use frozen chain, not metadata discovery |
| CV-32 | legacy schema read | INV-18 | schema 13/older compatible artifacts still decode per existing policy |
| CV-33 | current schema | INV-18 | schema 14 remains current |

## 16. Verification execution budget

### BUILD MODE

- exact codec/roundtrip test for the family being added;
- \`cargo check\` only for cross-crate schema/signature propagation;
- no workspace test loops.

### STABILIZE MODE

- semantic artifact import/export filters;
- executable capture/materialization attribute filters;
- reflection attribute filters;
- incremental fingerprint filters;
- module registration artifact filters.

### CERTIFY MODE

P7 owns the first broad ATTR001 certification after all focused gates pass.

Verification ladder:

\`\`\`text
T0 — exact descriptor/codec regression
T1 — attribute artifact/reflection family
T2 — semantic/executable artifact owning suite
T3 — incremental + module integration
T4 — telos-core/telos-semantic affected crate gates
T5 — workspace/Universe certification only at final named gate
\`\`\`

### During BUILD explicitly defer

\`\`\`text
cargo test --workspace
full clippy
full corpus
performance suite
unrelated package tests
\`\`\`

## 17. Baseline / unrelated failure policy

Use A/B/C/D classification.

The checkpoint's nine earlier broad Universe failures start as **C: predecessor status unknown**. At final certification, perform one bounded classification pass against the branch baseline/control. P7 does not automatically fix D failures. A release gate may be \`BASELINE_BLOCKED\` rather than falsely marked failed/green.

# 18. Tasks

## T1 — Reconcile and freeze the public provenance descriptor model

### Purpose

Resolve candidate-spec/live-reflection inconsistencies before codec/public API work.

### Preconditions

- P3/P5 source-runtime semantics complete.

### Consumes

- accepted reflection owners;
- candidate attribute reflection doc;
- live \`Method.attributes<T>()\`;
- P3/P5 provenance facts.

### Produces

One authoritative reflection model and synchronized specs.

### Files and symbols

Modify \`docs/spec/next/attributes/reflection.md\`, verification companion and README references as necessary. Do not edit accepted reflection owners unless the attribute candidate requires an explicit additive amendment.

### Required implementation shape

Ratify:

- existing passive method attribute query remains canonical for values;
- additive immutable application/effect descriptors;
- declaration/storage/component/variant descriptive homes;
- viewer filtering;
- snapshot behavior;
- no authority/live state.

Specify exact fields and names used by T2/T3; remove contradictory alternate examples.

### Forbidden approaches

- leaving two descriptor APIs "both possible";
- replacing callable reflection identity;
- exposing hidden offsets or runtime capabilities.

### Tests to run now

None.

### Acceptance

One implementable public descriptor model with no conflict against accepted reflection identity rules.

### Checkpoint update

Record P7 reflection ruling.

---

## T2 — Publish canonical semantic provenance products

### Purpose

Create one normalized semantic source for runtime reflection, artifact projection and fingerprints.

### Preconditions

- T1 model ratified.

### Consumes

- \`attribute_analyses\`;
- \`privileged_attributes\`;
- pending providers;
- frozen plans;
- P3 class-wide closure;
- P5 representations.

### Produces

A semantic \`AttributePublicationMetadata\`-equivalent table keyed by existing declaration/callable/storage/component identities.

### Files and symbols

Modify semantic attribute/snapshot modules. Add immutable product structs only where existing products cannot expose the needed normalized view.

### Required implementation shape

For each application publish:

- exact \`AttributeApplicationId\`;
- source ordinal;
- static/runtime-retained value identity/reference;
- canonical target;
- selected protocol heads;
- normalized effects with exact targets/order.

Do not duplicate live runtime method attributes; passive retained values and publication provenance may reference the same application/value identity.

### Forbidden approaches

- derive provenance by inspecting runtime \`MethodObject.attribute_chain\`;
- store raw compiler context handles;
- stringify target identity.

### Tests to run now

Semantic product unit tests: order, multiple effects, no-effect passive application, class-wide expanded target provenance.

### Acceptance

Reflection/artifact/fingerprint consumers can read one normalized semantic product without re-running staging.

### Checkpoint update

Record semantic provenance owner.

---

## T3 — Implement public reflection descriptors and viewer-safe queries

### Purpose

Expose T2 metadata through existing reflection identities.

### Preconditions

- semantic provenance product stable.

### Consumes

- T1 descriptor API;
- existing method/type/behavior reflection;
- P5 logical type metadata.

### Produces

Universe declarations, native primitives/materializers and tests for CV-01..08.

### Files and symbols

Modify/add an appropriate \`packages/universe/src/reflect/attribute*.telos\` module, method/behavior/type descriptor accessors, native primitive registration, runtime descriptor construction helpers.

Do not overload \`metadata_attribute.telos\` if it remains the source-literal metadata concept.

### Required implementation shape

Use immutable Data/Product values where possible. Queries take/derive the same viewer authority as neighboring reflection APIs. Construct Packs/views from frozen publication-owned metadata; avoid cloning large vectors on every query when a stable immutable view already exists.

Method-specific provenance filters T2 rows by exact \`CallableId\`, including typed route-arm identity.

### Forbidden approaches

- \`DynamicMethod\` acquisition from provenance;
- converting application descriptors into executable handles;
- physical P/offset/cell exposure;
- viewer bypass.

### Tests to run now

CV-01..08 exact reflection tests.

### Acceptance

All descriptor queries are observational, ordered, immutable and viewer-safe.

### Checkpoint update

Record public reflection completion.

---

## T4 — Add semantic artifact encoding/import for attribute products

### Purpose

Make source-free semantic reconstruction preserve attribute authority.

### Preconditions

- T2 normalized product stable;
- portable identities for all target/storage categories verified.

### Consumes

- semantic artifact aggregate/versioning framework;
- stable identity exporters/importers;
- static value/type/proof portable representations.

### Produces

A versioned attribute semantic artifact family plus projection/import.

### Files and symbols

Modify \`telos-compiler-artifact/src/semantic/**\`, \`telos-semantic/src/artifact/projection.rs\`, \`import.rs\`, validation limits, allocation accounting if required.

### Required implementation shape

Portable rows must validate:

- owner/application occurrence uniqueness;
- target belongs to declared owner/category;
- referenced callable/storage/component exists;
- protocol heads are canonical privileged heads;
- pending provider targets are declaration-only where required;
- normalized effect order is deterministic;
- proof/witness references resolve;
- allocation counts obey limits.

On import, populate real snapshot attribute maps/products instead of empty defaults.

Legacy artifacts without the section normalize to empty attribute products, preserving compatibility.

### Forbidden approaches

- re-run hooks during import;
- store raw \`TypeId\`/arena indexes as durable identity;
- silently drop unrecognized effect rows.

### Tests to run now

CV-09 plus negative referential-integrity cases.

### Acceptance

Source snapshot and imported snapshot expose equivalent normalized attribute products.

### Checkpoint update

Record semantic artifact schema/version.

---

## T5 — Persist hidden layouts and executable chains

### Purpose

Remove the first two explicit executable capture barriers.

### Preconditions

- semantic attribute import works;
- P3 runtime Pending chain installation interface stable.

### Consumes

- hidden slot reservations/application identities;
- \`AttributeExecutableChainLoweringSpec\`;
- portable static constants/types/witness recipes.

### Produces

Executable hidden-slot and chain recipes; materializer restoring class layout and \`MethodAttributeChain::Pending\`.

### Files and symbols

Modify \`artifact/capture.rs\`, compiler-artifact executable/module/semantic-pool structures, \`artifact/semantic.rs\`, \`semantic_materialize.rs\`, \`modules/materialize.rs\`.

### Required implementation shape

Hidden slots persist:

\`\`\`text
owner declaration
AttributeApplicationId
key
logical type
reservation/canonical order
\`\`\`

not raw offset.

Chains persist:

\`\`\`text
exact CallableId
ordered mediators:
  application
  tier
  frame
  static descriptor
  protocol witness recipe
body:
  Declared
  or Provided(application/frame/descriptor/witness)
\`\`\`

At materialization recompute layout offsets, validate every identity, then attach \`Pending\` plans to exact MethodObjects.

Only after roundtrip tests pass remove/narrow:

- \`UnsupportedAttributeLayout\`;
- unsupported \`"attribute executable chain"\`.

### Forbidden approaches

- capture \`RuntimeAttributeChain::Ready\`;
- serialize heap \`Value\` handles;
- trust serialized offsets;
- attach by selector text alone.

### Tests to run now

CV-10/11 and CV-15/17/19.

### Acceptance

Hidden state and P3 chains execute identically from source and executable artifact.

### Checkpoint update

Record barriers retired.

---

## T6 — Persist P5 representations and registrations

### Purpose

Close remaining executable publication products.

### Preconditions

- P5 Pending representation interface stable;
- T5 executable attribute section established.

### Consumes

- \`AttributeRepresentationLoweringSpec\`;
- \`AttributeRegistrationLoweringSpec\`;
- module initialization lifecycle.

### Produces

Representation recipes restored into P5 runtime registry and registration recipes replayed after initializer success.

### Required implementation shape

Representation recipe includes:

- exact \`AttributeStorageId\`;
- application;
- static representation descriptor;
- initialize/read/write witness recipes;
- logical/physical type dependencies required by P5.

Materializer validates storage identity/layout then registers the Pending plan. It never serializes a live \`StorageCell\`.

Registration recipe includes application, exact target CallableId, key, metadata and checked specialization evidence. After successful module initializer call the existing publication function.

### Tests to run now

CV-12..14 and CV-18.

### Acceptance

P5 representation and registration observable behavior survives executable artifact loading; initializer failure remains atomic.

### Checkpoint update

Record executable attribute section complete.

---

## T7 — Implement attribute publication fingerprints and incremental dependencies

### Purpose

Make incremental compilation precise without contaminating structural identity.

### Preconditions

- normalized semantic product and artifact rows stable.

### Consumes

- semantic DB fingerprint utilities;
- normalized attribute publication metadata;
- witness/proof portable fingerprints.

### Produces

- attribute publication product fingerprint;
- source-sensitive input fingerprint where appropriate;
- dependency edges from lowering/reflection/artifact products;
- invalidation tests CV-20..24.

### Files and symbols

Modify \`telos-semantic/src/db/fingerprint.rs\`, query/product owners that publish attribute data, artifact package digest integration as required.

### Required implementation shape

Hash semantic identity, not incidental allocation/source position. Use existing \`PortableIdentity\` for types/conformances.

Canonical ordering is:

\`\`\`text
owner
→ application occurrence/source ordinal
→ protocol/effect category
→ target stable identity
→ normalized payload/witness fingerprint
\`\`\`

Source spans may contribute to input fingerprint/diagnostic refresh but not product fingerprint unless publicly observable.

Structural declaration/callable/surface fingerprints remain unchanged when only runtime mediation configuration changes.

### Forbidden approaches

- hash Debug output;
- hash raw \`TypeId\` slots;
- hash filesystem paths;
- fold all attribute source text into structural interface fingerprint;
- skip witness dependencies.

### Tests to run now

CV-20..24.

### Acceptance

Relevant changes invalidate; unrelated movement does not; cold and incremental normalized products match.

### Checkpoint update

Record fingerprint owner/algorithm.

---

## T8 — Build four-path differential equivalence and negative artifact matrix

### Purpose

Use source behavior as the oracle for all persistence paths.

### Preconditions

- T3–T7 focused family tests green.

### Consumes

- source compiler;
- incremental compiler;
- semantic artifact reconstruction;
- executable artifact materializer.

### Produces

Reusable harness and reference cases:

\`\`\`text
@lazy / hidden slot + transform
@config / provider
@trace or @retry / dynamic
representation attribute / P5
registration attribute / catalog
\`\`\`

For each compare normalized observable result across A/B/C/D.

Add negative mutations for stale target, witness, hidden identity, representation storage and relocation.

### Required implementation shape

Avoid snapshot tests that compare unstable pointer/debug text. Normalize canonical IDs/descriptors and program-visible output.

### Tests to run now

CV-25..28 and CV-15..19.

### Acceptance

All four execution modes agree for every reference family; all corrupted artifacts fail closed.

### Checkpoint update

Record differential matrix.

---

## T9 — Artifact determinism and compatibility certification

### Purpose

Prove durable bytes/digests do not depend on process/checkout/allocation order and compatibility remains truthful.

### Preconditions

- differential matrix green.

### Consumes

- existing artifact determinism harness;
- schema 13/14 compatibility readers;
- package/universe artifact builders.

### Produces

CV-29, CV-32, CV-33 evidence.

### Required implementation shape

Run fresh-process and checkout-path determinism tests for artifacts containing attributes. If metadata/source digests differ, localize which normalized attribute row contains unstable provenance.

Do not weaken deterministic digest assertions.

### Tests to run now

Named determinism/codec compatibility suites only.

### Acceptance

Attribute-containing artifacts are byte/digest deterministic according to existing artifact policy; old supported schemas still decode.

### Checkpoint update

Record exact determinism evidence.

---

## T10 — Performance/no-scan proof and focused stabilization

### Purpose

Protect the runtime architecture while closing the feature.

### Preconditions

- source/artifact equivalence green.

### Consumes

- ordinary send path;
- MethodAttributeChain;
- representation fast path.

### Produces

CV-30/31 evidence and focused affected-crate gates.

### Required implementation shape

Code inspection plus existing performance/instrumentation test if available must prove:

\`\`\`text
undecorated method:
  no Method.attributes scan
  no provenance-table scan
  no attribute-plan lookup

decorated method:
  direct MethodAttributeChain check
  frozen mediator vector/cursor
\`\`\`

Representation-unaffected field/data paths similarly avoid representation registry materialization.

### Tests to run now

Focused dispatch/attribute tests and any existing no-allocation/path counter suitable for this invariant. Do not invent a large benchmark framework.

### Acceptance

No runtime discovery loop introduced by P7.

### Checkpoint update

Record performance invariant.

---

## T11 — Final ATTR001 certification and promotion bookkeeping

### Purpose

Run the bounded broad gates necessary to state the truthful final status.

### Preconditions

- all focused P7 gates pass;
- P3/P5 walkthroughs and P7 records current.

### Consumes

- checkpoint completion checklist;
- earlier nine broad Universe failures;
- affected crate suites;
- workspace/release commands prescribed by repository workflow.

### Produces

- classified broad results;
- final ATTR001 checklist;
- P7 walkthrough/handoff;
- promotion recommendation/status.

### Required implementation shape

Run broad gates once, not repeatedly. Diff failures against known baseline/control when possible.

Classification:

- A/B: fix within ATTR001 if causal;
- C: one bounded diagnosis;
- D: record as baseline and do not launder.

If broad release gates are blocked by D failures, report \`BASELINE_BLOCKED\`, not \`RELEASE_COMPLETE\`.

Update stale attribute verification/completion documents so they no longer claim dynamic/chains are absent.

### Acceptance

Every applicable definition-of-done checkbox is either:

\`\`\`text
PASS with evidence
or
explicitly blocked by named external baseline issue
\`\`\`

No unknown attribute-owned gap remains.

## 19. Verification gates

### G1 — Reflection

CV-01..08 PASS.

### G2 — Semantic artifact

CV-09 + referential negatives PASS.

### G3 — Executable hidden/chains

CV-10/11/15/17/19 PASS.

### G4 — Representation/registration artifacts

CV-12..14/18 PASS.

### G5 — Incremental

CV-20..24 PASS.

### G6 — Differential oracle

CV-25..28 PASS.

### G7 — Determinism/compatibility

CV-29/32/33 PASS.

### G8 — Runtime path

CV-30/31 PASS.

### G9 — Final certification

Affected crate/workspace/Universe gates required by current project workflow. Record exact commands and classifications.

## 20. Final focused acceptance

The P7 walkthrough must include a table mapping all CV-01..33 to concrete tests/results.

Do not declare \`RELEASE_COMPLETE\` unless the repository's required broad gates pass without unclassified failures.

## 21. Performance/resource evidence

Required:

- no attribute scan on undecorated send;
- no provenance clone proportional to all declaration metadata on each query when an immutable Pack/view can be reused;
- artifact import respects allocation limits for new sections;
- no per-access rematerialization of P5 representation static values;
- deterministic sorted/ordered serialization without unnecessary global resort in hot runtime paths.

## 22. Checkpoint bookkeeping

### At plan start

- mark P7 active;
- pin P3/P5 completion revisions;
- record live artifact schema versions.

### During

Update after descriptor ratification, semantic artifact schema, executable barrier retirement, fingerprint integration, differential matrix and determinism gate.

### Completion

Set exact:

\`\`\`text
Status
Completion
Verification
\`\`\`

Record commits, broad gate results, baseline classifications, remaining non-ATTR001 issues and next action.

## 23. Walkthrough deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P7-walkthrough.md
\`\`\`

Must include:

- final public descriptor API;
- semantic/executable artifact row diagrams;
- import/materialization order;
- barriers removed;
- fingerprint rules;
- differential matrix;
- negative validation;
- determinism;
- performance/no-scan evidence;
- broad verification classifications.

## 24. Handoff deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P7-handoff.md
\`\`\`

If ATTR001 is fully release-complete, this becomes a maintenance/promotion handoff. If baseline-blocked, it must identify only the external blockers and make clear that attribute implementation itself is complete/focused-tested.

## 25. Completion truth table

\`\`\`text
public descriptor source written            != reflection tests passed
semantic rows encode/decode                  != imported snapshot equivalent
executable rows captured                     != runtime materialization equivalent
focused differential matrix green            != artifact deterministic
artifact deterministic                        != workspace certified
workspace baseline-blocked by unrelated issue != ATTR001 implementation failure
\`\`\`

Use metadata truthfully.

## 26. Plan self-review

Before execution/delivery confirm:

- public provenance has one ontology;
- live authority is never reflected/serialized;
- semantic import no longer drops attribute products;
- hooks are never replayed from artifacts;
- offsets are rebuilt;
- Pending runtime recipes are restored rather than Ready heap state;
- registration timing remains atomic;
- structural fingerprints remain separate;
- attribute fingerprint covers every publication-affecting semantic fact;
- artifact determinism uses stable identities;
- four-path equivalence covers each capability family;
- schema 14/ABI 7 are preserved or an escalation is recorded;
- final broad verification is one named certification phase, not build-loop noise.
