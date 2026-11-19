# Telos Typed Interception — Full-Closure Implementation Plan

**Status:** implementation plan  
**Target branch:** `next`  
**Baseline audited:** `ca0b1d3a4d0eabaa35410ef4aa1207c7de675b25`  
**Normative semantic authority:** ratified dispatch suite dated 2026-11-16  
**Research authority:** `research/paper/typed-interception/*` and the checked P3 formal evidence  
**Primary objective:** bring Universe source, semantic lowering, runtime evidence, proxy synthesis, transformation, world semantics, artifact portability, and research evidence into exact correspondence with the already-ratified and already-proved typed-interception model.

---

# 1. Executive summary

The formal core of typed interception is already substantially complete. The implementation problem is now one of **semantic convergence**: production currently contains several remnants of the withdrawn result-only `Rekey` design, several caller-site contracts are transported only as optional `Message` construction metadata, structural proxy interception can select from the target runtime class rather than from the promised surface `S`, handler dispatch can freeze creation-time method bindings, and package artifacts cannot yet persist proxy-creation evidence.

The implementation must therefore not invent a second proxy-specific type system. The production architecture must consume the dispatch evidence algebra already ratified by the language specification:

```text
                     CallSite<S>
                    /           \
               Call<S>          ArmOf<S>
                                  |
                            Intercepted<S>
                                  |
                        [mapping provenance]
                                  |
                    MappedArmOf<S,FA,FR>
```

A correct production event must preserve the distinction between:

- the caller Site,
- the proxy-selected Arm,
- the mapped ExposedArm,
- the mapped arm's Source arm,
- any later arm selected by `Proceed`,
- and the final caller result boundary.

The implementation sequence is therefore:

```text
C0  ratified Universe/type-evidence surface
 │
 ▼
C1  runtime evidence lattice + complete projections
 │
 ▼
C2  caller Site transport + checked Dynamic result boundary
 │
 ▼
C3  explicit S + certified proxy surface route plan
 │
 ▼
C4  plain structural interception correspondence
 │
 ├───────────────┐
 ▼               ▼
C5 live handler  C6 transformed surface derivation/admission
 │               │
 │               ▼
 │          exposed selection + MappedArmOf
 │               │
 └───────┬───────┘
         ▼
C7 Transformation + LowerArguments
         │
         ▼
C8 generic/rest correspondence
         │
         ▼
C9 escaped Proceed + authority completion
         │
         ▼
C10 artifact portability
         │
         ▼
C11 differential / opacity / mutation evidence
         │
         ▼
C12 evaluation / performance / novelty / reproducibility
```

The completion criterion is not "tests pass." Full closure requires the same semantic objects to be represented consistently in source declarations, semantic lowering, runtime type evidence, dispatch execution, traces, artifacts, model correspondence, and the research claim ledger.

---

# 2. Scope

This plan closes the typed-interception research and production program currently described by:

```text
docs/spec/lang/dispatch/typed-dispatch.md
docs/spec/lang/dispatch/interception.md
docs/spec/lang/dispatch/proxies.md
docs/spec/lang/dispatch/transformers.md
docs/spec/lang/dispatch/checked-boundaries.md
docs/spec/lang/dispatch/soundness.md
docs/spec/lang/dispatch/worlds.md
docs/spec/lang/dispatch/authority.md

research/paper/typed-interception/
research/paper/probes/
```

The implementation includes:

- `CallSite<S>`, `Call<S>`, `ArmOf<S>`, `Intercepted<S>`, and `MappedArmOf<S,FA,FR>`;
- exact caller-Site transport;
- proven versus checked Site distinction;
- ordinary proxy creation with explicit promised surface `S`;
- proxy route selection against `S`, not the hidden target;
- live trait-requirement handler delivery;
- transformed-surface construction and independent route admission;
- selected ExposedArm plus compiler-owned source-arm provenance;
- `Transformation<S,FA,FR,Site,ExposedArm>`;
- typed `LowerArguments<FA>` pack traversal;
- fixed generic `G`;
- exact-selector rest handling;
- live repeatable escaped `Proceed`;
- explicit-forward authority;
- portable proxy-creation evidence;
- schema trace production;
- differential and mutation evidence;
- opacity/finality attacks;
- performance and reproducibility gates.

---

# 3. Non-goals

This implementation plan does **not** require:

1. a mechanized semantics of the entire Telos compiler;
2. a verified Rust VM;
3. a full formalization of Telos effects or exceptions;
4. termination of arbitrary user handlers;
5. proving that literal Arm identity is the only possible sound runtime index;
6. exact transformed caller-result representation where safe containment suffices;
7. a generalized selector-aware `LowerPack` abstraction;
8. a new proxy-specific route-selection engine;
9. serializing process-local `RuntimeTypeRef::Overlay` identities;
10. making zero-allocation interception a semantic requirement.

The formal publication claim should remain bounded to the mediation calculus, finite dispatch instantiation, production construction correspondence, and scoped authority properties.

---

# 4. Current baseline and blocking discrepancies

At the audited baseline, the checked proof suite is substantially complete, but production still diverges from the ratified model.

The most important implementation discrepancies are:

| Area | Ratified model | Current production residue |
|---|---|---|
| Site abstraction | `CallSite<S>` common to proven and checked sites | Universe source still centers `Call<S>` |
| Arm abstraction | `ArmOf<S>` then `Intercepted<S>` | `Intercepted<S>` currently refines `Call<S>` |
| Transforms | `Transformation`, `MappedArmOf`, exposed-arm selection | result-only `Rekey` machinery |
| Proxy surface | explicit promised `S` | constructor primarily derives `T::Surface` |
| Plain proxy selection | route selection in `S` | structural cases can fall back to target |
| Caller contract | exact Site Sel/G/A/R | optional `Message` construction contract |
| Checked boundary | final caller result check | can be lost before proxy/direct Dynamic return |
| Handler delivery | live proven requirement send | creation-time frozen binding can win |
| Rest | symbolic stub + exact incoming selector | no complete production closure |
| Artifacts | portable semantic proxy recipes | proxy creation currently nonportable |
| Runtime keys | semantic role lattice | `intercepted: bool` plus caller/lanes pack split |
| Transform admission | mapped route independently admitted | no complete ratified transformed route plan |

The implementation order below exists specifically to prevent later phases from being built on these incorrect abstractions.

---

# 5. Normative evidence model

## 5.1 Caller Site

The common caller-site interface is:

```telos
intrinsic trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}
```

A `CallSite<S>` is ground and reifiable when exposed to interception.

It does **not** imply static applicability proof.

---

## 5.2 Proven Site

A proven call key is canonical for:

```text
(S, Sel, G, A)
```

and satisfies:

```text
CallKey<S,Sel,G,A> |= Call<S>
Call<S> |= CallSite<S>
Result = ResultFor<S,Sel,G,A>
```

The implementation must not represent a proven call as an unconstrained tuple `(S,Sel,G,A,R)` where `R` can disagree with `ResultFor`.

---

## 5.3 Checked Site

A checked boundary creates VM-owned Site evidence carrying:

```text
surface S
exact selector Sel
fixed or inferred generic arguments G
caller argument pack A
caller expected result R
```

It satisfies:

```text
Site |= CallSite<S>
Site !|= Call<S>
```

No `Arm.Result <: Site.Result` relationship may be fabricated.

The final boundary is responsible for testing the returned value against `Site::Result`.

---

## 5.4 Declared and selected Arm

The source hierarchy is:

```telos
intrinsic trait ArmOf<S> |= CallSite<S> {}

intrinsic trait Intercepted<S> |= ArmOf<S> {}
```

`ArmOf<S>` means one canonical instantiated declared arm.

`Intercepted<S>` adds the fact that this arm was actually selected by the runtime route kernel for the current mediation event.

---

## 5.5 Mapped Arm

```telos
intrinsic trait MappedArmOf<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> |= ArmOf<TransformedSurface<S,FA,FR>>
{
  type Source |= ArmOf<S>
}
```

This is **derivation provenance**, not a structural reverse lookup.

For a mapped arm `M`:

```text
M.Sel       == M.Source.Sel
M.Generics  == M.Source.Generics
M.Arguments == MapPack<M.Source.Arguments,FA>
M.Result    == FR<M.Source.Result>
```

---

# 6. Cross-cutting production invariants

Every implementation phase must preserve the following invariants.

## SITE-1 — exact caller Site

The Site attached to an intercepted event is the initiating caller Site, not a reconstruction from the selected Arm.

## SITE-2 — explicit role

The Site role is explicitly `Proven` or `Checked`. Absence of metadata never implies `Proven`.

## SITE-3 — exact selector

The Site key contains the exact incoming selector, including for rest-backed route resolution.

## SITE-4 — fixed generic state

The Site contains the `G` fixed by the call boundary. Interception never silently re-infers `G`.

## ARM-1 — route-kernel selection

The selected interception Arm is exactly the least arm produced by the ordinary route-selection kernel over the promised proxy surface.

## ARM-2 — declared identity

Selected-arm evidence retains stable declared-arm identity, not only a parameter/result shape.

## ARM-3 — separate caller and arm packs

`Site::Arguments` is the caller pack. `Arm::Arguments` is the selected arm's declared instantiated pack. They may differ.

## PROVEN-1 — result refinement

At a proven Site:

```text
Arm::Result <: Site::Result
```

comes from route coverage and monotonicity.

## CHECKED-1 — no invented refinement

At a checked Site, the VM does not require or fabricate `Arm::Result <: Site::Result`.

## CHECKED-2 — final result boundary

Every checked boundary validates the final returned value against `Site::Result`.

## XFORM-1 — exposed selection

Transformed proxy selection runs against `TransformedSurface<S,FA,FR>`.

## XFORM-2 — source provenance

The source arm is obtained only from `MappedArmOf.Source`.

## XFORM-3 — no source preselection

Mapped caller values are never used to select a source arm before lowering.

## PROCEED-1 — retained source contract

A Proceed retains exact selector, fixed `G`, source Arm arguments/result, authority, and world dependency.

## PROCEED-2 — live target reselection

Every Proceed activation performs a fresh ordinary send to the current target world.

## HANDLER-1 — live requirement dispatch

Every handler activation is a live proven send of the exact retained trait requirement.

## HANDLER-2 — no selector impersonation

A same-named ordinary method cannot substitute for the retained `Intercept<S>` or `TransformSend<S,FA,FR>` requirement.

## AUTH-1 — hidden authority only for Proceed

Creator authority captured for the hidden target is available to `Proceed`, but not to explicit `forward(to:)`.

## ART-1 — portable semantics only

Artifacts store stable semantic recipes and identities, never process-local overlay keys.

---

# 7. Target production architecture

The desired execution architecture is:

```text
                            semantic checker
                                  │
                          produces Site evidence
                                  │
                                  ▼
                        send execution context
                                  │
                  ┌───────────────┴───────────────┐
                  │                               │
              direct send                    proxy stub
                                                  │
                                      certified surface plan S
                                                  │
                                      fix/reuse exact generic G
                                                  │
                                      shared route selection
                                                  │
                     ┌────────────────────────────┴────────────────────────────┐
                     │                                                         │
                 plain proxy                                           transformed proxy
                     │                                                         │
             Arm |= Intercepted<S>                                  ExposedArm selected
                     │                                                         │
                     │                                                Source via MappedArmOf
                     │                                                         │
                     └──────────────────────┬──────────────────────────────────┘
                                            │
                                  live proven handler send
                                            │
                                            ▼
                                        handler
                                            │
                           ┌────────────────┴────────────────┐
                           │                                 │
                        return                           Proceed
                           │                                 │
                           │                         ordinary live target send
                           │                                 │
                           └────────────────┬────────────────┘
                                            │
                                     result boundary
                                   proven: no check
                                   checked: test Site.R
```

The implementation should centralize evidence and route selection, not duplicate these concepts in proxy-specific machinery.

---

# 8. Phase C0 — ratified Universe and semantic type surface

## Objective

Make the executable language surface match the ratified 2026-11-16 dispatch model before further runtime work.

## Primary files

```text
packages/universe/src/callable/dispatch.telos
packages/universe/src/callable/function.telos
packages/universe/src/proxy.telos
packages/universe/src/message.telos
telos-semantic/src/typing_builtins.rs
telos-native-meta / generated Universe bindings as applicable
telos-core/src/modules/semantic_lowering.rs
```

## 8.1 Replace current call-evidence hierarchy

Write:

```telos
export trait CallSite<S> {
  type Sel: Selector
  type Generics: PositionalPack<Type>
  type Arguments: CompletePack<Type>
  type Result
}

export intrinsic type CallKey<
  S,
  Sel: Selector,
  G: PositionalPack<Type>,
  A: CompletePack<Type>
>

export trait Call<S> |= CallSite<S> {}

export trait ArmOf<S> |= CallSite<S> {}

export trait Intercepted<S> |= ArmOf<S> {}
```

If `intrinsic trait` syntax is not parser-supported, retain ordinary `trait` source spelling but register these declarations as compiler-owned canonical traits and reject user implementations.

## 8.2 Add mapped-arm evidence

Write:

```telos
export trait MappedArmOf<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> |= ArmOf<TransformedSurface<S,FA,FR>>
{
  type Source |= ArmOf<S>
}
```

## 8.3 Migrate Invocation

Write:

```telos
export primitive class Invocation<
  S,
  Site |= CallSite<S>,
  Arm |= Intercepted<S>
> is Object {
  native arguments -> Arm::Arguments

  const selector -> Site::Sel { Site::Sel }

  native typeArguments -> PositionalPack<TypeDescriptor>

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native proceed() -> Arm::Result

  native proceed(
    with arguments: Arm::Arguments
  ) -> Arm::Result

  native continuation -> Proceed<S,Arm>

  native forward(
    to target: S
  ) -> Arm::Result

  native forward(
    to target: S,
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

## 8.4 Migrate Proceed

Current:

```telos
Proceed<S, Arm |= Call<S>>
```

must become:

```telos
export primitive class Proceed<
  S,
  Arm |= ArmOf<S>
> is Function {
  native call(
    with arguments: Arm::Arguments
  ) -> Arm::Result
}
```

## 8.5 Add Transformation

Write the ratified primitive:

```telos
export primitive class Transformation<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
  Site |= CallSite<TransformedSurface<S,FA,FR>>,
  ExposedArm
> is Object
  where ExposedArm |= Intercepted<TransformedSurface<S,FA,FR>>,
        ExposedArm |= MappedArmOf<S,FA,FR>
{
  native arguments -> ExposedArm::Arguments

  const selector -> Site::Sel { Site::Sel }

  native typeArguments -> PositionalPack<TypeDescriptor>

  native message
    -> Message<
         Site::Sel,
         Site::Arguments,
         Site::Result
       >

  native continuation
    -> Proceed<S,ExposedArm::Source>

  native proceed(
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result

  native forward(
    to target: S,
    with arguments: ExposedArm::Source::Arguments
  ) -> ExposedArm::Source::Result

  native lowered<M>(
    using mapper: M
  ) -> ExposedArm::Source::Arguments
    where M |= LowerArguments<FA>
}
```

## 8.6 Add LowerArguments

```telos
export trait LowerArguments<FA: Type -> Type> {
  lower<T>(_ value: FA<T>) -> T
}
```

## 8.7 Replace TransformSend

Delete result-only `TransformSend<S,T>`.

Write:

```telos
export trait TransformSend<
  S,
  FA: Type -> Type,
  FR: Type -> Type,
> {
  transformSend<Site,ExposedArm>(
    around transformation:
      Transformation<S,FA,FR,Site,ExposedArm>
  ) -> ExposedArm::Result
    where Site |= CallSite<TransformedSurface<S,FA,FR>>,
          ExposedArm |= Intercepted<TransformedSurface<S,FA,FR>>,
          ExposedArm |= MappedArmOf<S,FA,FR>
}
```

## 8.8 Replace Proxy surface

Ordinary proxy:

```telos
Self<S,T,I>(
  of target: T,
  via interceptor: I
) -> S
  where S |= Protocol,
        T <: S,
        I |= Intercept<S>
```

Transforming proxy:

```telos
Self.transforming<
  S,
  T,
  FA: Type -> Type,
  FR: Type -> Type,
  X,
>(
  of target: T,
  via transformer: X
) -> TransformedSurface<S,FA,FR>
  where S |= Protocol,
        T <: S,
        X |= TransformSend<S,FA,FR>,
        TransformedSurface<S,FA,FR> |= Protocol
```

## 8.9 Delete executable Rekey semantics

Remove executable declarations and runtime dependencies for:

```text
Rekey<C,T>
Proxy.rekeyedResult
Proxy.rekeyLawUnreachable
```

Historical research files may retain the word `Rekey` where required for reproducibility.

## Proof obligations

No new central Coq theorem is required for this source migration.

The semantic obligations are:

```text
CheckedSite |= CallSite<S>
CheckedSite !|= Call<S>

Call<S> |= CallSite<S>
ArmOf<S> |= CallSite<S>
Intercepted<S> |= ArmOf<S>

MappedArmOf<S,FA,FR> |= ArmOf<TransformedSurface<S,FA,FR>>
```

## Acceptance gate

C0 is complete only when:

```text
CallSite exists in executable Universe
Call refines CallSite
ArmOf exists
Intercepted refines ArmOf
MappedArmOf exists
Invocation accepts CallSite
Proceed accepts ArmOf
Transformation exists
TransformSend is S/FA/FR-indexed
Proxy has explicit promised S semantics
Rekey is absent from executable language/runtime semantics
generated Universe metadata is fresh
```

---

# 9. Phase C1 — runtime evidence lattice and projection closure

## Objective

Replace the current runtime key representation with one capable of representing the ratified evidence lattice.

## Primary files

```text
telos-core/src/typing/overlay.rs
telos-core/src/typing/environment.rs
telos-core/src/typing/inspect.rs
telos-core/src/typing/reify.rs
telos-core/src/typing/relation.rs
telos-core/src/typing/membership.rs
telos-core/src/heap/interception.rs
telos-core/src/vm/interception.rs
```

## 9.1 Replace `intercepted: bool`

Current shape:

```rust
pub struct RuntimeCallKey {
    pub surface: RuntimeTypeRef,
    pub selector: Symbol,
    pub generics: Box<[RuntimeTypeRef]>,
    pub pack: RuntimeCallKeyPack,
    pub result: RuntimeTypeRef,
    pub intercepted: bool,
}
```

is insufficient.

Introduce an explicit role:

```rust
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum RuntimeDispatchRole {
    ProvenSite,

    CheckedSite,

    Arm {
        declaration: RuntimeArmIdentity,
        selected: bool,
    },
}
```

Then:

```rust
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeMappedArmProvenance {
    pub source_arm: RuntimeTypeRef,

    /// Canonical map identities or recipes.
    pub argument_map: RuntimeTypeRef,
    pub result_map: RuntimeTypeRef,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeDispatchKey {
    pub surface: RuntimeTypeRef,
    pub selector: Symbol,
    pub generics: Box<[RuntimeTypeRef]>,
    pub arguments: RuntimeTypeRef,
    pub result: RuntimeTypeRef,
    pub role: RuntimeDispatchRole,
    pub mapped: Option<RuntimeMappedArmProvenance>,
}
```

Exact names may differ, but the implementation must encode these semantic distinctions.

## 9.2 Remove `RuntimeCallKeyPack::{Caller,Lanes}` as semantic identity

A key's `Arguments` projection must always be a complete pack type.

Physical lane data should be cached separately for runtime checks.

For example:

```rust
pub struct InterceptionCall {
    pub site_key: RuntimeTypeRef,
    pub arm_key: RuntimeTypeRef,

    // Fast physical check representation.
    pub arm_argument_lanes:
        Box<[Option<RuntimeTypeRef>]>,
}
```

## 9.3 Add role-based compiler-derived conformance

The runtime type relation must derive:

```text
ProvenSite:
  CallSite = yes
  Call = yes
  ArmOf = no
  Intercepted = no

CheckedSite:
  CallSite = yes
  Call = no
  ArmOf = no
  Intercepted = no

Arm(selected=false):
  CallSite = yes
  Call = no
  ArmOf = yes
  Intercepted = no

Arm(selected=true):
  CallSite = yes
  Call = no
  ArmOf = yes
  Intercepted = yes
```

Mapped provenance adds `MappedArmOf`.

## 9.4 Complete projection reduction

Production must reduce all ground projections:

```text
CallSite::Sel
CallSite::Generics
CallSite::Arguments
CallSite::Result

Call::Sel
Call::Generics
Call::Arguments
Call::Result

ArmOf::Sel
ArmOf::Generics
ArmOf::Arguments
ArmOf::Result

Intercepted::Sel
Intercepted::Generics
Intercepted::Arguments
Intercepted::Result

MappedArmOf::Source
```

Do not leave `Sel`, `Generics`, or Arm pack projections as permanently "unrepresentable" for VM-created ground evidence.

The implementation may use intrinsic reduction rather than ordinary heap type terms.

## 9.5 Stable arm identity

`RuntimeArmIdentity` should encode enough stable information to identify one admitted declared arm across:

- current VM overlays,
- reflection,
- trace normalization,
- artifact projection.

Prefer a stable declaration/route identity already present in route metadata rather than a method pointer.

## Required tests

Add direct runtime evidence tests for all role/conformance combinations.

Add a source fixture that uses:

```telos
let s: Site::Sel = invocation.selector
let a: Arm::Arguments = invocation.arguments

let m:
  Message<Site::Sel,Site::Arguments,Site::Result>
    = invocation.message
```

and equivalent transformed projections.

## Proof obligation

Add or expose formal regression properties:

```text
Call does not imply ArmOf.
ArmOf does not imply Call.
Checked CallSite does not imply Call.
MappedArmOf does not imply selected Intercepted.
```

These are role-separation lemmas, not new central metatheory.

## Acceptance gate

C1 is complete when:

- there is no single boolean standing in for all call/arm roles;
- every VM-created ground evidence key has complete associated projections;
- `Arm::Arguments` is a proper pack type;
- mapped provenance is represented explicitly;
- existing Rekey runtime witness structures are removed.

---

# 10. Phase C2 — exact caller Site transport and checked result boundary

## Objective

Fix the shared dispatch boundary architecture so caller Site evidence survives ordinary hits, cache hits, proxies, Message sends, and Dynamic boundaries.

## Primary files

```text
telos-semantic/src/caller_contract.rs
telos-core/src/modules/semantic_lowering.rs
telos-core/src/chunk.rs
telos-core/src/vm/send.rs
telos-core/src/vm/message.rs
telos-core/src/vm/interception.rs
telos-core/src/vm/dispatch.rs
telos-core/src/artifact/project.rs
telos-compiler-artifact/src/executable/*
```

## 10.1 Stop using `Message` construction metadata as the Site authority

Current:

```rust
Option<Arc<DataConstructionLoweringSpec>>
```

must no longer be the semantic representation of a caller Site.

Introduce a lowering product equivalent to:

```rust
pub enum ExecutableSendSiteEvidence {
    Proven {
        /// Canonical CallKey<S,Sel,G,A> recipe.
        call: RuntimeTypeRecipe,
    },

    Checked {
        /// Caller argument/result recipes.
        arguments: RuntimeTypeRecipe,
        result: RuntimeTypeRecipe,
    },
}
```

The exact selector and fixed generic `G` may be supplied by the runtime send state where appropriate.

## 10.2 Keep Message construction lazy

`Message<Site.Sel,Site.Arguments,Site.Result>` should be materialized from the grounded Site key when `Invocation.message` is requested.

Do not make `Message` construction metadata the sole carrier of caller semantics.

## 10.3 Introduce a dispatch-site execution context

Equivalent architecture:

```rust
pub struct DispatchSiteContext {
    pub site_evidence:
        Option<GroundedSiteEvidence>,

    pub result_boundary:
        ResultBoundary,
}

pub enum ResultBoundary {
    Proven,

    Checked {
        expected: RuntimeTypeRef,
    },
}
```

This context must survive:

```text
send opcode
cache hit
cache miss
exact lookup
rest lookup
native activation
ordinary method activation
proxy stub
Message.send
DynamicMethod
dNU path
checked reflection path
```

where applicable.

## 10.4 Do not classify missing evidence as Proven

Delete every semantic pattern equivalent to:

```rust
match caller_contract {
    Some(c) => Checked(c),
    None => Proven,
}
```

unless the absence is accompanied by an independent compiler proof certificate establishing a canonical proven `Call<S>`.

## 10.5 Centralize checked result delivery

Add one shared post-return validator:

```rust
fn finish_dispatch(
    &mut self,
    value: Value,
    boundary: ResultBoundary,
) -> Result<Value, RuntimeError> {
    match boundary {
        ResultBoundary::Proven => Ok(value),

        ResultBoundary::Checked { expected } => {
            self.require_value_in_type(
                value,
                expected,
                /* boundary location */
            )?;
            Ok(value)
        }
    }
}
```

Every closed-catalogue checked boundary must converge here or through an equivalent common implementation.

Do **not** make ordinary proven sends dynamically checked.

## 10.6 Tighten lowering failure behavior

The semantic lowering pipeline currently tolerates missing caller contracts for some Message/DNU behavior.

Retain that only where typed Site evidence is not required.

When a typed interception path requires a Site:

```text
ambiguous Site projection
failed Site recipe projection
missing required portable evidence
```

must fail closed at compile/load time.

## Required red tests

### Direct Dynamic result

A direct Dynamic send that statically expects `Int` but returns `String` must fail with the standard result boundary error.

### Checked proxy Site

A Dynamic call into a proxy must produce:

```text
site_mode = checked
Site.Arguments = caller A
Site.Result = caller R
```

and must not synthesize Site from Arm.

### Checked Arm not below Site

Construct a legal checked boundary where:

```text
Arm.Result </: Site.Result
```

but the handler can return a value that does inhabit `Site.Result`.

The handler must run; the VM must not reject at capture time.

### Final boundary rejection

If the handler returns a value outside `Site.Result`, the checked boundary rejects it after handler completion.

## Acceptance gate

C2 is complete when:

```text
plain Dynamic wrong result is rejected
plain Dynamic correct result is delivered
Dynamic -> proxy retains checked Site
no checked Site is classified proven by metadata absence
no Arm.Result <: Site.Result fact is fabricated at checked sites
Invocation.message reflects the original caller A/R
```

---

# 11. Phase C3 — explicit S and certified proxy surface route plan

## Objective

Make the promised surface `S` the semantic source of proxy shape and interception arm selection.

## Primary files

```text
packages/universe/src/proxy.telos
telos-core/src/modules/semantic_lowering.rs
telos-core/src/vm/proxy.rs
telos-core/src/vm/interception.rs
telos-core/src/vm/dispatch.rs
route projection / route arm metadata modules
```

## 11.1 Implement explicit `S` construction semantics

Ordinary constructor:

```telos
Proxy<S,T,I>(
  of target: T,
  via interceptor: I
) -> S
  where S |= Protocol,
        T <: S,
        I |= Intercept<S>
```

Inference order must be:

```text
explicit S
> contextual expected protocol S
> target viewer-relative surface
```

The interceptor's conformances validate but do not infer `S`.

## 11.2 Introduce one certified surface plan

Add a semantic lowering product equivalent to:

```rust
pub struct CertifiedProxySurfacePlan {
    pub surface: RuntimeTypeRecipe,
    pub entries: Box<[CertifiedProxyEntry]>,
}

pub enum CertifiedProxyEntry {
    Exact {
        selector: StableSelector,
        route: CertifiedProxyRoute,
    },

    Rest {
        pattern: StableSelectorPattern,
        route: CertifiedProxyRoute,
    },
}

pub struct CertifiedProxyRoute {
    pub arms: Box<[CertifiedProxyArm]>,
}

pub struct CertifiedProxyArm {
    pub declared_identity: StableArmIdentity,
    pub argument_recipe: RuntimeTypeRecipe,
    pub result_recipe: RuntimeTypeRecipe,
    pub selection: RouteArmLoweringSpec,
    pub mapped_from:
        Option<MappedArmProvenanceSpec>,
}
```

Prefer reusing the existing route arm projection structures rather than duplicating their logic.

The plan must support:

- exact selectors;
- symbolic rest declarations;
- generic arms;
- conditional arms;
- declared argument packs;
- declared result types;
- runtime testability metadata;
- stable arm identity.

## 11.3 Proxy stubs use the surface plan

Stub entry must perform:

```text
exact/rest entry lookup in S plan
fix/reuse G
select least arm in S plan
construct selected Arm evidence
invoke handler
```

It must not inspect the hidden target to determine the interception Arm.

## 11.4 Separate proxy capture from Proceed target dispatch

For plain proxy capture:

```text
Arm = Select(S, caller values)
```

For Proceed:

```text
TargetArm = Select(runtime target, replacement values)
```

The two may differ.

## Required adversarial fixture

Use promised surface:

```text
S:
  op(Number) -> Number
```

and hidden target:

```text
op(Number) -> Number
op(Int)    -> Int
```

Call proxy with an `Int`.

Expected:

```text
Invocation.Arm = S::op(Number)
```

Then:

```text
Invocation.proceed()
```

may select target `op(Int)`.

The returned `Int` is within retained `Number`.

## Acceptance gate

C3 is complete when:

- proxy shape derives solely from `S`;
- structural `S` does not require target-class arm lookup;
- exact and symbolic rest entries are represented;
- hidden-target extra methods do not influence captured Arm;
- generated type identity is keyed from the semantic synthesis recipe.

---

# 12. Phase C4 — plain interception correspondence

## Objective

Close production correspondence for non-transforming interception before transformed work.

## Primary files

```text
telos-core/src/vm/interception.rs
telos-core/src/heap/interception.rs
telos-core/src/primitive/interception.rs
telos-core/tests/core/language/typed_interception.rs
research/paper/probes/evidence/*
```

## 12.1 Rewrite interception capture around already-selected surface Arm

`capture_intercepted_call` should no longer select from the hidden target.

Prefer an interface like:

```rust
pub struct SelectedProxyArm {
    pub key: RuntimeTypeRef,
    pub callable: RuntimeCallableBinding,
    pub argument_lanes: Box<[Option<RuntimeTypeRef>]>,
    pub result: RuntimeTypeRef,
}

pub fn capture_plain_interception(
    &mut self,
    target: Value,
    site: GroundedSiteEvidence,
    selected: SelectedProxyArm,
    args: &[Value],
    authority: CapturedAuthority,
) -> Result<InterceptionCall, RuntimeError>
```

The actual selection occurred in the certified surface plan.

## 12.2 Ensure exact Site versus Arm packs

Add a fixture where:

```text
Site.Arguments = (Node)
Arm.Arguments  = (Expr)
```

and runtime value is an `Expr`.

Inside handler:

```text
invocation.message.arguments : Site.Arguments
invocation.arguments         : Arm.Arguments
```

## 12.3 Ensure three-level result narrowing

Produce one fixture where:

```text
TargetArm.Result <: ProxyArm.Result <: Site.Result
```

and trace all three.

## 12.4 Schema trace

Plain mediation trace must include:

```text
event id
site mode
Site surface
Site selector
Site G
Site arguments
Site result
selected Arm stable identity
Arm arguments
Arm result
continuation parent token if any
world generation
delivery boundary mode
delivery outcome
```

## Acceptance gate

The independent schema-3 oracle must pass:

```text
proven broad Site / narrow Arm
checked Site
structural S
proxy stack
final target route
generic route
rest route
```

for the plain path.

---

# 13. Phase C5 — live handler requirement dispatch

## Objective

Make every interception handler invocation a live proven send of the exact retained trait requirement.

## Primary files

```text
telos-core/src/vm/interception.rs
telos-core/src/vm/proxy.rs
telos-core/src/typing/conformance_environment.rs
dispatch-world / trait requirement resolution modules
telos-core/src/modules/semantic_lowering.rs
```

## 13.1 Retain requirement identity, not frozen method body

Proxy creation evidence should carry:

```rust
pub struct HandlerRequirementEvidence {
    pub trait_application: StableTraitApplicationRef,
    pub requirement: StableRequirementRef,
    pub static_environment: PortableTypeEnvironmentRecipe,
    pub site_parameter: StableTypeParameterRef,
    pub arm_parameter: StableTypeParameterRef,
}
```

For transformed handlers it additionally binds `ExposedArm`.

The exact representation may reuse current `InterceptionHandlerInvocationSpec`.

## 13.2 Reuse ordinary proven requirement-send machinery

Do not add interception-specific precedence semantics.

At each intercepted send:

```text
current interceptor receiver
+
retained trait application
+
retained requirement identity
+
current dispatch world
+
ground Site/Arm environment
↓
ordinary live proven trait-requirement resolution
```

## 13.3 Remove production text fallback

`InterceptionHandler::Lookup` or any equivalent `"intercept(around)"` selector lookup must not be reachable from generated production proxies.

It may remain as a test helper only if clearly isolated.

## Required tests

### Live subclass override

Create proxy with base handler evidence, publish or instantiate a legitimate subclass/current behavior override, then send through the existing proxy.

Expected: the live override runs.

### Same-name impersonation

Provide a same-named ordinary method without the retained trait requirement identity.

Expected: it cannot service the handler activation.

### Generic conformance identity

Where one handler has multiple generic conformance applications, creation evidence must preserve the exact selected application.

## Acceptance gate

C5 is complete when:

```text
creation stores proof/requirement identity
no frozen creation-time implementation is semantic authority
delivery observes current legal world
same-name ordinary method cannot impersonate the requirement
production uses no selector-text fallback
```

---

# 14. Phase C6 — transformed surface derivation and exposed-arm selection

## Objective

Replace the withdrawn result-only Rekey mechanism with the ratified transformed-surface route architecture.

## Primary files

```text
packages/universe/src/callable/dispatch.telos
packages/universe/src/proxy.telos
telos-semantic route/surface mapping code
telos-core/src/modules/semantic_lowering.rs
telos-core/src/vm/proxy.rs
telos-core/src/vm/interception.rs
telos-core/src/typing/overlay.rs
telos-core/src/typing/environment.rs
```

## 14.1 Derive transformed route sets at compile time

For each source arm:

```text
(P1,...,Pn) -> R
```

derive:

```text
(FA<P1>,...,FA<Pn>) -> FR<R>
```

under the same generic binder.

Preserve:

- exact selector;
- labels;
- setter assigned position;
- rest topology;
- generic binder;
- generic bounds;
- conditional availability.

## 14.2 Independently admit transformed routes

Run the ordinary route-set formation rules on every transformed route set.

The transformed surface is rejected if mapping introduces:

```text
ambiguous overlapping incomparable arms
missing required meet
result monotonicity violation
runtime-untestable mapped parameter domain
conditional incoherence
rest/exact ambiguity
```

## 14.3 Populate mapped provenance in surface plan

Each mapped `CertifiedProxyArm` must include:

```rust
MappedArmProvenanceSpec {
    source_arm: StableArmIdentity,
    argument_map: PortableTypeMapRecipe,
    result_map: PortableTypeMapRecipe,
}
```

## 14.4 Runtime selects exposed arm first

The runtime receives caller values typed at the transformed surface.

It performs:

```text
ExposedArm = Select(
  TransformedSurface<S,FA,FR>,
  mapped caller values
)
```

Only then:

```text
SourceArm = ExposedArm.Source
```

## 14.5 Remove Rekey implementation

Delete production code for:

```text
RuntimeResultRekeyWitness
ground_result_rekey_witness
rekey_result_call_key
rekey_selected_arm
ProxyRekeyLaw
```

## Required fixtures

### Identity argument map

`FA<T> = T`, nontrivial `FR`.

### Nonidentity argument map

Example:

```telos
type Lazy<T> = () -> T
```

Source route accepts `Expr`; exposed route accepts `() -> Expr`.

A successful call proves source preselection did not occur on mapped caller values.

### Domain-collapse rejection

Two source arms map to overlapping exposed domains without required meet.

Compile-time rejection required.

### Provenance collision

Two independently derived transformed surfaces normalize structurally equal but originate from distinct source arms.

`MappedArmOf.Source` must retain the correct derivation.

## Acceptance gate

C6 is complete when:

```text
mapped route sets are admitted independently
ExposedArm selection uses mapped caller values
Source is provenance only
nonidentity FA works
no Rekey runtime lookup exists
no source preselection exists
```

---

# 15. Phase C7 — Transformation capability and LowerArguments

## Objective

Complete the typed handler-facing transformed mediation capability.

## Primary files

```text
packages/universe/src/callable/dispatch.telos
telos-core/src/heap/interception.rs
telos-core/src/primitive/interception.rs
telos-core/src/vm/interception.rs
telos-core/src/product / pack traversal helpers
research/paper/probes/formal/*
```

## 15.1 Add transformed runtime payload

Prefer an explicit transformed payload rather than overloading plain Invocation state.

Conceptually:

```rust
pub struct TransformationCall {
    pub target: Value,

    pub site_key: RuntimeTypeRef,
    pub exposed_arm_key: RuntimeTypeRef,
    pub source_arm_key: RuntimeTypeRef,

    pub exposed_arguments: Box<[Value]>,

    pub source_surface: RuntimeTypeRef,
    pub exposed_surface: RuntimeTypeRef,

    pub argument_map: RuntimeTypeRef,
    pub result_map: RuntimeTypeRef,

    pub authority: CapturedAuthority,
    pub parent_continuation: Option<ContinuationToken>,
}
```

Shared fields may be factored into a common mediation call structure.

## 15.2 Implement Transformation accessors

Required primitive operations:

```text
arguments
selector
typeArguments
message
continuation
proceed(with:)
forward(to:with:)
lowered(using:)
```

No unconditional zero-argument `proceed()` exists for a general nonidentity `FA`.

## 15.3 Implement typed pack lowering

`Transformation.lowered(using:)` owns pack traversal.

For each source slot type `T`:

```text
input slot type  = FA<T>
mapper call       = lower<T>(...)
output slot type = T
```

The traversal must preserve:

```text
positional order
labels
assigned setter slot
rest-lane kind
rest element ordering
```

No Dynamic intermediate pack is permitted.

## Formal proof obligation

Add:

```text
research/paper/probes/formal/TypedInterceptionLowerArguments.v
```

Prove pack-shape soundness only.

A suitable theorem family:

```text
LOWER-SLOT-TYPE
LOWER-PACK-LABELS
LOWER-PACK-ORDER
LOWER-PACK-REST
LOWER-PACK-ASSIGNED
LOWER-PACK-TYPED
```

Core theorem:

\[
\forall i.\; lower<T_i>(x_i):T_i
\Longrightarrow
lowered(x):P
\]

where:

\[
x : MapPack(P,FA).
\]

Do **not** prove semantic invertibility of `FA`.

## Required fixtures

Test lowering for:

```text
positional arguments
labeled arguments
mixed positional/labeled
positional rest
labeled rest
complete rest
setter assigned value
```

## Acceptance gate

C7 is complete when:

```text
Transformation.arguments : ExposedArm.Arguments
Transformation.proceed    : Source.Arguments -> Source.Result
Transformation.continuation : Proceed<S,Source>
Transformation.lowered preserves complete pack topology
formal LowerArguments pack theorem is checked
```

---

# 16. Phase C8 — generic and rest closure

## Objective

Close the formal/production gap for fixed generic state and symbolic rest interception.

## Primary files

```text
semantic generic inference
route projection
proxy surface plans
vm/proxy.rs
vm/interception.rs
dispatch cache
formal finite bridge
```

## 16.1 Fixed G invariant

The caller boundary fixes one `G`.

That same `G` must appear in:

```text
Site
ExposedArm
SourceArm
Proceed
later target-send generic state
```

No mediation stage re-infers it.

## 16.2 Generic mapping coherence theorem

Add a finite/abstract proof that:

\[
instantiate(map(A,FA,FR),G)
\equiv
map(instantiate(A,G),FA,FR)
\]

for admitted closed map recipes.

This is the required bridge for generic transformed surfaces.

## 16.3 Symbolic rest plan

The surface plan must represent one symbolic rest declaration as one stub.

A rest stub stores:

```text
symbolic rest declaration identity
```

Each call stores:

```text
exact incoming selector
```

The call key must never use a pseudo-selector standing for the rest pattern.

## Required rest fixture

Two selectors enter the same rest declaration:

```text
fetch(_)
fetch(_, cache)
```

Required:

```text
same rest declaration provenance
different Site.Sel
different Arm.Sel
cache does not alias call identities
fixed G preserved
```

## Cache parity

Run each relevant fixture cold and hot.

Cache hits must preserve:

```text
same Site
same selected Arm
same mapped provenance
same site mode
same exact selector
```

## Acceptance gate

C8 is complete when:

```text
generic G fixed once
mapped generic instantiation coherent
symbolic rest stub exists
exact rest selector preserved
cold/hot cache traces agree semantically
```

---

# 17. Phase C9 — escaped Proceed and authority closure

## Objective

Close live-world continuation and explicit-forward authority claims end to end.

## Primary files

```text
packages/universe/src/callable/dispatch.telos
telos-core/src/heap/interception.rs
telos-core/src/vm/interception.rs
telos-core/src/vm/dispatch_world.rs
telos-core/src/primitive/interception.rs
authority modules
formal authority files
```

## 17.1 Source-level Proceed acquisition

`Invocation.continuation` and `Transformation.continuation` must both be callable from Telos source.

## 17.2 Continuation lease

Every escaped Proceed owns a lease representing its retained Arm result contract.

World publication must refuse an update that could produce a value outside that retained result type while the lease is live.

## 17.3 Repeatable activation

A Proceed is zero-or-more call, not one-shot.

Every call receives a fresh correlation token and observes the current compatible world.

## 17.4 Full world fixture

Run:

```text
W0:
  create proxy
  capture continuation
  return from handler

W1:
  publish compatible more-specific implementation
  invoke continuation
  observe W1 implementation
  result remains <: retained Arm.Result

W2:
  attempt incompatible result-widening publication
  publication refused while lease exists

release continuation

retry publication:
  decision made without old lease
```

## 17.5 Explicit-forward deputy rule

`forward(to:)` and `forward(to:with:)` use authority legitimate for the explicit target.

They must not spend hidden-target creator authority.

## Formal proof obligation

Extend the scoped authority model with the explicit-forward confused-deputy lemma.

Required theorem shape:

```text
If forwarding target t is not the hidden target,
the authorization derivation for forward(t)
does not contain the hidden-target creator grant.
```

## Mutation control

Create a mutant that incorrectly passes hidden-target creator authority into explicit forwarding.

The authority fixture must fail under the mutant.

## Acceptance gate

C9 is complete when:

```text
Proceed can escape from real source
Proceed is repeatable
Proceed sees compatible later worlds
incompatible widening publication is refused
lease release is observable
explicit forwarding cannot borrow hidden-target authority
formal deputy lemma is checked
```

---

# 18. Phase C10 — artifact portability

## Objective

Make proxy creation and typed interception source-free executable behavior.

## Primary files

```text
telos-core/src/artifact/project.rs
telos-compiler-artifact/src/executable/prototype.rs
telos-compiler-artifact/src/executable/*
loader/deserializer modules
semantic lowering portable recipes
```

## 18.1 Remove normal `UnportableProxyCreation` limitation

Current package projection rejects proxy creation evidence.

Replace rejection with portable semantic projection.

## 18.2 Portable forms required

Artifacts must be able to represent:

```text
send-site Site evidence recipes
proxy promised source surface
certified proxy entries/routes
stable declared arm identities
handler trait application / requirement identity
FA/FR canonical recipes
mapped-arm source provenance
symbolic rest topology
generated proxy synthesis ABI/version
```

## 18.3 Do not serialize runtime overlay keys

Forbidden artifact payloads include:

```text
RuntimeTypeRef::Overlay
process-local ClassId
process-local DispatchWorld id
raw Method object identity
heap object ids
```

Use stable semantic identities and recipes.

## 18.4 Source-free equivalence protocol

Required sequence:

```text
compile source
run source-backed program
capture normalized trace A

emit artifact
destroy compiler/source-backed VM state

load artifact in fresh VM
run same program
capture normalized trace B

assert A == B
```

Normalize only process-local display identities, never semantic differences.

## Required artifact cases

```text
plain proxy
checked Site proxy
structural S proxy
proxy stack
transforming proxy
nonidentity FA
generic proxy
rest proxy
escaped Proceed
capability attenuation
provenance-collision transformed proxies
```

## Acceptance gate

C10 is complete when:

```text
proxy creation no longer prevents artifact projection
portable semantic recipes reconstruct all required evidence
source-free execution matches source-backed execution
mapped provenance survives round trip
no process-local runtime evidence is serialized
```

---

# 19. Phase C11 — differential, mutation, and opacity evidence

## Objective

Produce research-grade implementation evidence rather than only focused unit tests.

---

## 19.1 Differential dispatch agreement

The differential oracle must distinguish **proxy surface selection** from **target Proceed selection**.

For plain interception:

```text
ReferenceSelect(S, values)
    ==
ProxyCapturedArm
```

and independently:

```text
ReferenceSelect(targetRuntimeSurface, values)
    ==
ProceedSelectedArm
```

These are allowed to differ.

For transformed interception:

```text
ReferenceSelect(
    TransformedSurface(S,FA,FR),
    mappedValues
)
    ==
ExposedArm
```

Then:

```text
MappedSource(ExposedArm)
    ==
SourceArm
```

After lowering:

```text
ReferenceSelect(target, loweredValues)
    ==
ProceedTargetArm
```

subject to:

```text
ProceedTargetArm.Result <: SourceArm.Result
```

---

## 19.2 Generator coverage

Generate route families covering:

```text
linear specificity chains
incomparable domains
explicit meet arms
deep meet lattices
union argument domains
bottom/Never-like domains where meaningful
generic arms
conditional arms
structural surfaces
rest declarations
result covariance
world-compatible publication
mapped argument transforms
mapped result transforms
mapped domain collapse
```

---

## 19.3 Required mutation suite

The production mutation suite must include at least:

```text
M-PROVEN:
  classify checked Site as proven

M-SITE-ARM:
  replace Site with Arm

M-SITE-ROUTE:
  reconstruct Site from broad route instead of caller key

M-G:
  re-infer G inside proxy

M-XFORM-PRESELECT:
  source-select before exposed selection

M-XFORM-SITE:
  bound transformer by FR<Site.Result>

M-XFORM-PROVENANCE:
  reverse-search source arm structurally

M-HANDLER-FROZEN:
  use creation-time frozen method

M-HANDLER-TEXT:
  lookup handler by selector text

M-FINAL:
  bypass handler for final target route

M-PROCEED-ONESHOT:
  invalidate Proceed after one call

M-WORLD-WIDEN:
  accept incompatible publication while lease lives

M-REST-SELECTOR:
  use symbolic rest pattern as call-key selector

M-REFLECT-FORGE:
  create executable evidence from descriptor identity

M-FORWARD-DEPUTY:
  spend hidden creator authority on explicit target
```

Each mutant must be killed by at least one pre-identified fixture.

---

## 19.4 Opacity/security attack suite

Attempt to manufacture or recover authority through:

```text
Invocation constructor access
Proceed constructor access
Transformation constructor access
CallSite / ArmOf / Intercepted user impl
MappedArmOf user impl
TypeDescriptor reconstruction
MethodDescriptor reconstruction
methodFor / family acquisition
Behavior.acquire
DynamicMethod
Message.send
typed perform paths
reflection
serialization
proxy stacking
final routes
root reserved methods
```

Required principle:

> descriptive equality is not executable authority.

A descriptor that names an Arm or requirement must not become a selected-arm capability.

---

## 19.5 Source-audit negative evidence

Add scripts or explicit audited searches proving absence of:

```text
production Rekey references
finality bypass branches
handler selector-text fallback
source-arm preselection before lowering
checked -> Call proof fabrication
artifact serialization of RuntimeTypeRef::Overlay
```

Store these scripts under research probe infrastructure and record their outputs.

## Acceptance gate

C11 is complete when:

```text
dispatch differential passes generated corpus
all central mutants are killed
opacity attack suite passes
source audits prove forbidden paths absent
schema traces satisfy independent manifests
```

---

# 20. Phase C12 — evaluation, performance, novelty, reproducibility

## Objective

Close remaining paper gates G1 and G5–G8 and freeze publishable claims.

## 20.1 Interceptor corpus

Implement representative source examples:

```text
logging/tracing
timing
retry with unchanged result type
memoization/caching
result wrapping
capability attenuation/redaction
one realistic non-join-preserving transform
async/future-like transform only if already supported soundly
```

For each record:

```text
casts
Dynamic use
unsafe operations
reflection
manual arm enumeration
generated boilerplate
```

The key ergonomic claim is that branch-sensitive handlers do not manually enumerate route arms merely to recover result precision.

---

## 20.2 Realistic non-join-preserving transform

In addition to the minimal `Dual<T>` theorem witness, implement one realistic transform with multiple covariant occurrences or another structure for which:

\[
F(R_1 \vee R_2)
\]

contains inhabitants outside:

\[
F(R_1) \vee F(R_2).
\]

This is necessary evidence that the negative theorem matters in practical typed mediation.

---

## 20.3 Performance protocol

Measure at minimum:

```text
direct send
no-op proxy
transformed proxy
two-layer stack
escaped Proceed
generic route
rest route
final target route
checked Dynamic -> proxy
```

Record:

```text
latency distribution
allocation count
bytes allocated
cache warm/cold behavior
world lookup overhead
```

Do not make zero-allocation a correctness gate.

The outcomes are:

```text
TI-E1 achieved:
  report zero-allocation fast path

TI-E1 not achieved but acceptable:
  report allocations honestly and make no zero-allocation claim

performance exceeds preregistered threshold:
  trigger narrowing/kill criterion
```

Freeze thresholds after semantic architecture C0–C10 is stable but before the measurements used for the paper.

---

## 20.4 Novelty gate

Complete primary-source comparison against:

```text
StrongAspectJ / typed aspect calculi
Join Point Interfaces
AspectML
chaperones and impersonators
effect handlers
typed operation-algebra transformations
typed proxy/interposition systems
```

The novelty question is narrowly:

> Is the result that an open runtime-selected overload mediator requires an index separating selected branches up to mapped-result equivalence, together with the Site/Arm/Proceed realization, already established in materially equivalent form?

The paper must narrow if prior work already proves the same result.

---

## 20.5 Reproducibility bundle

Record:

```text
git revision
branch
Rust toolchain
Coq toolchain
Python/model dependencies
generator seeds
benchmark hardware
benchmark commands
formal gate commands
trace commands
artifact hashes
raw trace files
raw benchmark samples
claim ledger
```

Add a top-level research certification command where practical.

---

# 21. Formal proof work

Most of the central metatheory is already checked. New proof work should stay bounded.

## 21.1 Required new formal file

```text
TypedInterceptionLowerArguments.v
```

Required properties:

```text
slotwise typed lowering
label preservation
position preservation
rest topology preservation
assigned setter slot preservation
complete pack result typing
```

---

## 21.2 Required generic extension

Add or extend a theorem showing transformed arm construction commutes with fixed generic instantiation:

\[
instantiate(map(A,FA,FR),G)
\equiv
map(instantiate(A,G),FA,FR).
\]

This closes the generic route-family transformed-surface gap.

---

## 21.3 Required authority extension

Add the explicit-forward confused-deputy theorem.

---

## 21.4 Optional formalization

A source-to-calculus elaboration theorem is valuable but not required for the current paper.

Do not block publication closure on:

```text
formal Rust semantics
full semantic checker formalization
full artifact loader proof
full Telos effects calculus
```

---

# 22. Production construction correspondence contract

Create or update a dedicated implementation-correspondence document containing one row per construction invariant.

Recommended table:

| Invariant | Compiler/lowering origin | Artifact field | Runtime constructor | Trace field | Test | Mutant |
|---|---|---|---|---|---|---|
| SITE-1 exact Site | send-site evidence | portable site recipe | dispatch context | Site | checked/proven Site tests | M-SITE-ARM |
| SITE-2 explicit mode | boundary classification | site role | dispatch context | `site_mode` | TI-P5C | M-PROVEN |
| OP-1 selector equality | call key | stable selector | mediation call | selector fields | rest tests | M-REST-SELECTOR |
| OP-2 G equality | caller generic state | generic recipe | mediation call | G fields | generic tests | M-G |
| ARM-1 selected from S | surface plan | route arms | proxy selection | Arm id | structural S test | target-selection mutant |
| XFORM-1 exposed selection | mapped plan | mapped routes | transform capture | ExposedArm | nonidentity FA | M-XFORM-PRESELECT |
| XFORM-2 provenance | map derivation | source-arm ref | transformation call | SourceArm | collision test | M-XFORM-PROVENANCE |
| HANDLER-1 live requirement | creation proof | requirement id | live trait send | handler world | override test | M-HANDLER-FROZEN |
| PROCEED-2 live reselection | retained Arm | continuation recipe | ordinary send | continuation/world | W1 test | M-PROCEED-ONESHOT |
| AUTH-1 forwarding | authority typing | none/authority recipe | forward activation | authority audit | deputy test | M-FORWARD-DEPUTY |

This document is the bridge between formal theorem names and production source locations.

---

# 23. Test architecture

## 23.1 Red-before-green discipline

Before implementing each remaining production slice, add the failing or ignored fixture with the exact requirement identifier.

Do not accept "fixture fails to compile" as evidence for runtime behavior unless compile-time rejection is the intended property.

Forbidden pattern:

```rust
if let Ok(program) = compile(source) {
    run(program);
}
```

Required patterns:

```rust
let program = compile(source)
    .expect("fixture must compile before runtime property is tested");
```

or:

```rust
let error = compile(source)
    .expect_err("fixture is specifically a compile-time rejection case");
assert_diagnostic(error, EXPECTED_CODE);
```

---

## 23.2 Minimum named fixture matrix

| Fixture | Primary obligation |
|---|---|
| direct Dynamic wrong result | DSP-RESULT-EXPECTS |
| checked Dynamic through proxy | TI-P5C |
| checked Arm result not subtype of Site result | TI-P5C |
| proven Site pack differs from Arm pack | TI-P1 |
| structural S ignores target-only narrow arm | PROXY-ONE-SURFACE |
| Proceed later selects target-only narrow arm | TI-P3 |
| live subclass handler override | TI-P4 |
| same-name handler impersonation | handler opacity |
| identity-FA transformed selection | TI-P2 |
| nonidentity-FA transform | XFORM-NO-SOURCE-PRESELECT |
| mixed mapped result rejected | TI-N1 production |
| FA collapses route domains | XFORM-ADMITTED |
| mapped provenance collision | MappedArmOf |
| two exact selectors through one rest stub | TI-P9 |
| fixed G through transform and Proceed | generic extension |
| compatible W1 escaped Proceed | TI-P8 |
| incompatible W2 publication | TI-P8 |
| source-free artifact equivalence | G4/G8 |
| final route still mediated | TI-P10 |
| explicit forward no deputy | TI-P11 authority |

---

# 24. Trace and oracle requirements

Schema 3 already captures most of the required semantic fields. Prefer extending the producer over inventing a new schema revision unless genuinely necessary.

## Plain event

Required:

```text
event id
site mode
Site surface
Site selector
Site G
Site Arguments
Site Result
Arm stable identity
Arm Arguments
Arm Result
continuation parent token
handler world generation
result boundary
delivery outcome
```

## Transformed event

Additionally:

```text
ExposedArm stable identity
ExposedArm Arguments
ExposedArm Result
SourceArm stable identity
SourceArm Arguments
SourceArm Result
FA identity
FR identity
mapped provenance identity
```

The oracle must check:

```text
Site.Sel == ExposedArm.Sel == SourceArm.Sel
Site.G   == ExposedArm.G   == SourceArm.G

ExposedArm.Arguments
  == MapPack(SourceArm.Arguments,FA)

ExposedArm.Result
  == FR<SourceArm.Result>
```

Expected results come from independent manifests, not from replaying production logic inside the oracle.

---

# 25. Claim-ledger amendments

Split coarse production rows into independently auditable subclaims.

## TI-P1

```text
TI-P1a Site exactness
TI-P1b selector equality
TI-P1c fixed G equality
TI-P1d actual S-arm selection
TI-P1e caller/arm argument separation
TI-P1f proven result refinement
```

## TI-P2

```text
TI-P2a transformed route admitted
TI-P2b exposed arm selected
TI-P2c source provenance retained
TI-P2d argument-map correspondence
TI-P2e result-map correspondence
TI-P2f no source preselection
TI-P2g no Rekey lookup
```

## TI-P5C

```text
TI-P5C-a checked Site not Call
TI-P5C-b no Arm <: Site fabrication
TI-P5C-c valid checked result accepted
TI-P5C-d invalid checked result rejected
TI-P5C-e proven Site never boundary-rejected
```

## TI-P8

```text
TI-P8a continuation source-acquirable
TI-P8b repeatable
TI-P8c compatible later world observed
TI-P8d incompatible widening publication rejected
TI-P8e lease release removes dependency
```

Do not promote the parent claim unless every required child claim is closed.

---

# 26. CI gates

Add dedicated research/production gates rather than relying only on broad test suites.

Recommended jobs:

```text
typed-interception-formal
typed-interception-model
typed-interception-universe-parity
typed-interception-production
typed-interception-trace
typed-interception-differential
typed-interception-mutations
typed-interception-opacity
typed-interception-artifact
typed-interception-reproducibility
```

Performance should normally be scheduled/manual unless the repository has stable benchmark workers.

---

# 27. Universe parity audit

Add a machine-readable audit verifying canonical compiler-owned declarations:

```text
CallSite
Call
ArmOf
Intercepted
MappedArmOf
Invocation
Proceed
Transformation
Intercept
TransformSend
LowerArguments
```

and their expected generic/conformance structure.

After migration, executable semantic identities for `Rekey` must be absent.

Also verify generated Universe artifacts are fresh against source.

---

# 28. Source/artifact freshness gate

The final research certification must regenerate compiler-owned/generated artifacts and verify no diff.

Examples:

```bash
# project-specific generation commands here
git diff --exit-code artifacts/universe.telosc
git diff --exit-code telos-native-surface/src/generated.rs
```

Use the repository's actual canonical generation commands.

The important requirement is:

> the research run must execute the same Universe surface that the source tree claims to define.

---

# 29. Phase-by-phase commit strategy

A safe implementation sequence is:

## C0 commits

```text
C0.1 CallSite / ArmOf hierarchy
C0.2 Invocation / Proceed source migration
C0.3 Transformation / TransformSend source migration
C0.4 Proxy explicit S migration
C0.5 remove executable Rekey declarations
C0.6 regenerate Universe/native metadata
```

## C1 commits

```text
C1.1 runtime dispatch role enum
C1.2 semantic Pack representation for Arm.Arguments
C1.3 CallSite/ArmOf conformance derivation
C1.4 full associated projection reduction
C1.5 mapped provenance runtime type support
C1.6 delete RuntimeResultRekeyWitness
```

## C2 commits

```text
C2.1 executable Site evidence lowering
C2.2 dispatch-site transport
C2.3 shared result-boundary finalizer
C2.4 direct Dynamic correction
C2.5 checked proxy correction
C2.6 lazy Message from Site
```

## C3/C4 commits

```text
C3.1 portable certified surface-plan model
C3.2 plain proxy synthesis from S
C3.3 structural S selection
C3.4 symbolic rest entries
C4.1 rewrite interception capture around selected S arm
C4.2 trace exact Site/Arm
C4.3 plain production oracle pass
```

## C5 commits

```text
C5.1 retain stable handler requirement identity
C5.2 route production delivery through live requirement send
C5.3 remove production Lookup path
C5.4 live override and impersonation fixtures
```

## C6/C7 commits

```text
C6.1 transformed route derivation
C6.2 transformed route admission
C6.3 mapped provenance in surface plan
C6.4 exposed-arm selection
C6.5 delete remaining Rekey runtime path
C7.1 Transformation runtime payload
C7.2 Transformation primitives
C7.3 typed LowerArguments pack traversal
C7.4 formal LowerArguments theorem
```

## C8/C9 commits

```text
C8.1 fixed-G transformed correspondence
C8.2 symbolic rest exact-selector closure
C8.3 cache semantic parity
C9.1 source-level continuation acquisition
C9.2 world lease end-to-end
C9.3 explicit-forward authority formal/production closure
```

## C10+ commits

```text
C10.1 portable proxy creation schema
C10.2 artifact loader reconstruction
C10.3 source-free equivalence suite
C11.1 generative differential
C11.2 mutation controls
C11.3 opacity attacks
C12.1 evaluation corpus
C12.2 performance protocol
C12.3 novelty review
C12.4 reproducibility freeze
```

Do not squash evidence-bearing checkpoint commits if research reproducibility depends on their identities.

---

# 30. Definition of full implementation closure

Typed interception is production-closed only when all of the following hold.

## Semantic/API parity

```text
[ ] CallSite exists in executable Universe
[ ] Call refines CallSite
[ ] ArmOf exists
[ ] Intercepted refines ArmOf
[ ] MappedArmOf exists
[ ] Proceed requires ArmOf
[ ] Invocation accepts checked CallSite
[ ] Transformation exists
[ ] TransformSend<S,FA,FR> exists
[ ] Proxy uses explicit promised S
[ ] transforming Proxy uses S/T/FA/FR
[ ] executable Rekey semantics are gone
```

## Runtime evidence fidelity

```text
[ ] proven/checked/declared-arm/selected-arm roles are explicit
[ ] role semantics are not encoded by one boolean
[ ] Arm.Arguments is a proper Pack type
[ ] Site.Sel reduces
[ ] Site.Generics reduces
[ ] Site.Arguments reduces
[ ] Site.Result reduces
[ ] MappedArmOf.Source reduces
```

## Caller boundary

```text
[ ] exact caller Site survives ordinary dispatch
[ ] direct Dynamic result expectation is enforced
[ ] checked Site is never silently promoted to Call
[ ] checked boundary performs final result validation
[ ] proven path does not incur unnecessary checked result test
```

## Plain proxy

```text
[ ] proxy shape derives from S
[ ] interception Arm selected from S
[ ] structural S does not fall back to target class
[ ] target-only narrow arm appears only during Proceed
[ ] final routes remain mediated
[ ] stack semantics preserve layer-local Site/Arm
```

## Live handler

```text
[ ] exact trait requirement retained at creation
[ ] live current-world requirement dispatch per send
[ ] same-name ordinary method cannot impersonate requirement
[ ] no production selector-text fallback
```

## Transformation

```text
[ ] transformed route sets independently admitted
[ ] ExposedArm selected in transformed surface
[ ] Source obtained only from MappedArmOf
[ ] nonidentity FA works
[ ] no source preselection
[ ] no Rekey runtime lookup
[ ] Transformation capability is source-usable
[ ] LowerArguments pack traversal is typed
```

## Generic/rest

```text
[ ] one fixed G preserved end to end
[ ] generic mapped instantiation theorem checked
[ ] one symbolic rest stub per declaration
[ ] exact incoming selector retained
[ ] cache preserves same semantic evidence
```

## World/authority

```text
[ ] Proceed is repeatable
[ ] Proceed can escape
[ ] compatible later worlds are observed
[ ] incompatible publication is rejected while lease lives
[ ] lease release removes old dependency
[ ] explicit forwarding never borrows hidden-target creator authority
```

## Artifact

```text
[ ] proxy creation portable
[ ] send-site Site evidence portable
[ ] mapped provenance portable
[ ] rest topology portable
[ ] runtime overlay identities not serialized
[ ] source-free execution matches source-backed execution
```

## Research evidence

```text
[ ] formal gates pass
[ ] LowerArguments proof passes
[ ] generic transformed proof extension passes
[ ] authority deputy lemma passes
[ ] schema trace oracle passes
[ ] differential generator passes
[ ] all required mutants are killed
[ ] opacity attack suite passes
[ ] source audits prove forbidden paths absent
[ ] performance protocol executed
[ ] evaluation corpus complete
[ ] novelty gate complete
[ ] reproducibility bundle frozen
[ ] claim ledger contains no unsupported promotion
```

---

# 31. Publishable result requirements

The manuscript may claim the central result only after implementation evidence supports the same semantic distinctions used by the theorem.

The core claim should remain approximately:

> For open runtime-selected overload families, a result-transforming mediator with full branch authority cannot in general be typed solely by the caller's static call site. Site-only typing is sound at an exact route result precisely when the result transformation preserves the route-derived finite join; otherwise any fully static, branch-sound, full-authority handler index must distinguish selected arms up to mapped-result equivalence. Arm-indexed interception realizes this requirement, while the mediation semantics preserves caller contracts across ordinary selection, transformed exposed-arm selection, continuation reselection, stacking, and compatible world evolution.

The paper must explicitly distinguish:

```text
mechanized calculus soundness
mechanized finite dispatch instantiation
validated Telos construction correspondence
scoped authority theorem/evidence
```

It must not imply mechanically verified Rust implementation correctness.

---

# 32. Final architectural rule

The implementation should be reviewed against one final rule:

> **Typed interception is not proxy-specific metadata layered over dispatch. It is a consumer of Telos's ordinary typed dispatch evidence algebra.**

A healthy final implementation has:

```text
one Site model
one Arm model
one route-selection kernel
one generic-fixing model
one checked-boundary model
one live trait-requirement dispatch model
one world-compatibility model
one portable semantic recipe model
```

and typed interception composes those pieces.

Any design that introduces a second proxy-only concept for one of these should be presumed suspect until shown necessary.

---

# 33. Recommended immediate implementation start

The first implementation agent should begin at C0 and stop before runtime transformation.

The first deliverable should contain:

```text
1. executable CallSite / Call / ArmOf / Intercepted hierarchy;
2. MappedArmOf declaration;
3. migrated Invocation;
4. migrated Proceed;
5. Transformation and LowerArguments declarations;
6. migrated TransformSend<S,FA,FR>;
7. explicit-S Proxy signatures;
8. removal of executable Rekey source declarations;
9. regenerated Universe/native metadata;
10. compile-time/source-level fixtures proving the new hierarchy.
```

Only after that gate is green should C1 refactor runtime keys.

That ordering is deliberately conservative: it forces every subsequent runtime change to target the ratified language surface rather than another transitional compatibility layer.
