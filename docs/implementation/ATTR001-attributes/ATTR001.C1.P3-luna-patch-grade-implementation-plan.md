---
id: ATTR001.C1.P3
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-plan
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
depends_on:
  - ATTR001.C1.P0
  - ATTR001.C1.P2
  - ATTR001.C1.P4.1
  - ATTR001.C1.P4.2
follows: ATTR001.C1.P4.2
supersedes: null
repository: telos-lang/telos
branch: feat-attributes
prepared: 2026-11-21
prepared_against_revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
title: "Dynamic Attribute Runtime Closure — Luna Patch-Grade Implementation Plan"
---

# ATTR001.C1.P3 — Dynamic Attribute Runtime Closure
## Luna Patch-Grade Implementation Plan

## 0. Executor contract

This plan is designed for GPT-5.6 Luna High/Extra High execution under constrained architectural authority. It closes the remaining runtime-correctness and supported-shape gaps in declaration-owned dynamic mediation. The architecture is already decided: ordinary typed dispatch selects one declaration arm; the selected declaration owns one frozen attribute chain; \`DeclarationInvocation.proceed()\` resumes that frozen chain; \`forward(to:)\` performs a fresh ordinary send.

The implementer:

- may adapt private helper names, local decomposition, borrow/lifetime plumbing, and equivalent internal APIs to the live branch;
- must reuse Telos's canonical generic/conformance call-environment machinery instead of creating attribute-specific proof search or positional witness copying;
- must preserve the single ordinary dispatch kernel and the existing \`MethodAttributeChain\` / \`AttributeInvocationObject\` runtime model;
- must preserve executable schema 14 and portable bytecode ABI 7;
- must keep unsupported-shape guards until the corresponding end-to-end acceptance case passes;
- must not expand P3 into physical storage representation, public reflection provenance, or artifact persistence;
- must follow the sparse verification budget in this plan;
- must keep \`docs/implementation/ATTR001-attributes/CHECKPOINT.md\` current at durable gates;
- must STOP AND CONSULT if a semantic-authority, stable identity, continuation, publication-world, or storage-host boundary must change.

Testing is evidence gathering. Do not run broad suites after routine edits.

### 0.1 Architectural rulings adopted by P3

**P3-R1 — forwarded target evidence uses canonical call-environment recipes.**

A fresh \`DeclarationInvocation.forward(to:)\` target is activated with the target callable's exact type and conformance environment. The conformance environment is materialized from compiler-certified \`RuntimeCallEnvironmentRecipe\` / \`RuntimeConformanceSlotRecipe\` authority. The runtime must never copy witness slots by ordinal from the initiating arm.

**P3-R2 — proof correspondence is semantic, never positional.**

Equivalent overrides may reorder generic bounds. Any reuse of caller evidence occurs through the canonical recipe's \`Forwarded(slot)\` or selected/derived proof recipe after the compiler has matched semantic conformance keys. Runtime code consumes that recipe; it does not infer correspondence from array positions.

**P3-R3 — bilateral orientations retain separate send-site evidence.**

Each \`TryInvokeExact\` orientation is a distinct call boundary. Its caller surface and admitted binding are projected into the existing instruction-indexed executable semantic/send-site machinery. \`TryInvokeExact\` must enter the selected method through the same attribute-aware selected-send kernel as ordinary sends.

**P3-R4 — no executable ABI expansion.**

The fix uses schema-14 send-site rows and existing side tables. Do not add operands to \`TryInvokeExact\`, do not bump portable bytecode ABI 7, and do not bump executable schema 14 for P3.

**P3-R5 — dynamic rest mediation is Pack-authoritative.**

For rest declarations, the selected \`Arm::Arguments\` Pack is the replacement/observation contract. Open positional/labeled lanes are not approximated by fixed argument-type arrays. Existing \`InvocationLayout\` and rest-pack materialization remain the physical call-shape authority.

**P3-R6 — class-side mediation is supported without fabricating instance storage.**

Stateless class-side declaration mediation must execute. P3 must not reinterpret an instance \`DynamicLayoutSlot<R,T>\` as metaclass/static storage. If current staging permits \`DynamicContext.layout\` for a class-side declaration, reject that combination at compile/staging time using the existing attribute-context legality diagnostic family. If accepted specifications are found to require class-side dynamic hidden state, STOP AND CONSULT because that requires a public storage-host/API decision outside this plan.

**P3-R7 — class-wide mediation freezes the effective publication closure.**

\`DynamicClassBehavior<R>.interceptAll\` is expanded against the exact set of interceptable callable identities effective in the declaration's semantic publication snapshot: owned declarations plus inherited/already-admitted behavior that is part of that frozen publication world. It does not subscribe to hypothetical post-publication members. The semantic/dispatch publication product is the source of truth; the compiler may not infer this closure from the local AST member list.

---

## 1. Goal

Complete dynamic attribute runtime mediation end to end by repairing forwarded conformance evidence, carrying bilateral caller/admission evidence, enabling dynamic rest and class-side declaration shapes, freezing class-wide inheritance/publication closure, and retiring the remaining dynamic \`AttributeChainLoweringUnimplemented\` guards only after focused acceptance.

## 2. Checkpoint acceptance objective

P3 is the **Milestone C closure plan** for ATTR001.

P3 is complete when the following are true for source execution:

1. one VM invocation kernel executes dynamic and implementation tiers;
2. repeated \`proceed()\` resumes the same next-cursor without redispatch;
3. \`forward(to:)\` performs a fresh send under the initiating fixed generic arguments and a target-correct conformance environment;
4. bilateral dispatch preserves per-orientation caller surface and selected binding through mediation;
5. dynamic mediation supports exact, getter/setter/index, rest, generic, class-side, and class-wide publication-closure cases allowed by the public API;
6. hidden dynamic instance state remains application-scoped and inherited-slot-safe;
7. unsupported guards are removed only for shapes proven by focused end-to-end tests.

P3 does **not** claim artifact durability or physical representation completion.

## 3. Repository grounding

Prepared against:

\`\`\`text
repository: telos-lang/telos
branch: feat-attributes
revision: 0604df3fcc879ffbab5afb84d280b0a2f3c218a4
checkpoint: ATTR001.C1
checkpoint state: IN_PROGRESS / PARTIAL / UNVERIFIED
\`\`\`

Verified facts at this revision:

- \`AttributeImplementationCall\` retains the selected method, hidden receiver, selector, type environment, conformance environment and optional \`AttributeDynamicCallEvidence\`.
- \`AttributeDynamicCallEvidence\` retains caller surface, fixed route type arguments, selected arm argument/result types, Arm Pack, Site key and Arm key.
- \`AttributeInvocationObject\` is the shared VM-owned frame for implementation, provider and dynamic mediation.
- \`resume_attribute_implementation\` implements repeatable continuation and replacement checks.
- \`forward_attribute_declaration\` performs a fresh target resolution and bilateral result checking, but currently activates the target with \`RuntimeConformanceEnvironmentId::EMPTY\`.
- \`RuntimeCallEnvironmentRecipe\` already carries exact callee identity, type bindings and ordered \`RuntimeConformanceSlotRecipe\` values.
- \`VM::materialize_single_conformance_slot_against\` already materializes selected, forwarded and derived-conditional evidence against explicit caller type/conformance environments and a dispatch-world capture.
- \`TryInvokeExact\` currently calls \`call_method\` after selection, dropping the per-orientation \`ExecutableSendSite\` and \`SelectedSend\` evidence needed by dynamic mediation.
- \`class_decl.rs\` explicitly blocks dynamic mediation on rest callables and only includes instance-side members in the supported source-chain map.
- \`DeclarationTransaction::commit\` understands \`InterceptTarget::ClassWide\`, but \`DeclaredSurface::from_snapshot\` currently enumerates owner-local callables rather than a fully defined effective publication closure.
- dynamic hidden instance slots, inheritance-preserving offsets, typed \`DynamicLayoutSlot\` access, forwarding result boundaries and schema-14 caller surfaces are already implemented.

> Re-read the named live paths before editing. Adapt mechanical drift locally. Treat architectural drift as an escalation condition.

## 4. Required reads before implementation

\`\`\`text
AGENTS.md
docs/workflow/implementation-record-lifecycle-convention.md
docs/workflow/luna-patch-grade-plan-schema.md
docs/workflow/shared-consultation-escalation-protocol.md
docs/implementation/ATTR001-attributes/CHECKPOINT.md
docs/implementation/ATTR001-attributes/PROGRAM.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P4.2-handoff.md
docs/implementation/ATTR001-attributes/ATTR001.C1.P4.2-walkthrough.md

docs/spec/next/attributes/dynamic.md
docs/spec/next/attributes/layout.md
docs/spec/next/attributes/lifecycle.md
docs/spec/next/attributes/composition-and-materialization.md
docs/spec/arch/attributes/telos-attributes-completion-requirements.md
docs/spec/lang/dispatch/typed-dispatch.md
docs/spec/lang/dispatch/interception.md
docs/spec/lang/dispatch/authority.md

packages/universe/src/attribute.telos

telos-core/src/vm/attribute.rs
telos-core/src/vm/dispatch.rs
telos-core/src/vm/send.rs
telos-core/src/vm/interception.rs
telos-core/src/primitive/route_reflection.rs
telos-core/src/typing/environment.rs
telos-core/src/chunk.rs
telos-core/src/compiler/lib/class_decl.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/compiler/attribute_plan.rs
telos-core/src/compiler/attribute_elaboration.rs
telos-core/src/modules/semantic_lowering.rs
telos-core/src/modules/compile.rs

telos-core/tests/core/compiler/attribute_staging.rs
telos-core/tests/core/language/traits.rs
\`\`\`

Read exact test-module wiring before creating new test modules. Prefer extending an existing attribute/runtime integration module if one already owns these cases.

## 5. Normative authority

| Authority | P3 dependency |
|---|---|
| \`dynamic.md\` | select ordinary arm once; dynamic cursor; fresh forward; actual caller surface \`S\`; no late installation |
| \`layout.md\` | dynamic hidden state is application-owned and nominal-host checked |
| \`lifecycle.md\` | publication is atomic and frozen before runtime use |
| typed dispatch spec | generic-before-arm, exact selected arm, route authority and caller surface |
| interception spec | accepted Site/Arm evidence, result boundaries, no untyped Message rediscovery |
| \`attribute.telos\` | public \`DeclarationInvocation<R,S,Site,Arm>\` and \`DeclarationIntercept<R>\` contracts |
| checkpoint approvals | one VM invocation kernel; schema 14/ABI 7; explicit target result + initiating result checks |

Current implementation is evidence, not normative authority. P3 may change the unsupported guards, bilateral entry plumbing and call-environment projection while preserving the above semantics.

Future work not owned here includes physical \`StorageRepresentation\`, provenance reflection and artifact persistence.

## 6. Takeover state

| Concept | Current symbol/path | Owner | Invariant |
|---|---|---|---|
| frozen chain | \`MethodAttributeChain\` / \`method/object.rs\` | compiler/runtime method metadata | exact source callable owns one frozen chain |
| runtime chain activation | \`ensure_method_attribute_chain_ready\` / \`vm/attribute.rs\` | VM | static descriptors materialize once and root safely |
| invocation frame | \`AttributeInvocationObject\` | VM | opaque capability; exact call + next cursor |
| dynamic evidence | \`AttributeDynamicCallEvidence\` | VM | actual surface/Site/Arm/fixed G retained |
| fresh forward resolution | \`resolve_interception_target\` | typed interception/dispatch | ordinary lookup + G-before-arm + checked selected arm |
| canonical call environment | \`RuntimeCallEnvironmentRecipe\` | semantic specialization/lowering | exact callee + type bindings + evidence slots |
| evidence materialization | \`materialize_single_conformance_slot_against\` | VM typing/dispatch | recipe consumes caller env/world, no proof search |
| selected-send entry | \`call_selected_method_at_site\` + \`SelectedSend\` | VM send kernel | selected binding/world preserved into activation |
| bilateral world | \`ensure_bilateral_dispatch_world\` | VM dispatch world | one frozen world per bilateral source activation |
| caller-site evidence | \`ExecutableSendSite\` | compiler/chunk | Proven/Checked boundary + optional caller surface |
| hidden slot identity | \`(AttributeApplicationId,key)\` in \`ClassLayout\` | compiler layout | no source selector/offset authority leakage |
| class-wide plan effect | \`InterceptTarget::ClassWide\` | attribute transaction | expands before publication, never late mutation |

## 7. Architecture

### 7.1 Dynamic call path after P3

\`\`\`text
typed source send
    ↓
compiler-published send-site evidence
    ↓
ordinary lookup / route G / arm admission
    ↓
exact selected MethodObject + SelectedSend(binding,world)
    ↓
method.attribute_chain?
    ├─ no  → ordinary method activation
    └─ yes → VM creates AttributeImplementationCall
               - receiver
               - selector
               - type environment
               - conformance environment
               - actual caller surface S
               - Site/Arm keys and Arm Pack
               - frozen mediators/provider
             ↓
             outer dynamic mediator
             ↓ proceed()
             next dynamic mediator
             ↓
             implementation transforms
             ↓
             provider/source body
\`\`\`

No stage repeats route selection for \`proceed()\`.

### 7.2 Fresh forwarding evidence flow

\`\`\`text
DeclarationInvocation.forward(target)
    ↓
validate target : initiating S
    ↓
reuse initiating fixed G
    ↓
ordinary target lookup + route selection
    ↓
ResolvedTarget {
  arm,
  binding,
  world,
  instantiated type environment
}
    ↓
obtain compiler-certified RuntimeCallEnvironmentRecipe
for the exact selected target specialization
    ↓
materialize:
  target type environment
  target conformance environment
against retained caller evidence/world
    ↓
call_selected_method_at_site(
  target,
  selected arm,
  target envs,
  Proven{caller_surface=S},
  SelectedSend{binding,world}
)
    ↓
check target Arm result
    ↓
check initiating Arm result
\`\`\`

The call-environment recipe must name the exact target callable. \`RuntimeCallEnvironmentRecipe.callable\` remains the mismatch guard.

### 7.3 Bilateral path

\`\`\`text
BilateralPreferReflected
    ↓ begins frozen bilateral DispatchWorld
orientation A TryInvokeExact @ IP-a
    ↓ load orientation A ExecutableSendSite
    ↓ binding/arm probe
    ↓ selected-send attribute-aware call
    ↓ unsupported? -> decline within same world
orientation B TryInvokeExact @ IP-b
    ↓ load orientation B ExecutableSendSite
    ↓ binding/arm probe
    ↓ selected-send attribute-aware call
\`\`\`

The two IPs may carry different caller surfaces. The side table, not the bytecode operand, owns that distinction.

### 7.4 Rest lane path

For a rest declaration, retain both:

- the physical \`InvocationLayout\` / labels needed to activate the declaration; and
- the logical selected \`Arm::Arguments\` Pack used by \`arguments\`, \`proceed(with:)\` and \`forward(to:with:)\`.

Replacement Pack validation must occur before re-materializing the declaration-local rest captures. Use existing rest-pack capture helpers. Never treat a symbolic/open rest lane as \`None => unchecked\`.

### 7.5 Class-wide closure

The semantic owner must publish a deterministic ordered set:

\`\`\`text
ClassWideMediationClosure<R> =
  effective interceptable callable identities
  in the declaration's frozen publication snapshot
\`\`\`

Ordering must be canonical and stable. Attribute transaction composition then applies the class-wide mediator to those exact identities. Compiler lowering consumes the closure; it does not recalculate inheritance or external impl membership.

## 8. Ownership boundaries

### Owns

- forwarded target call-environment construction/materialization;
- bilateral send-site evidence projection and entry;
- dynamic rest call-shape preservation;
- stateless class-side mediation;
- class-wide effective publication closure;
- dynamic-chain guard retirement;
- focused runtime acceptance and checkpoint records.

### Does not own

- physical storage representation;
- metaclass-local dynamic hidden storage;
- public reflection provenance;
- semantic/executable artifact persistence;
- new bytecode ABI;
- late attribute installation;
- runtime conformance proof search.

### Source-of-truth table

| Fact | Canonical owner | Consumers | Forbidden duplicate |
|---|---|---|---|
| selected caller surface | semantic send-site product | compiler/chunk/VM | infer from receiver class at runtime |
| selected binding/world | dispatch world | VM attribute entry | second lookup during proceed |
| target call requirements | semantic call specialization / call-environment recipe | lowering/VM | positional copy from initiating env |
| fixed route generics | ordinary route selection | dynamic invocation/forward | per-mediator reinference |
| rest logical argument Pack | selected Arm contract | invocation APIs | fixed-array approximation |
| class-wide member set | semantic publication closure | attribute plan/compiler | local AST member scan |
| hidden slot physical offset | \`ClassLayout\` | VM slot resolver | attribute value or reflection descriptor |

## 9. Global invariants

- **INV-01 — SELECT-ONCE.** Ordinary dispatch selects the initiating arm once before declaration mediation.
- **INV-02 — CURSOR.** \`proceed()\` resumes from the invocation's stored next cursor and never redispatches or re-enters the current/outer mediator.
- **INV-03 — REPEATABLE.** The same invocation may call \`proceed()\` zero, one or many times.
- **INV-04 — FORWARD-FRESH.** \`forward(to:)\` is the only declaration-invocation operation that starts a fresh ordinary send.
- **INV-05 — G-PRESERVED.** Forwarding keeps the initiating already-fixed generic arguments.
- **INV-06 — TARGET-EVIDENCE.** The forwarded target receives a conformance environment certified for that target's own requirement layout.
- **INV-07 — NO-POSITIONAL-PROOF-COPY.** Equivalent reordered bounds cannot corrupt witness meaning.
- **INV-08 — DUAL-RESULT-BOUNDARY.** Forward results satisfy both the selected target result and the initiating Arm result.
- **INV-09 — SURFACE-POLYMORPHIC.** Mediation uses the actual caller surface for each call; installation never freezes one surface.
- **INV-10 — BILATERAL-ORIENTATION.** Each bilateral orientation retains its own caller surface and admitted binding while sharing one frozen bilateral world.
- **INV-11 — REST-PACK.** Rest mediation preserves complete Pack semantics, including positional/labeled remainder lanes.
- **INV-12 — CLASS-WIDE-FROZEN.** \`interceptAll\` operates on a deterministic pre-publication closure and never subscribes later.
- **INV-13 — STATE-AUTHORITY.** Dynamic hidden state is accessible only through the issuing application and a receiver proven in the declaring instance hierarchy.
- **INV-14 — CLASS-SIDE-NO-FABRICATION.** Stateless class-side mediation works; no instance slot is repurposed as class-side storage.
- **INV-15 — ABI-STABLE.** P3 leaves executable schema 14 and portable bytecode ABI 7 unchanged.
- **INV-16 — FAST-UNDECORATED.** Undecorated sends do not scan retained attributes or dynamic-plan catalogs.

## 10. Non-goals

- Implement \`StorageRepresentation<T>\` / \`StorageCell<P>\`.
- Add public attribute provenance reflection.
- Persist chains/slots/registrations in artifacts.
- Add late decoration/reopen semantics.
- Add a second dispatch/interception kernel.
- Optimize invocation allocation/escape behavior beyond removing accidental scans.
- Support class-side dynamic hidden storage through an unratified metatype API.

## 11. Expected impact map

### Expected source areas

- \`telos-core/src/modules/semantic_lowering.rs\` — per-send/per-target executable evidence and class-wide closure projection.
- \`telos-core/src/modules/compile.rs\` — runtime call-environment recipe publication where a runtime-selected target needs canonical evidence.
- \`telos-core/src/compiler/lib/expr.rs\` — bilateral orientation site registration if not already emitted.
- \`telos-core/src/compiler/lib/class_decl.rs\` — supported-shape guards and class-side chain installation.
- \`telos-core/src/compiler/attribute_plan.rs\` — consume class-wide closure rather than owner-local-only enumeration.
- \`telos-core/src/vm/attribute.rs\` — forwarded target environment and rest/class-side mediation.
- \`telos-core/src/vm/dispatch.rs\` — \`TryInvokeExact\` attribute-aware selected entry.
- \`telos-core/src/vm/send.rs\` — existing selected-send helpers may receive a small reusable environment helper.
- \`telos-core/src/chunk.rs\` — side-table plumbing only; no ABI change.
- focused \`telos-core/tests/core/**\` attribute/dispatch tests.

### Expected documentation/state

- \`docs/implementation/ATTR001-attributes/CHECKPOINT.md\`
- \`ATTR001.C1.P3-walkthrough.md\`
- \`ATTR001.C1.P3-handoff.md\`

### Unexpected-touch rule

Touch adjacent typed-dispatch helpers when mechanically necessary. STOP AND CONSULT before changing semantic identity, artifact schemas, public Universe types, generic proof ownership, or physical storage architecture.

## 12. Implementer decision authority

### 12.1 FIXED

The implementer must not change:

- ordinary-dispatch-before-mediation architecture;
- \`proceed\` vs \`forward\` semantics;
- exact \`CallableId\` / \`AttributeApplicationId\` ownership;
- compiler-certified call-environment recipes as conformance authority;
- schema 14 / bytecode ABI 7;
- dynamic tier outer to implementation tier;
- application-scoped hidden slots;
- class-wide pre-publication freeze.

### 12.2 MECHANICALLY FLEXIBLE

The implementer may adapt:

- private recipe lookup helper names;
- whether a target recipe is cached on method runtime metadata or resolved through an indexed compiler product;
- side-table key structs so long as IP/orientation identity is preserved;
- rest argument helper decomposition;
- test module placement;
- diagnostic wording inside an existing diagnostic code/family.

### 12.3 VERIFY-FIRST

| Assumption | Where to verify | If false |
|---|---|---|
| exact selected target can be mapped to a canonical \`RuntimeCallEnvironmentRecipe\` without runtime proof search | semantic lowering / method semantics / compile call-environment projection | adapt existing recipe owner; STOP if a new semantic authority is required |
| bilateral source lowering has distinct IPs/sites for each orientation | \`compiler/lib/expr.rs\`, chunk send-site rows | use existing site identity; STOP if bytecode must change |
| rest methods can re-enter through existing \`activate_rest_method_*_at_site\` | \`vm/dispatch.rs\` | adapt mechanically; STOP if a second rest ABI is required |
| class-side method objects can own \`MethodAttributeChain\` exactly like instance methods | \`class_decl.rs\`, MethodObject install path | wire it; STOP if class-side identity differs materially |
| semantic snapshot/dispatch has enough information to enumerate effective class publication closure | semantic surface/dispatch/class-instantiation products | project it there; STOP if closure requires live runtime world mutation |
| current spec does not require class-side \`DynamicLayoutSlot\` state | \`dynamic.md\`, \`layout.md\`, \`attribute.telos\` | if required, STOP AND CONSULT |

## 13. Global STOP / CONSULT triggers

Stop editing and prepare a consultation packet if:

1. target conformance evidence cannot be expressed through existing semantic call-environment recipes;
2. a runtime proof search or trait lookup would be required;
3. witness meaning would need positional copying/reindexing without semantic certification;
4. \`TryInvokeExact\` requires a bytecode ABI/schema change rather than side-table data;
5. class-wide closure cannot be defined from a frozen semantic publication product;
6. supporting class-side mediation requires a new public metaclass storage model;
7. \`proceed()\` would need to redispatch;
8. rest support requires erasing/opening Pack semantics differently from ordinary Telos rest activation;
9. a public \`DeclarationInvocation\` signature must change;
10. the same nontrivial semantic failure survives one serious correction;
11. two plausible fixes have materially different identity/evidence/lifetime semantics;
12. an invariant above must be weakened to make a test pass.

A triggered consultation cannot be self-waived.

## 14. Debugging budget

### Mechanical failures

Up to three coherent correction cycles while evidence shows progress:

\`\`\`text
inspect
→ identify concrete mechanical cause
→ one coherent correction
→ smallest discriminating command
\`\`\`

### Semantic failures

Before changing code record:

\`\`\`text
Observed:
Hypothesis:
Evidence:
Prediction:
Discriminating test:
\`\`\`

Allow one serious correction for the same underlying semantic failure. If it persists, STOP AND CONSULT.

### Architectural failures

Zero speculative architecture fixes.

Never rerun an unchanged failing command unless relevant code/evidence changed.

## 15. Testing surface analysis

| Coverage ID | Dimension | Invariant(s) | Required case |
|---|---|---|---|
| CV-01 | constrained forward | INV-05/06/07 | override uses two trait requirements reordered from initiating declaration |
| CV-02 | nested constrained forward | INV-01/06/08 | forwarded target itself has dynamic/implementation chain |
| CV-03 | forward result | INV-08 | target result accepted by target but rejected by initiating boundary |
| CV-04 | bilateral lhs | INV-09/10 | preferred lhs candidate enters dynamic mediator with lhs orientation surface |
| CV-05 | bilateral reflected | INV-09/10 | reflected rhs candidate enters mediator with rhs orientation surface |
| CV-06 | bilateral decline | INV-10 | first mediated candidate calls \`unsupported()\`; second orientation executes |
| CV-07 | generic bilateral | INV-05/06/10 | constrained generic bilateral arm keeps evidence |
| CV-08 | rest positional | INV-11 | dynamic mediator observes/replaces positional remainder |
| CV-09 | rest labeled | INV-11 | dynamic mediator observes/replaces labeled remainder |
| CV-10 | rest split/complete | INV-11 | combined lanes preserve labels/order |
| CV-11 | repeated rest proceed | INV-02/03/11 | same cursor proceeds twice with original/replacement Pack |
| CV-12 | class-side | INV-14 | stateless class method mediation executes |
| CV-13 | class-side state negative | INV-14 | class-side \`layout\` request is rejected before runtime |
| CV-14 | class-wide inherited | INV-12 | inherited effective callable in frozen closure is mediated |
| CV-15 | class-wide override | INV-12 | effective override identity is mediated exactly once |
| CV-16 | class-wide no-late | INV-12 | later/unrelated publication does not mutate frozen closure |
| CV-17 | two surfaces | INV-09 | same declaration called through two legal surfaces exposes actual \`S\` each time |
| CV-18 | hidden state inheritance | INV-13 | subclass receiver resolves inherited application slot |
| CV-19 | fast undecorated | INV-16 | ordinary method without chain follows ordinary selected-send path with no attribute scan |
| CV-20 | ABI stability | INV-15 | schema remains 14 and portable bytecode ABI remains 7 |

## 16. Verification execution budget

### Modes

**BUILD MODE:** exact regression or \`cargo check -p telos-core\` only when a cross-file signature change needs compilation feedback.

**STABILIZE MODE:** focused attribute/dispatch tests after a coherent task.

**CERTIFY MODE:** P3 does not own workspace/release certification. Its final gate may run the owning \`telos-core\` attribute/dispatch subset, not the entire workspace.

### Verification ladder

\`\`\`text
T0 — one new exact regression
T1 — related attribute/dispatch tests
T2 — telos-core owning integration module/filter
T3 — adjacent traits/generic-conformance integration
T4 — telos-core crate only if final P3 evidence requires it
T5 — deferred to P7 certification
\`\`\`

### Explicitly deferred during BUILD

\`\`\`text
cargo test --workspace
cargo clippy --workspace --all-targets
full Universe corpus
artifact determinism suite
reflection suites
storage-representation tests
\`\`\`

## 17. Baseline / unrelated failure policy

Classify failures:

\`\`\`text
A — definitely caused by P3
B — probably caused by P3
C — unclear
D — clearly baseline/unrelated
\`\`\`

A/B are active responsibility. C gets one bounded classification pass. D is recorded and deferred. The checkpoint currently records an earlier broad Universe run with nine unclassified failures; do not absorb those into P3 unless a focused P3 gate reproduces one causally.

# 18. Tasks

## T1 — Pin the dynamic runtime baseline and create discriminating regressions

### Purpose

Make the two known soundness gaps executable before changing production behavior.

### Preconditions

- branch still descends from the pinned revision;
- no later commit already closes the gaps.

### Consumes

- checkpoint resume notes;
- current \`forward_attribute_declaration\`;
- current \`TryInvokeExact\`.

### Produces

Focused tests for CV-01 through CV-07, initially failing for the intended reason.

### Files and symbols

**Read:** \`vm/attribute.rs\`, \`vm/dispatch.rs\`, \`vm/send.rs\`, \`typing/environment.rs\`, existing attribute tests.

**Modify/Create:** existing attribute integration test module or a narrowly named sibling module following current test wiring.

### Required implementation shape

Create at least:

1. a forwarded override whose requirement order differs from the initiating declaration and whose body invokes both requirements;
2. a bilateral operator fixture with dynamic mediation on each orientation and a first-orientation \`unsupported()\` decline case.

Tests must assert behavior, not only absence of runtime error.

### Forbidden approaches

- no production fix in T1;
- no test that passes because constrained body never uses its witnesses;
- no mock environment bypassing ordinary source compilation.

### Tests to run now

Run each new exact filter individually. Record the expected failure mechanism.

### Acceptance

Both gaps are reproduced with a narrow, causal failure.

### Local STOP / CONSULT triggers

If either reproducer already passes, inspect live code and update the plan mechanically; do not invent a new bug.

### Checkpoint update

Record P3 ACTIVE and exact repro results.

---

## T2 — Materialize forwarded target call environments

### Purpose

Replace the empty forwarded conformance environment with target-correct compiler-certified evidence.

### Preconditions

- CV-01 reproduces the empty/misaligned target evidence problem.

### Consumes

- \`ResolvedTarget.arm/binding/world/instantiated.environment\`;
- \`RuntimeCallEnvironmentRecipe\`;
- \`RuntimeConformanceSlotRecipe\`;
- \`materialize_single_conformance_slot_against\`.

### Produces

An internal helper that obtains/materializes the exact selected target's call environment under fixed G and caller evidence, returning:

\`\`\`rust
(type_environment, conformance_environment)
\`\`\`

for activation.

### Files and symbols

**Modify likely:** \`modules/semantic_lowering.rs\`, \`modules/compile.rs\`, \`typing/environment.rs\` only if a small reusable recipe key is needed, \`vm/dispatch.rs\`, \`vm/attribute.rs\`.

### Required implementation shape

Prefer reuse of \`RuntimeCallEnvironmentRecipe\` exactly:

\`\`\`text
semantic selected-call evidence
    → recipe.callable == exact target callable
    → recipe.bindings instantiated under fixed G
    → recipe.conformance_slots materialized against initiating caller env/world
    → intern target RuntimeTypeEnvironment
    → intern target RuntimeConformanceEnvironment
\`\`\`

If the runtime-selected target needs a lookup table, key it by canonical callable identity and specialization facts already represented by the recipe. Do not key by selector text.

\`forward_attribute_declaration\` must pass the materialized target environments to both chained and unchained target activation.

### Forbidden approaches

- \`RuntimeConformanceEnvironmentId::EMPTY\` for a target with requirements;
- copying initiating slot \`i\` to target slot \`i\`;
- runtime trait search;
- selector/name-based requirement matching;
- rebuilding semantic generic evidence in the VM.

### Test changes required

CV-01, CV-02, CV-03.

### Tests to run now

\`\`\`sh
cargo test -p telos-core --test core <constrained_forward_reordered_bounds_test> -- --nocapture
cargo test -p telos-core --test core <nested_constrained_forward_test> -- --nocapture
\`\`\`

Run \`cargo check -p telos-core\` only if signature propagation makes the focused test compile path insufficient.

### Acceptance

Reordered-bound forwarding invokes both target requirements correctly and retains dual result boundaries.

### Local STOP / CONSULT triggers

If no canonical recipe can be associated with a runtime-selected target without new proof authority, stop.

### Checkpoint update

Record the target-environment interface as a durable invariant.

---

## T3 — Carry bilateral orientation evidence into selected method activation

### Purpose

Make bilateral candidate entry equivalent in evidence quality to ordinary selected sends.

### Preconditions

- T2 target environment path is stable.

### Consumes

- existing bilateral world lease;
- \`ExecutableSendSite\`;
- \`SelectedSend\`;
- semantic bilateral plan/orientation lowering.

### Produces

Per-orientation send-site evidence and \`TryInvokeExact\` entry through \`call_selected_method_at_site\`.

### Files and symbols

**Modify likely:** \`compiler/lib/expr.rs\`, \`modules/semantic_lowering.rs\`, \`chunk.rs\` side-table plumbing, \`vm/dispatch.rs\`.

### Required implementation shape

Each \`TryInvokeExact\` IP retrieves its own executable site row. After candidate selection call:

\`\`\`rust
call_selected_method_at_site(
    &receiver,
    method,
    arity,
    selector,
    layout,
    span,
    authority,
    type_environment,
    conformance_environment,
    send_site,
    Some(SelectedSend {
        binding: &binding,
        world: Some(&dispatch_world),
    }),
)
\`\`\`

Use the existing candidate-decline boundary and bilateral probe control unchanged. If a selected source candidate enters a frame, the probe still belongs to that activation. If it declines natively or via lexical \`unsupported()\`, restore stack/control exactly as today.

### Forbidden approaches

- plain \`call_method\` for an attribute-capable bilateral selected source method;
- recomputing caller surface from receiver class;
- a shared site row for both orientations;
- changing \`TryInvokeExact\` opcode operands.

### Tests to run now

CV-04 through CV-07 exact filters.

### Acceptance

Both orientations can enter dynamic mediation with correct \`S\`, selected binding and generic evidence; decline still falls through.

### Checkpoint update

Record schema/ABI unchanged and orientation evidence path.

---

## T4 — Enable dynamic rest declaration mediation

### Purpose

Remove the dynamic-rest guard by preserving Arm Pack and ordinary rest activation semantics.

### Preconditions

- fixed-shape dynamic evidence path is green;
- ordinary implementation-tier rest chains remain green.

### Consumes

- selected Arm Pack in \`AttributeDynamicCallEvidence.arm_pack\`;
- \`InvocationLayout\`;
- existing rest capture/materialization helpers;
- \`activate_rest_method_as_with_environment_at_site\`.

### Produces

Dynamic mediation for positional, labeled, split and complete rest forms.

### Files and symbols

**Modify likely:** \`vm/attribute.rs\`, \`vm/dispatch.rs\`, \`compiler/lib/class_decl.rs\`.

### Required implementation shape

Retain an invocation layout/shape descriptor sufficient to:

1. expose the evaluated call as the selected Arm Pack;
2. validate a replacement Pack;
3. unpack replacement values in selector order;
4. reconstruct declaration-local rest capture objects before entering the body;
5. preserve labels and fixed/rest boundaries across repeated \`proceed\` and \`forward\`.

The \`argument_types: Option<RuntimeTypeRef>\` vector remains useful for fixed lanes but is not the authority for open lanes.

### Forbidden approaches

- treating rest Pack as one raw positional argument unless the underlying rest activation explicitly expects that representation;
- skipping runtime Pack membership for remainder lanes;
- flattening away labels;
- removing the guard before all four rest modes supported by the language are classified.

### Tests to run now

CV-08 through CV-11.

### Acceptance

Dynamic rest calls, replacement proceeds and forwards behave identically to ordinary rest activation apart from mediation.

### Checkpoint update

Record guard subset retired.

---

## T5 — Install stateless class-side declaration chains

### Purpose

Allow existing class-side callable declarations to own and execute attribute chains.

### Preconditions

- instance chain architecture stable;
- current target-view semantics for class-side callables verified.

### Consumes

- existing class-side MethodObject installation;
- exact \`CallableId.side\`;
- existing \`MethodAttributeChain\`.

### Produces

Class-side transform/dynamic chains where legal, plus a compile-time negative for class-side dynamic hidden-state lookup if currently admitted.

### Files and symbols

**Modify likely:** \`compiler/lib/class_decl.rs\`, target/context legality in semantic attribute staging if required, focused tests.

### Required implementation shape

Attach the frozen chain to the exact class-side \`MethodObject\` exactly as for instance-side methods. The runtime receiver is the class object and ordinary class-side dispatch remains authoritative.

Do not route \`DynamicLayoutSlot<R,T>\` through \`ClassObject.static_slots\` under the existing API. Reject that staged effect before publication.

### Tests to run now

CV-12 and CV-13.

### Acceptance

Stateless class-side mediation executes; stateful class-side misuse fails before runtime; no instance slot is touched.

### Local STOP / CONSULT triggers

Accepted spec requires class-side hidden state or existing public API already defines a metatype storage host.

### Checkpoint update

Record exact supported class-side scope.

---

## T6 — Freeze class-wide inheritance/publication closure

### Purpose

Make \`interceptAll\` range over the effective publication closure rather than owner-local callables only.

### Preconditions

- semantic publication products can enumerate effective callable identities deterministically.

### Consumes

- declaration hierarchy;
- canonical callable signatures/definitions;
- accepted dispatch surfaces and already-admitted inherent/external contributions in the snapshot.

### Produces

A semantic \`ClassWideMediationClosure\`-equivalent product consumed by attribute planning.

### Files and symbols

**Modify likely:** semantic attribute staging/analysis product, \`compiler/attribute_plan.rs\`, \`modules/semantic_lowering.rs\`.

### Required implementation shape

The semantic layer publishes an ordered set of exact \`CallableId\` values. Rules:

- include effective inherited interceptable declarations in the frozen publication snapshot;
- use the overriding/effective identity once where override semantics replace an inherited entry;
- retain distinct typed route arms when they are distinct source declarations;
- exclude abstract/unavailable/non-interceptable products;
- include external/inherent contributions only when they are already part of the declaration's accepted publication snapshot;
- never subscribe to future publications.

\`DeclarationTransaction::commit\` applies class-wide mediators to this set and then composes per-callable dynamic mediators by application order.

### Forbidden approaches

- walking only \`class_def.members\`;
- runtime enumeration at first call;
- mutating existing chains when another module later publishes;
- selector-text deduplication that collapses distinct route arms.

### Tests to run now

CV-14 through CV-16 plus an exact multi-arm case.

### Acceptance

Inherited/overridden effective declarations receive exactly the frozen class-wide mediation intended at publication.

### Local STOP / CONSULT triggers

If external impl visibility is world-relative in a way the semantic snapshot cannot freeze, consult before choosing a closure rule.

### Checkpoint update

Record closure rule and product owner.

---

## T7 — Retire dynamic guards and stabilize Milestone C

### Purpose

Remove only the guards made obsolete by T2–T6 and prove the complete dynamic matrix.

### Preconditions

- all focused tasks pass.

### Consumes

- supported-shape map;
- P3 regressions;
- existing P4 focused tests.

### Produces

A truthful Milestone C completion state, P3 walkthrough and handoff.

### Files and symbols

**Modify:** \`compiler/lib/class_decl.rs\` blockers, checkpoint, walkthrough, handoff.

### Required implementation shape

Delete dynamic-rest/class-side rejection branches only where the tested runtime path is complete. Preserve representation and artifact barriers.

Review every remaining \`AttributeChainLoweringUnimplemented\` call site and classify it:

\`\`\`text
removed — supported by P3
retained — non-P3 shape with named future owner
unexpected — investigate/consult
\`\`\`

### Tests to run now

Run the focused P3 matrix and directly affected pre-existing attribute tests. Do not automatically run workspace tests.

### Acceptance

All P3 coverage IDs pass; Milestone C checklist is true for source execution; no representation/artifact barrier was weakened.

### Checkpoint update

Mark P3 IMPLEMENTED / FOCUSED_TESTED only if the named gates pass.

## 19. Verification gates

### G1 — Forwarded evidence gate

Run CV-01..CV-03.

Expected: reordered target requirements execute correctly; nested target chain receives target evidence; dual result boundary rejects incompatible return.

### G2 — Bilateral evidence gate

Run CV-04..CV-07.

Expected: both orientations expose correct surface/binding, generic evidence works, and decline falls through.

### G3 — Dynamic shape gate

Run CV-08..CV-13.

Expected: rest modes and stateless class-side mediation work; class-side state misuse is compile-time rejected.

### G4 — Class-wide closure gate

Run CV-14..CV-18.

Expected: inherited/override closure is deterministic, frozen and application-state-safe.

### G5 — P3 integration gate

Run the focused existing attribute implementation/dynamic tests plus the new P3 tests and \`cargo check -p telos-core\`.

Do not broaden after PASS.

## 20. Final focused acceptance

| Coverage | Required evidence |
|---|---|
| CV-01..03 | forward evidence/result tests PASS |
| CV-04..07 | bilateral tests PASS |
| CV-08..11 | rest tests PASS |
| CV-12..13 | class-side positive/negative PASS |
| CV-14..16 | class-wide closure PASS |
| CV-17..18 | surface + hidden-state inheritance PASS |
| CV-19 | code-path inspection/test proves no runtime attribute scan on undecorated call |
| CV-20 | constants/schema assertions unchanged |

P3 does not require workspace certification.

## 21. Performance/resource evidence

No benchmark suite is required. The structural performance proof is:

- ordinary undecorated \`MethodObject.attribute_chain == None\` follows the normal call path;
- no new scan of \`Method.attributes\`, attribute plans or class-wide catalogs occurs per call;
- bilateral site lookup remains O(1) side-table access.

If implementation introduces a per-send map keyed by selector/application, STOP AND CONSULT.

## 22. Checkpoint bookkeeping

### At plan start

- add P3 to plans ledger;
- record live starting SHA and repros.

### During plan

Update for:

- target call-environment interface;
- bilateral side-table architecture;
- rest guard retirement;
- class-wide closure rule;
- consultations/deferred failures.

### At completion

Record completion/verification, remaining barriers (P5/P7), exact commits, and next action P5.

## 23. Walkthrough deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md
\`\`\`

Include final runtime architecture, evidence path, guards removed/retained, tests run, deferred tests and residual risks.

## 24. Handoff deliverable

Create:

\`\`\`text
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md
\`\`\`

Handoff must tell P5 that dynamic/runtime invocation semantics are frozen and must not be redesigned while adding representation.

## 25. Completion truth table

Do not conflate:

\`\`\`text
P3 source written
P3 focused regressions green
Milestone C source-runtime complete
P5 representation complete
P7 artifacts complete
ATTR001 release certified
\`\`\`

Only the first three are P3-owned.

## 26. Plan self-review

Before execution, verify:

- every evidence fact has one canonical owner;
- no target proof layout is reconstructed by slot position;
- bilateral caller surfaces are orientation-specific;
- no bytecode/schema bump is planned;
- rest Pack semantics remain authoritative;
- class-side storage is not fabricated;
- class-wide closure is semantic/publication-owned;
- unsupported guards remain until acceptance;
- testing is focused and bounded;
- P5/P7 boundaries remain intact.
