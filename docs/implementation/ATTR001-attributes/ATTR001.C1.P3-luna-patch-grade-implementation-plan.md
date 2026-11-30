---
id: ATTR001.C1.P3
category: LANG
program: ATTR001
checkpoint: ATTR001.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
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
prepared_against_revision: e3dcdd9675f0d13623fff929f5476e14edcde100
code_baseline_revision: e3dcdd9675f0d13623fff929f5476e14edcde100
title: "Dynamic Attribute Runtime Closure — Luna Patch-Grade Implementation Plan"
---

# ATTR001.C1.P3 — Dynamic Attribute Runtime Closure
## Luna Patch-Grade Implementation Plan

## 0. Executor contract

This plan closes the remaining runtime-correctness and supported-shape gaps in declaration-owned dynamic attribute mediation.

The architecture is already decided:

```text
ordinary typed dispatch
    ↓
select one exact declaration / Site / Arm
    ↓
frozen declaration-owned dynamic mediator chain
    ↓
frozen implementation transform chain
    ↓
provider / declared body
```

`DeclarationInvocation.proceed()` resumes the already selected declaration's frozen chain from its stored continuation cursor.

`DeclarationInvocation.forward(to:)` performs a fresh ordinary typed send.

The implementer may adapt private helper names, local decomposition, borrow/lifetime plumbing, cache layout, and equivalent internal APIs to the live branch, but must preserve the semantic boundaries and canonical authority described by this plan.

The implementer must:

- reuse Telos's canonical generic/conformance call-environment machinery rather than building attribute-specific proof search;
- preserve the existing `MethodAttributeChain` / `AttributeInvocationObject` runtime model;
- preserve the single ordinary dispatch kernel;
- preserve executable schema 14 and portable bytecode ABI 7;
- preserve actual per-call caller surface `S`;
- preserve fixed route generics across `forward`;
- preserve application-owned dynamic hidden-state authority;
- keep unsupported-shape guards until their complete source-to-runtime acceptance case passes;
- avoid broad test suites during iterative implementation;
- keep `docs/implementation/ATTR001-attributes/CHECKPOINT.md` truthful at durable gates;
- stop and consult if implementation requires changing semantic authority, stable identity, continuation semantics, publication-world semantics, public invocation signatures, or storage-host architecture.

Testing is evidence gathering. It is not a substitute for architectural reasoning.

---

## 0.1 Current repository grounding

```text
repository: telos-lang/telos
branch: feat-attributes
current implementation baseline: e3dcdd9675f0d13623fff929f5476e14edcde100
origin contains unrelated post-baseline testing-spec and CLI documentation changes;
they are not part of this P3 work unit.
```

The bilateral fixed-shape implementation and its source regression are already
present at the implementation baseline. The current work unit adds durable
mediated-decline and constrained-generic bilateral coverage. This plan remains
active because T2, T4, T5, and T6 are not closed.

Therefore:

- bilateral orientation lowering, selected-send activation, and metadata-pool
  relocation are established predecessor work;
- implementation should continue from the current `feat-attributes` head;
- if live source differs from the source facts below, verify whether the difference is mechanical or architectural before proceeding.

---

## 0.2 Architectural rulings

### P3-R1 — forwarded target evidence uses canonical call-environment recipes

A fresh `DeclarationInvocation.forward(to:)` target must be activated with the exact runtime type and conformance environment required by the selected target callable.

The authority is:

```text
RuntimeCallEnvironmentRecipe
RuntimeConformanceSlotRecipe
```

The runtime must never copy witness slots from the initiating call by ordinal.

### P3-R2 — proof correspondence is semantic, never positional

Equivalent declarations may list semantically equivalent generic requirements in different orders.

Any caller-evidence reuse must be expressed by compiler-certified recipe relationships such as `Forwarded(slot)` or selected/derived proof recipes.

The VM consumes the recipe. It does not infer proof correspondence.

### P3-R3 — bilateral orientations retain separate send-site evidence

Each `TryInvokeExact` orientation is a distinct typed-call boundary.

Its caller surface and admitted binding must be projected into existing instruction-indexed executable send-site machinery.

A selected bilateral source method must enter through the same attribute-aware selected-send kernel as ordinary sends.

### P3-R4 — no executable ABI expansion

P3 must use schema-14 side tables.

Do not:

- add operands to `TryInvokeExact`;
- bump portable bytecode ABI 7;
- bump executable schema 14.

### P3-R5 — dynamic rest mediation is Pack-authoritative

For rest declarations, the selected `Arm::Arguments` Pack is the logical replacement/observation contract.

`InvocationLayout` remains the physical activation contract.

Open positional/labeled lanes must not be approximated by fixed argument-type arrays.

### P3-R6 — class-side mediation is supported without fabricating storage

Stateless class-side declaration mediation must execute.

`DynamicLayoutSlot<R,T>` is instance/nominal-host state authority and must not be silently reinterpreted as metaclass/static storage.

If class-side dynamic hidden state is currently admitted, reject it at staging/publication time under the current API.

If accepted specification requires class-side hidden state, stop and consult.

### P3-R7 — class-wide mediation freezes effective publication closure

`DynamicClassBehavior<R>.interceptAll` expands over the exact set of effective interceptable callable identities in the class's frozen semantic publication snapshot.

This may include inherited/already-admitted behavior.

It does not subscribe to later publications.

The semantic publication product is authoritative; the compiler must not infer the closure from local AST members only.

---

# 1. Goal

Complete dynamic attribute runtime mediation end to end by:

1. repairing forwarded target conformance evidence;
2. carrying bilateral orientation evidence into attribute-aware selected activation;
3. enabling dynamic rest declaration mediation;
4. enabling legal stateless class-side mediation;
5. freezing class-wide inherited/effective publication closure;
6. preserving actual caller surface and hidden-state authority;
7. retiring only the dynamic `AttributeChainLoweringUnimplemented` guards whose full runtime paths are proven;
8. establishing Milestone C source-runtime completion.

P3 is a runtime-evidence and supported-shape closure plan.

It is not a physical representation, public reflection, artifact persistence, or release-certification plan.

---

# 2. Completion boundary

P3 is complete when source execution satisfies all of the following:

1. one VM invocation kernel executes dynamic and implementation tiers;
2. repeated `proceed()` resumes the same stored next cursor without redispatch;
3. `forward(to:)` performs a fresh ordinary send;
4. forwarding preserves the initiating already-fixed route generics;
5. the forwarded target receives its own compiler-certified runtime call environment;
6. bilateral dispatch preserves the caller surface and selected binding of each orientation;
7. dynamic mediation supports exact, getter/setter/index, generic, rest, class-side, and class-wide cases allowed by the public API;
8. dynamic hidden state remains application-scoped and inheritance-safe;
9. class-wide mediation uses deterministic frozen publication closure;
10. undecorated calls retain the ordinary fast path;
11. schema 14 and bytecode ABI 7 remain unchanged;
12. unsupported guards are removed only after focused end-to-end evidence.

P3 does **not** claim:

```text
P5 physical representation complete
P7 reflection provenance complete
P7 semantic artifact closure complete
P7 executable artifact closure complete
workspace/release certification complete
ATTR001 complete
```

---

# 3. Required reads before implementation

Read the live versions before editing:

```text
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
docs/implementation-spec/architecture-history/attributes/telos-attributes-completion-requirements.md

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
```

Read existing test-module wiring before creating new test modules.

Prefer extending the current attribute/runtime integration test ownership when practical.

---

# 4. Normative authority

| Authority | P3 requirement |
|---|---|
| `dynamic.md` | select ordinary arm once; real caller surface `S`; repeatable cursor; fresh forwarding; no late installation |
| `layout.md` | dynamic hidden state is application-owned and nominal-host checked |
| `lifecycle.md` | publication is atomic and frozen before runtime |
| typed dispatch spec | fixed generics before arm selection; exact selected arm; caller-surface authority |
| interception spec | accepted Site/Arm evidence; result boundaries; no untyped rediscovery |
| `attribute.telos` | public `DeclarationInvocation<R,S,Site,Arm>` and `DeclarationIntercept<R>` contracts |
| checkpoint approvals | one VM kernel; schema 14/ABI 7; target + initiating result boundaries |

The current implementation is evidence, not normative authority.

P3 may change unsupported-shape guards, bilateral entry plumbing, executable side-table projection, and target environment materialization while preserving the semantics above.

---

# 5. Takeover state

The implementation already contains the core runtime machinery P3 must complete rather than replace.

| Concept | Existing owner | Required invariant |
|---|---|---|
| frozen declaration chain | `MethodAttributeChain` | exact callable owns one frozen chain |
| chain activation | VM attribute runtime | static descriptors materialize once and remain rooted |
| invocation frame | `AttributeInvocationObject` | opaque VM capability with exact call + next cursor |
| dynamic evidence | `AttributeDynamicCallEvidence` | actual `S`, Site/Arm, Arm Pack, fixed `G` retained |
| fresh target resolution | typed dispatch/interception | ordinary lookup with fixed `G` and checked selected Arm |
| call environment | `RuntimeCallEnvironmentRecipe` | exact callable + type bindings + conformance recipe |
| evidence materialization | runtime typing/dispatch | recipes consume caller env/world; no proof search |
| selected-send entry | `call_selected_method_at_site` + `SelectedSend` | selected binding/world preserved |
| bilateral world | dispatch runtime | one frozen world per bilateral source activation |
| caller-site evidence | `ExecutableSendSite` | Proven/Checked boundary + caller surface |
| hidden slot identity | `(AttributeApplicationId,key)` / class layout | no textual selector/offset authority |
| class-wide plan effect | `InterceptTarget::ClassWide` | expands before publication, never late |

Verified known gaps at the code baseline include:

- `forward_attribute_declaration` can activate a constrained target with `RuntimeConformanceEnvironmentId::EMPTY`;
- `TryInvokeExact` selects a candidate but enters through a path that drops the orientation's attribute-aware send-site evidence;
- dynamic mediation is explicitly guarded for rest callables;
- supported source-chain lowering is primarily instance-side;
- class-wide transaction support exists, but the effective inherited publication closure is not yet a formally owned semantic product.

---

# 6. Runtime architecture after P3

## 6.1 Ordinary dynamic call

```text
typed source send
    ↓
compiler-published send-site evidence
    ↓
ordinary route lookup / fixed G / Arm admission
    ↓
exact selected MethodObject
+ SelectedSend(binding, world)
    ↓
method.attribute_chain?
    ├─ no
    │    ↓
    │ ordinary activation
    │
    └─ yes
         ↓
       AttributeImplementationCall
         - receiver
         - selector
         - runtime type environment
         - runtime conformance environment
         - actual caller surface S
         - Site/Arm keys
         - selected Arm Pack
         - fixed route generics G
         - frozen mediators/transforms/provider
         ↓
       outer dynamic mediator
         ↓ proceed()
       next dynamic mediator
         ↓
       implementation transform(s)
         ↓
       provider/source body
```

`proceed()` never repeats route selection.

## 6.2 Fresh forwarding

```text
DeclarationInvocation.forward(target)
    ↓
validate target against initiating caller surface S
    ↓
reuse initiating fixed G
    ↓
ordinary fresh target lookup
    ↓
select exact target Arm/binding/world
    ↓
obtain exact RuntimeCallEnvironmentRecipe
for selected target specialization
    ↓
materialize target type environment
    ↓
materialize target conformance environment
against retained caller evidence/world
    ↓
call_selected_method_at_site(
    target,
    target environments,
    Proven{caller_surface = S},
    SelectedSend{binding, world}
)
    ↓
check target Arm result
    ↓
check initiating Arm result
```

The target recipe must identify the exact callable.

## 6.3 Bilateral dispatch

```text
BilateralPreferReflected
    ↓
freeze bilateral DispatchWorld
    ↓
TryInvokeExact @ IP-a
    ↓
load ExecutableSendSite(A)
    ↓
probe/select candidate A
    ↓
attribute-aware selected send
    ↓
success OR unsupported decline
    ↓
TryInvokeExact @ IP-b
    ↓
load ExecutableSendSite(B)
    ↓
probe/select candidate B
    ↓
attribute-aware selected send
```

The two instruction positions may carry different caller surfaces.

## 6.4 Dynamic rest

Two authorities are retained:

```text
logical:
    selected Arm::Arguments Pack

physical:
    InvocationLayout + ordinary rest capture/activation helpers
```

Replacement Pack membership must be checked before reconstructing declaration-local rest captures.

## 6.5 Class-wide mediation

Semantic publication must expose conceptually:

```text
ClassWideMediationClosure<R> =
    ordered effective interceptable CallableId values
    in R's frozen publication snapshot
```

The compiler consumes this product.

It does not recalculate inheritance from the local class AST and the runtime does not enumerate members on first call.

---

# 7. Ownership boundaries

## 7.1 P3 owns

- forwarded target call-environment materialization;
- bilateral per-orientation evidence projection;
- attribute-aware bilateral selected activation;
- dynamic rest Pack preservation;
- stateless class-side chain installation;
- class-side hidden-state legality under the current API;
- class-wide effective publication closure;
- dynamic guard retirement;
- focused Milestone C verification;
- checkpoint/walkthrough/handoff.

## 7.2 P3 does not own

- physical `StorageRepresentation<T>`;
- physical `StorageCell<P>`;
- new class/metaclass hidden storage;
- public attribute provenance reflection;
- semantic artifact persistence;
- executable artifact persistence;
- new bytecode ABI;
- new executable schema;
- late decoration/reopen semantics;
- runtime conformance proof search;
- whole-workspace certification.

---

# 8. Source-of-truth rules

| Fact | Canonical owner | Forbidden reconstruction |
|---|---|---|
| caller surface `S` | semantic send-site product | receiver concrete class |
| selected binding/world | typed dispatch world | route lookup during `proceed` |
| target call requirements | semantic call-environment recipe | positional caller witness copy |
| fixed route generics | ordinary initiating route selection | reinference inside mediator |
| logical rest arguments | selected Arm Pack | fixed-array approximation |
| class-wide effective members | semantic publication closure | local AST scan |
| hidden slot offset | class layout | public descriptor/textual key |
| attribute application identity | semantic `AttributeApplicationId` | source span/name reconstruction |

---

# 9. Global invariants

- **INV-01 — SELECT-ONCE.** Ordinary dispatch selects the initiating declaration/Arm once before mediation.
- **INV-02 — CURSOR.** `proceed()` resumes from the stored next cursor.
- **INV-03 — REPEATABLE.** One invocation may call `proceed()` zero, one, or many times.
- **INV-04 — FORWARD-FRESH.** `forward(to:)` is the explicit operation that starts a fresh send.
- **INV-05 — G-PRESERVED.** Forwarding preserves the initiating fixed route generics.
- **INV-06 — TARGET-EVIDENCE.** A forwarded target receives evidence certified for the target's own requirement layout.
- **INV-07 — NO-POSITIONAL-PROOF-COPY.** Witness meaning is never inferred from array position.
- **INV-08 — DUAL-RESULT-BOUNDARY.** Forward result satisfies both target and initiating Arm result contracts.
- **INV-09 — SURFACE-POLYMORPHIC.** Dynamic mediation sees actual caller surface `S` on every call.
- **INV-10 — BILATERAL-ORIENTATION.** Each bilateral orientation retains its own caller surface and admitted binding.
- **INV-11 — REST-PACK.** Open positional/labeled Pack semantics remain complete.
- **INV-12 — CLASS-WIDE-FROZEN.** `interceptAll` expands against a deterministic pre-publication closure.
- **INV-13 — STATE-AUTHORITY.** Hidden state is accessible only to the issuing application on an authorized receiver hierarchy.
- **INV-14 — CLASS-SIDE-NO-FABRICATION.** Class-side mediation does not reinterpret instance hidden slots.
- **INV-15 — ABI-STABLE.** Executable schema remains 14 and portable bytecode ABI remains 7.
- **INV-16 — FAST-UNDECORATED.** Undecorated calls do not scan retained attributes or dynamic-plan catalogs.

---

# 10. Non-goals

Do not use P3 to:

- implement P5 representation;
- add public provenance descriptors;
- persist chains/slots/registrations into artifacts;
- redesign `DeclarationInvocation`;
- add late runtime installation;
- add another interception kernel;
- optimize allocation/escape behavior unless required to remove accidental scans;
- add class-side hidden state under an unratified storage model;
- broaden generic/conformance authority.

---

# 11. Expected impact map

## Runtime

- `telos-core/src/vm/attribute.rs`
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/send.rs`
- `telos-core/src/vm/interception.rs`
- `telos-core/src/typing/environment.rs`

## Compiler / executable lowering

- `telos-core/src/compiler/lib/expr.rs`
- `telos-core/src/compiler/lib/class_decl.rs`
- `telos-core/src/compiler/attribute_plan.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/modules/compile.rs`
- `telos-core/src/chunk.rs`

## Tests

- existing `telos-core/tests/core/**` attribute/dispatch integration ownership;
- narrow sibling test module only if existing wiring cannot express the P3 cases cleanly.

## Documentation/state

- `docs/implementation/ATTR001-attributes/CHECKPOINT.md`
- `docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md`
- `docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md`

### Unexpected-touch rule

Adjacent typed-dispatch helpers may be touched when mechanically necessary.

Stop and consult before changing:

- semantic identity;
- public Universe invocation types;
- generic proof ownership;
- bytecode/executable schema;
- artifact schema;
- physical storage architecture.

---

# 12. Implementer decision authority

## 12.1 Fixed

The implementer must not change:

- ordinary-dispatch-before-mediation;
- `proceed` vs `forward` semantics;
- canonical `CallableId`;
- canonical `AttributeApplicationId`;
- compiler-certified call-environment recipes as conformance authority;
- actual per-call caller surface;
- dynamic tier outside implementation tier;
- application-scoped hidden slots;
- pre-publication class-wide freezing;
- schema 14 / ABI 7.

## 12.2 Mechanically flexible

The implementer may choose:

- private helper names;
- local module decomposition;
- whether target recipes are indexed through method runtime metadata or an executable semantic table;
- private cache shape;
- side-table key struct shape, provided instruction/orientation identity is retained;
- rest helper decomposition;
- test file placement;
- exact diagnostic wording within an existing diagnostic code/family.

## 12.3 Verify first

Before relying on each assumption, inspect live code.

| Assumption | Verify in | If false |
|---|---|---|
| selected target can map to a canonical call-environment recipe | semantic lowering / compile recipe publication | adapt existing owner; stop if new proof authority needed |
| bilateral orientations already have distinct instruction positions/sites | `compiler/lib/expr.rs`, chunk send-site rows | use current site identity; stop if opcode change needed |
| ordinary rest activation helper can be reused | VM dispatch/rest activation | adapt mechanically; stop if second rest ABI needed |
| class-side MethodObject can own the same chain | `class_decl.rs`, method installation | wire mechanically; stop if identity materially differs |
| semantic products can enumerate effective class publication | semantic class/surface/dispatch products | project there; stop if live mutation needed |
| public API does not define class-side dynamic hidden state | dynamic/layout specs + `attribute.telos` | stop if specification requires it |

---

# 13. Stop / consult triggers

Stop editing and prepare a consultation packet if:

1. target conformance evidence cannot be expressed with existing call-environment recipes;
2. runtime trait/conformance search would be required;
3. witness meaning requires uncertified positional copying;
4. `TryInvokeExact` would need bytecode/schema changes;
5. class-wide closure cannot be frozen from semantic publication state;
6. class-side support requires a new storage-host/metaclass model;
7. `proceed()` would need redispatch;
8. rest support requires a second rest-call ABI;
9. public `DeclarationInvocation` signatures would need changing;
10. one serious semantic correction fails to resolve the same underlying architectural issue;
11. two plausible fixes imply materially different evidence/identity/lifetime semantics;
12. any global invariant must be weakened to pass tests.

A triggered architectural consultation is not self-waivable.

---

# 14. Debugging budget

## Mechanical failure

Allow up to three coherent correction cycles while concrete evidence improves:

```text
inspect
→ identify mechanical cause
→ make one coherent correction
→ run smallest discriminating command
```

## Semantic failure

Before changing code, record:

```text
Observed:
Hypothesis:
Evidence:
Prediction:
Discriminating test:
```

Allow one serious correction for the same underlying semantic failure.

If it persists, stop and consult.

## Architectural failure

Zero speculative architecture fixes.

Never rerun an unchanged failing command unless relevant code/evidence changed.

---

# 15. Coverage matrix

| ID | Dimension | Invariants | Required case |
|---|---|---|---|
| CV-01 | constrained forward | INV-05/06/07 | forwarded override uses reordered trait requirements and executes both |
| CV-02 | nested constrained forward | INV-01/06/08 | forwarded target itself owns dynamic/implementation chain |
| CV-03 | forward result | INV-08 | result accepted by target but rejected by initiating boundary |
| CV-04 | bilateral lhs | INV-09/10 | preferred lhs candidate enters mediator with lhs caller surface |
| CV-05 | bilateral reflected | INV-09/10 | reflected rhs candidate enters mediator with rhs caller surface |
| CV-06 | bilateral decline | INV-10 | first mediated candidate calls `unsupported()`; second orientation executes |
| CV-07 | generic bilateral | INV-05/06/10 | constrained generic bilateral arm keeps evidence |
| CV-08 | positional rest | INV-11 | mediator observes/replaces positional remainder |
| CV-09 | labeled rest | INV-11 | mediator observes/replaces labeled remainder |
| CV-10 | split/complete rest | INV-11 | labels/order and fixed/rest boundaries preserved |
| CV-11 | repeated rest proceed | INV-02/03/11 | same cursor proceeds twice with original/replacement Pack |
| CV-12 | class-side | INV-14 | stateless class method mediation executes |
| CV-13 | class-side state negative | INV-14 | class-side layout request rejected before runtime |
| CV-14 | class-wide inherited | INV-12 | inherited effective callable in frozen closure is mediated |
| CV-15 | class-wide override | INV-12 | effective override identity mediated exactly once |
| CV-16 | class-wide no-late | INV-12 | later/unrelated publication does not mutate closure |
| CV-17 | two surfaces | INV-09 | same declaration called through two legal surfaces exposes actual `S` |
| CV-18 | hidden-state inheritance | INV-13 | subclass receiver resolves inherited application slot |
| CV-19 | undecorated fast path | INV-16 | ordinary method follows normal selected-send path without attribute scan |
| CV-20 | ABI stability | INV-15 | schema remains 14 and bytecode ABI remains 7 |

---

# 16. Verification execution budget

## BUILD mode

Use:

- exact new regression;
- `cargo check -p telos-core` only when cross-file signature propagation needs compile feedback.

Do not run broad suites after routine edits.

## STABILIZE mode

Run related attribute/dispatch tests after a coherent implementation slice.

## CERTIFY mode

P3 owns focused `telos-core` attribute/dispatch certification only.

Workspace/release certification belongs to P7.

## Verification ladder

```text
T0 — one exact regression
T1 — directly related attribute/dispatch tests
T2 — owning telos-core integration module/filter
T3 — adjacent traits/generic-conformance integration
T4 — telos-core crate only if final P3 evidence requires it
T5 — deferred to P7 certification
```

## Explicitly deferred during BUILD

```text
cargo test --workspace
cargo clippy --workspace --all-targets
full Universe corpus
artifact determinism suite
reflection suites
storage-representation suites
```

---

# 17. Baseline / unrelated failure policy

Classify every failure:

```text
A — definitely caused by P3
B — probably caused by P3
C — unclear
D — clearly baseline/unrelated
```

A/B are active responsibility.

C gets one bounded classification pass.

D is recorded and deferred.

Do not absorb old broad-suite failures into P3 unless a focused P3 gate reproduces them causally.

---

# 18. Task plan

## T1 — Pin dynamic-runtime baseline and create discriminating regressions

### Purpose

Make the two primary known evidence gaps executable before changing production behavior.

### Preconditions

- live branch still reflects the code-baseline architecture;
- no later code change already closes the defect.

### Read

- `telos-core/src/vm/attribute.rs`
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/send.rs`
- `telos-core/src/typing/environment.rs`
- existing attribute/dispatch tests.

### Produce

Focused regressions for CV-01 through CV-07, including at minimum:

1. a forwarded override whose target requirement order differs from the initiating declaration and whose body invokes both requirements;
2. a bilateral operator/dispatch fixture with dynamic mediation on both orientations and an `unsupported()` decline from the first candidate.

### Required test quality

Tests must assert behavior, not merely absence of runtime failure.

The constrained forward test must actively consume both witnesses.

### Forbidden

- production fixes before the causal regressions exist;
- mocks bypassing ordinary source compilation;
- a constrained body that never invokes the constrained operations.

### Verification

Run each exact new filter independently.

Record the failure mechanism.

### Acceptance

The intended evidence gaps reproduce narrowly and causally.

### Stop condition

If the repro already passes, inspect live code and mechanically update the plan rather than inventing a new defect.

### Checkpoint

Mark P3 ACTIVE and record starting SHA + repros.

---

## T2 — Materialize forwarded target call environments

### Purpose

Replace target activation with empty/misaligned conformance evidence by exact compiler-certified target environments.

### Preconditions

CV-01 reproduces the target evidence defect.

### Consume

- selected `ResolvedTarget` facts;
- selected target callable identity;
- fixed initiating `G`;
- retained caller type/conformance environments;
- selected dispatch world;
- `RuntimeCallEnvironmentRecipe`;
- `RuntimeConformanceSlotRecipe`;
- `materialize_single_conformance_slot_against`.

### Produce

A reusable internal path yielding conceptually:

```rust
(
    RuntimeTypeEnvironmentId,
    RuntimeConformanceEnvironmentId,
)
```

for the exact selected target specialization.

### Expected files

Likely:

- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/modules/compile.rs`
- `telos-core/src/typing/environment.rs` only if a small reusable interface is required
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/vm/attribute.rs`

### Required flow

```text
semantic selected target
    ↓
recipe.callable == exact target callable
    ↓
instantiate recipe bindings using fixed G / retained caller environment
    ↓
materialize recipe conformance slots against caller evidence/world
    ↓
intern target RuntimeTypeEnvironment
    ↓
intern target RuntimeConformanceEnvironment
    ↓
activate selected target with both
```

The same target-correct environment must be used whether the target itself has an attribute chain or enters its body directly.

**INC-04 amendment.** The compiler publishes candidate recipes on the
initiating chain, keyed by exact target callable identity. Runtime forwarding
materializes the applicable recipe in the captured dispatch world before
admitting a candidate that requires certified evidence. Missing required
evidence must prevent activation. The target environment does not replace the
initiating fixed `G` or result boundary. `Forwarded(slot)` records certified
requirement correspondence, not equal slot positions in the two layouts.

### Forbidden

- `RuntimeConformanceEnvironmentId::EMPTY` for a constrained target;
- copying initiating slot `i` to target slot `i`;
- runtime trait search;
- selector/name matching for constraints;
- reconstructing semantic generic evidence in the VM.

### Coverage

CV-01, CV-02, CV-03.

### Suggested focused commands

```sh
cargo test -p telos-core --test core <constrained_forward_reordered_bounds_test> -- --nocapture
cargo test -p telos-core --test core <nested_constrained_forward_test> -- --nocapture
```

Run `cargo check -p telos-core` only if signature propagation requires it.

### Acceptance

- reordered requirements work;
- both target witnesses are consumed correctly;
- nested forwarded chain gets target-correct environments;
- target result boundary works;
- initiating result boundary works.

### Stop condition

If exact target evidence cannot be associated with the runtime-selected target through existing compiler-certified recipes, stop and consult.

### Checkpoint

Record the target call-environment interface as a durable P3 invariant.

---

## T3 — Carry bilateral orientation evidence into selected activation

### Purpose

Make bilateral candidate entry evidence-equivalent to ordinary selected sends.

### Preconditions

T2 target environment path is stable.

### Consume

- frozen bilateral dispatch world;
- per-IP `ExecutableSendSite`;
- selected binding;
- `SelectedSend`;
- current bilateral probe/decline semantics.

### Produce

Each `TryInvokeExact` orientation enters the selected source method through `call_selected_method_at_site` or the current equivalent selected-send helper.

### Expected files

Likely:

- `telos-core/src/compiler/lib/expr.rs`
- `telos-core/src/modules/semantic_lowering.rs`
- `telos-core/src/chunk.rs`
- `telos-core/src/vm/dispatch.rs`

### Required shape

After selection:

```rust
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
```

Adapt exact signature to live source.

Each orientation retrieves its own send-site row.

### Preserve

- current candidate-decline boundary;
- frozen bilateral world;
- stack/control restoration;
- lexical/native `unsupported()` fallthrough behavior.

### Forbidden

- plain `call_method` for an attribute-capable selected bilateral source method;
- deriving caller surface from receiver class;
- sharing one send-site row across orientations;
- changing `TryInvokeExact` operands.

### Coverage

CV-04 through CV-07.

### Acceptance

- lhs orientation sees lhs surface;
- reflected orientation sees reflected surface;
- generic evidence works;
- selected binding/world reaches dynamic activation;
- `unsupported()` decline still tries the alternate orientation.

### Checkpoint

Record the orientation evidence path and reaffirm schema/ABI unchanged.

---

## T4 — Enable dynamic rest declaration mediation

### Purpose

Remove the dynamic-rest guard by preserving both Arm Pack semantics and ordinary rest activation semantics.

### Preconditions

- fixed-shape dynamic evidence path is green;
- existing implementation-tier rest chains still work.

### Consume

- `AttributeDynamicCallEvidence.arm_pack`;
- `InvocationLayout`;
- ordinary rest capture/materialization helpers;
- rest-aware selected activation helper.

### Produce

Dynamic mediation for:

- positional rest;
- labeled rest;
- split positional/labeled rest;
- complete mixed rest;
- replacement `proceed`;
- repeated `proceed`;
- forwarding with replacement Pack.

### Expected files

Likely:

- `telos-core/src/vm/attribute.rs`
- `telos-core/src/vm/dispatch.rs`
- `telos-core/src/compiler/lib/class_decl.rs`

### Required shape

Retain enough invocation-layout information to:

1. expose the evaluated arguments as the selected Arm Pack;
2. validate a replacement Pack against the logical Arm contract;
3. preserve fixed and remainder lanes;
4. preserve labels and ordering;
5. unpack values in declaration selector order;
6. reconstruct ordinary declaration-local rest captures;
7. enter the stored next cursor/body;
8. repeat the operation without moving the invocation cursor incorrectly.

`argument_types: Option<RuntimeTypeRef>` may still help for fixed lanes but is not authority for open lanes.

**INC-04 amendment.** Capture, observation, replacement, and repeated
continuation use the selected arm's logical Pack contract. `InvocationLayout`
projects an admitted Pack into ordinary activation operands; it does not define
membership. Forwarding validates the replacement at the initiating boundary,
then admits and projects it for the fresh target. The live compiler already
admits the focused positional-rest case; this is not acceptance of the open
lane matrix or grounds for removing any remaining guards.

### Forbidden

- treating the whole rest Pack as one raw positional argument unless ordinary rest activation explicitly does so;
- ignoring membership for open remainder lanes;
- flattening labels;
- removing the compiler guard before all supported rest shapes are proven.

### Coverage

CV-08 through CV-11.

### Acceptance

Dynamic rest execution matches ordinary rest-call behavior except for mediation wrappers.

### Checkpoint

Record the exact rest guard subset retired.

---

## T5 — Install stateless class-side declaration chains

### Purpose

Allow legal class-side callable declarations to own and execute frozen attribute chains.

### Preconditions

- instance chain architecture is stable;
- class-side target-view semantics verified in live semantic staging.

### Consume

- class-side `MethodObject` installation;
- canonical callable side identity;
- `MethodAttributeChain`.

### Produce

Class-side transform/dynamic mediation for stateless use.

If the current staging path admits class-side `DynamicContext.layout`, add a compile/staging-time rejection.

### Expected files

Likely:

- `telos-core/src/compiler/lib/class_decl.rs`
- semantic attribute target/context legality if needed
- focused tests.

### Required shape

Attach the frozen chain to the exact class-side `MethodObject`.

Runtime receiver remains the class object.

Ordinary class-side dispatch remains authoritative.

### Forbidden

Do not map `DynamicLayoutSlot<R,T>` to:

- `ClassObject.static_slots`;
- metaclass-local storage;
- process-global application storage;
- any new public storage host.

### Coverage

CV-12 and CV-13.

### Acceptance

- stateless class-side mediation executes;
- class-side hidden-state use fails before runtime;
- no instance hidden slot is touched;
- no new public metaclass storage API is introduced.

### Stop condition

If accepted specs require class-side hidden state, stop and consult.

### Checkpoint

Record the exact supported class-side scope.

---

## T6 — Freeze class-wide effective publication closure

### Purpose

Make `interceptAll` range over effective frozen publication rather than owner-local callable enumeration.

### Preconditions

Semantic publication products can enumerate effective callable identities deterministically.

### Consume

- declaration hierarchy;
- canonical callable definitions/signatures;
- accepted dispatch surfaces;
- already-admitted inherent/external contributions represented in the semantic snapshot.

### Produce

A semantic product equivalent to:

```text
ClassWideMediationClosure<R>
```

containing an ordered exact `CallableId` set.

**INC-04 amendment.** Both ordinary dispatch and `interceptAll` consume the
same receiver-relative semantic `EffectiveRouteSet`. Compiler installation
rows preserve the descendant receiver and exact callable identity, plus the
parent route key and parent rank for inherited arms. Lowering installs
descendant-local entries without modifying the base executable or rebuilding
inheritance. A later publication cannot modify an already-frozen closure.

### Expected files

Likely:

- semantic attribute/class publication product;
- `telos-core/src/compiler/attribute_plan.rs`;
- `telos-core/src/modules/semantic_lowering.rs`.

### Closure rules

Include:

- effective owned declarations;
- effective inherited interceptable declarations;
- already-admitted external/inherent contributions that belong to the frozen publication snapshot;
- distinct route arms when they represent distinct callable identities.

Exclude:

- abstract/unavailable/non-interceptable products;
- declarations outside the frozen publication snapshot;
- hypothetical future publications.

Override rule:

- where ordinary override semantics replace an inherited declaration, include the effective override identity once.

### Transaction behavior

`DeclarationTransaction::commit` consumes the semantic closure and composes each class-wide dynamic mediator onto those exact callable chains.

Per-callable dynamic mediator order remains application order.

### Forbidden

- walking only local `class_def.members`;
- runtime enumeration on first call;
- late mutation when another module publishes;
- selector-text deduplication.

### Coverage

CV-14 through CV-16 plus a distinct multi-arm/typed-route case.

### Acceptance

Inherited and overridden effective declarations receive exactly the class-wide mediation frozen at publication.

### Stop condition

If external impl visibility is world-relative in a way the semantic snapshot cannot freeze, stop and consult.

### Checkpoint

Record closure owner, inclusion/exclusion rule, and ordering rule.

---

## T7 — Retire dynamic guards and stabilize Milestone C

### Purpose

Remove only guards made obsolete by T2–T6 and establish truthful P3 completion.

### Preconditions

All focused task gates pass.

### Consume

- P3 coverage matrix;
- supported-shape map;
- pre-existing attribute runtime tests;
- current `AttributeChainLoweringUnimplemented` call sites.

### Produce

- supported guard removal;
- retained guard classification;
- P3 walkthrough;
- P3 handoff;
- checkpoint completion state.

### Guard audit

Every remaining `AttributeChainLoweringUnimplemented` call site must be classified:

```text
removed
    proven source-to-runtime by P3

retained
    unsupported non-P3 shape with named future owner

unexpected
    investigate / consult
```

### Preserve

- representation barriers;
- artifact barriers;
- class-side state boundary;
- unsupported non-P3 shapes.

### Verification

Run the full focused P3 matrix and directly affected existing tests.

Do not automatically run workspace tests.

### Acceptance

- all CV-01..CV-20 evidence is green/verified;
- Milestone C source-runtime checklist is true;
- no P5/P7 barrier was weakened;
- checkpoint truthfully records implementation and verification.

### Completion status

Only then mark:

```text
P3: IMPLEMENTED / FOCUSED_TESTED
Milestone C source-runtime: COMPLETE
```

---

# 19. Verification gates

## G1 — Forwarded evidence gate

Coverage:

```text
CV-01
CV-02
CV-03
```

Expected:

- reordered target requirements execute correctly;
- nested forwarded target chain receives target-correct evidence;
- dual result boundary rejects incompatible initiating result.

## G2 — Bilateral evidence gate

Coverage:

```text
CV-04
CV-05
CV-06
CV-07
```

Expected:

- each orientation exposes correct caller surface;
- selected binding/world is preserved;
- generic evidence works;
- first-candidate decline falls through correctly.

## G3 — Dynamic shape gate

Coverage:

```text
CV-08
CV-09
CV-10
CV-11
CV-12
CV-13
```

Expected:

- all rest modes work;
- replacement/repeated proceed works;
- stateless class-side mediation works;
- class-side hidden state is rejected before runtime.

## G4 — Class-wide/state gate

Coverage:

```text
CV-14
CV-15
CV-16
CV-17
CV-18
```

Expected:

- inherited closure works;
- effective override mediated once;
- no late mutation;
- actual caller surface retained across legal surfaces;
- hidden state resolves correctly through subclass receivers.

## G5 — P3 integration gate

Coverage:

```text
CV-01..CV-20
+
directly affected pre-existing attribute/dynamic/implementation tests
+
cargo check -p telos-core
```

Do not broaden after PASS.

---

# 20. Final focused acceptance

| Coverage | Required evidence |
|---|---|
| CV-01..03 | forward environment/result tests PASS |
| CV-04..07 | bilateral evidence/control tests PASS |
| CV-08..11 | rest Pack tests PASS |
| CV-12..13 | class-side positive/negative PASS |
| CV-14..16 | class-wide closure PASS |
| CV-17..18 | caller-surface + hidden-state inheritance PASS |
| CV-19 | code-path inspection/test proves no runtime attribute scan on undecorated sends |
| CV-20 | schema/ABI assertions remain unchanged |

P3 does not require workspace-wide certification.

---

# 21. Performance/resource evidence

No benchmark suite is required.

Structural proof is sufficient:

- `MethodObject.attribute_chain == None` follows the ordinary call path;
- no new per-call scan of `Method.attributes`;
- no new per-call scan of staged attribute plans;
- no new runtime class-wide catalog scan;
- bilateral send-site lookup remains O(1);
- forwarding materializes compiler-published recipes rather than performing proof search.

If implementation introduces a per-send map keyed by selector/application merely to discover mediation, stop and consult.

---

# 22. Checkpoint bookkeeping

## At start

Update checkpoint with:

- P3 ACTIVE;
- current starting SHA;
- exact T1 regressions and observed failures.

## During implementation

Update durable decisions after:

- target call-environment interface stabilizes;
- bilateral side-table path stabilizes;
- rest guard retirement;
- class-side support boundary;
- class-wide closure rule;
- consultations or explicitly deferred failures.

## At completion

Record:

- completion SHA(s);
- exact verification commands;
- exact passing coverage;
- guards removed;
- guards retained and owners;
- remaining P5/P7 barriers;
- next action: P5.

---

# 23. Walkthrough deliverable

Create:

```text
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-walkthrough.md
```

It must document:

- final dynamic runtime architecture;
- continuation behavior;
- target call-environment materialization;
- bilateral evidence flow;
- rest Pack path;
- class-side support;
- class-wide closure semantics;
- hidden-state inheritance behavior;
- guards removed/retained;
- tests run;
- deferred tests;
- residual risks.

---

# 24. Handoff deliverable

Create:

```text
docs/implementation/ATTR001-attributes/ATTR001.C1.P3-handoff.md
```

The P5 handoff must explicitly freeze these P3 semantics:

```text
ordinary dispatch selects once
DeclarationInvocation.proceed() resumes frozen cursor
DeclarationInvocation.forward() is a fresh send
actual caller surface S is per-call
target evidence is target-certified
dynamic tier wraps implementation tier
rest uses Arm Pack + ordinary rest activation
class-wide closure is frozen semantic publication
dynamic hidden state remains application-scoped
```

P5 must not redesign these while adding physical representation.

---

# 25. Completion truth table

Do not conflate:

```text
P3 source written
    != P3 focused regressions green

P3 focused regressions green
    != P5 representation complete

Milestone C source-runtime complete
    != artifact persistence complete

artifact persistence complete
    != release certification complete

P3 complete
    != ATTR001 complete
```

P3 owns only:

```text
implementation written
focused P3 evidence green
Milestone C source-runtime complete
```

---

# 26. Executor starting sequence

Start execution in this order:

```text
1. read live source and checkpoint
2. verify plan assumptions
3. add T1 constrained-forward regression
4. add T1 bilateral regression
5. record exact failure modes
6. implement T2 target call environments
7. clear G1
8. implement T3 bilateral evidence
9. clear G2
10. implement T4 rest mediation
11. implement T5 class-side mediation
12. clear G3
13. implement T6 class-wide closure
14. clear G4
15. audit/remove guards
16. clear G5
17. write walkthrough/handoff
18. update checkpoint
19. hand off to P5
```

Do not start by deleting guards.

Do not start with class-wide breadth before the evidence path is sound.

---

# 27. Plan self-review checklist

Before execution, confirm:

- [ ] every runtime evidence fact has one canonical owner;
- [ ] forwarding does not reconstruct conformance by slot position;
- [ ] bilateral caller surfaces are orientation-specific;
- [ ] `proceed()` does not redispatch;
- [ ] `forward()` remains the fresh-send operation;
- [ ] fixed route generics remain initiating-call owned;
- [ ] target call environment is target-certified;
- [ ] target + initiating result boundaries both remain;
- [ ] rest Arm Pack is logical authority;
- [ ] ordinary rest activation remains physical authority;
- [ ] class-side storage is not fabricated;
- [ ] class-wide closure is semantic/publication-owned;
- [ ] hidden slot authority remains application-owned;
- [ ] undecorated calls remain scan-free;
- [ ] schema 14 remains;
- [ ] ABI 7 remains;
- [ ] unsupported guards remain until acceptance;
- [ ] P5/P7 boundaries remain intact;
- [ ] verification remains focused and bounded.

---

# 28. Final Definition of Done

P3 can be declared complete only if all of the following are true:

- [ ] constrained forwarding uses exact target call-environment recipes;
- [ ] reordered target requirements cannot corrupt witness meaning;
- [ ] constrained targets do not receive empty conformance environments;
- [ ] forwarded nested attribute chains receive target-correct evidence;
- [ ] both target and initiating result boundaries are enforced;
- [ ] bilateral lhs mediation has correct caller surface/binding;
- [ ] bilateral reflected mediation has correct caller surface/binding;
- [ ] bilateral `unsupported()` decline still falls through;
- [ ] constrained generic bilateral calls preserve evidence;
- [ ] dynamic positional rest works;
- [ ] dynamic labeled rest works;
- [ ] split/complete rest works;
- [ ] replacement Pack validation works;
- [ ] repeated rest `proceed()` preserves continuation semantics;
- [ ] stateless class-side mediation works;
- [ ] class-side hidden-state misuse is rejected before runtime;
- [ ] class-wide inherited behavior is mediated;
- [ ] effective override identity is mediated exactly once;
- [ ] class-wide closure is not mutated by later publication;
- [ ] same declaration called through different surfaces preserves actual `S`;
- [ ] subclass receivers resolve inherited application-owned dynamic slots;
- [ ] undecorated send path has no new attribute scan;
- [ ] executable schema is still 14;
- [ ] portable bytecode ABI is still 7;
- [ ] every dynamic lowering guard is classified;
- [ ] only proven-supported guards are removed;
- [ ] representation blockers remain;
- [ ] artifact blockers remain;
- [ ] checkpoint is updated;
- [ ] P3 walkthrough exists;
- [ ] P3 handoff exists;
- [ ] focused P3 verification passes;
- [ ] next action is P5.

At that point:

```text
ATTR001.C1.P3 = IMPLEMENTED / FOCUSED_TESTED
Milestone C source-runtime = COMPLETE
```

and P5 may proceed without reopening dynamic invocation architecture.
