# ATTR001.C1.P7 — Revised Luna Patch-Grade Implementation Plan

> Historical planning/evidence. Relocated 2026-11-30; original status labels below are historical, not current architecture authority.
## Attribute Artifact Authority, Relocation, Incremental Equivalence, Runtime Hardening, and Release Certification

**Program:** ATTR001 — Attributes  
**Cycle:** C1  
**Plan:** P7  
**Title:** Attribute Artifact Authority, Relocation, Incremental Equivalence, Runtime Hardening, and Release Certification  
**Status:** PROPOSED / EXECUTABLE AFTER BASELINE RE-PIN  
**Branch:** `feat-attributes`  
**Baseline branch relation observed:** 163 commits ahead of `next`, 0 behind  
**Latest audited implementation baseline:** `0b5707b0662b63870e929f7e7c30eb91e0261b6c`  
**Supersedes planning assumptions prepared against:** `bd3a8250c04a1add674a6403e83ce35147cf211c`  
**Planner grade:** Luna patch-grade  
**Primary outcome:** Make the already-working source/runtime attribute model equally authoritative and behaviorally equivalent across compiler artifacts, semantic artifact import, executable artifact load/materialization, incremental query reuse, reflection, deterministic serialization, and release certification.

---

# 0. Executor Contract

This plan is an implementation contract, not a retrospective description and not a license to redesign the attribute system.

The implementation agent must work against the live `feat-attributes` branch, re-pin the exact HEAD before editing, inspect intervening changes, preserve unrelated user work, and treat the current normative attribute specifications and the current `CHECKPOINT.md` as authority where they supersede stale historical plan prose.

## 0.1 Fixed architectural decisions

The following decisions are **FIXED** for this plan:

1. `AttributePublicationProduct` remains the canonical semantic authority for declaration-scoped attribute behavior.
2. `.telosc` persists semantic publication and **pending executable recipes**, not live runtime consequences.
3. `SectionKind::Attributes` / `AttributeArtifactSectionV1` is the single container authority for both:
  - semantic attribute publication;
  - optional executable attribute recipes.
4. Attribute-bearing artifacts fail closed if their authoritative `ATTRIBUTES` section is absent, malformed, inconsistent, or unsupported.
5. Attribute import must **never replay privileged attribute hooks**.
6. Executable import must reconstruct the same pending lowering structures consumed by source execution rather than create an artifact-specific parallel runtime.
7. Hidden-slot artifacts persist semantic identity plus `reservation_ordinal`, **never physical offsets**.
8. `MethodAttributeChain::Ready`, `StorageCell`, live VM objects, activation tokens, invocation frames, runtime environment IDs, and heap handles are never serialized.
9. Physical `StorageRepresentation<T>` remains an implementation detail; reflection, equality, hashing, decomposition, and patterns observe logical `T`.
10. Attribute effects do not alter canonical route, callable, declaration, or structural type identity.
11. `finish()` remains fail-closed when executable attribute authority is produced but the caller has not arranged transport.
12. `install_executable_attribute_lowering()` remains fail-closed until the complete relocation/install path exists. Do not weaken this guard incrementally.
13. V14 wire behavior remains immutable. Proven send-site contracts belong to executable schema V15.
14. Dynamic declaration mediation retains compiler-owned `S` and compiler-owned `Site`; only `Arm` is selected dynamically.
15. Artifact validation must establish authority **before** VM mutation.
16. Runtime installers must consume validator-certified recipes; they must not perform source reconstruction or semantic guessing.

## 0.2 Mechanically flexible decisions

The executor may choose:

- private helper names;
- exact helper decomposition;
- local visitor/iterator APIs;
- whether semantic/executable attribute section merging lives in `telos-core` or behind a small `telos-compiler-artifact` helper;
- exact test fixture placement;
- exact cache container types;
- exact internal representation of the `LayoutSlot.getOrInit` initialization claim;
- internal transaction types used to stage relocation before publication.

These choices may not change the public semantic outcomes or authority boundaries specified below.

## 0.3 Stop-and-consult conditions

Stop rather than improvising if implementation appears to require any of the following:

- changing the public attribute language or privileged protocol model;
- replaying an attribute hook during artifact load;
- storing runtime heap identity in an artifact;
- serializing physical hidden-slot offsets;
- mutating V14 encoding;
- changing P5 logical/physical semantics;
- adding attribute effects to canonical callable/type structural fingerprints;
- accepting a runtime-derived `Site` where compiler authority is expected;
- allowing executable attribute validation to proceed without semantic publication authority;
- loading a malformed or incomplete attribute artifact by silently ignoring its unknown data;
- resolving call evidence by type-name equality or other non-canonical identity shortcuts.

---

# 1. Goal Description

ATTR001 has crossed the architectural threshold where most language and runtime semantics are implemented and usable from source. P2 implementation/provision chains, P3 dynamic mediation, P4 hidden state, P4.2 registration, P5 physical storage representation, semantic `AttributePublication`, `.telosc` attribute wire DTOs, and reflection machinery are substantial implementations rather than prototypes.

The remaining problem is **durability of authority**.

Today the source compiler can create attribute behavior which the artifact pipeline cannot yet transport and reconstruct end-to-end. The implementation intentionally fails closed at that boundary:

```text
source program
    ↓
semantic AttributePublication
    ↓
runtime lowering
    ↓
ExecutableImageCapture
    ├── ExecutableImageV1
    └── PortableExecutableAttributeSectionV1
            ↓
       finish_with_attributes()
            ↓
            ╳   not integrated into ordinary .telosc package/Universe pipeline
            ↓
AttributeArtifactSectionV1
            ↓
            ╳   not staged/imported throughout normal load path
            ↓
ValidatedExecutableImage::with_attributes(...)
            ↓
            ╳   not connected by normal package/Universe admission
            ↓
ExecutableMaterializer
            ↓
install_executable_attribute_lowering()
            ↓
            ╳   intentionally rejects attribute-bearing executable images
```

This means ATTR001 currently has an asymmetry:

```text
Path A — clean source compilation/execution      strong
Path B — incremental source compilation          substantial
Path C — source-free semantic artifact           incomplete for AttributePublication reuse
Path D — source-free executable artifact         intentionally blocked
```

P7 closes that asymmetry.

The target equation is:

```text
A = B = C = D
```

for every observable attribute semantic:

- application identity;
- configuration;
- implementation transforms;
- providers;
- dynamic mediation;
- `proceed`;
- forwarding;
- inherited/class-wide mediation;
- hidden state;
- registration;
- physical representation with logical observation;
- reflection and provenance;
- generic specialization;
- open Pack/rest behavior;
- bilateral dispatch;
- artifact fingerprinting.

P7 is therefore not primarily a "serialization feature." It is the point where Telos proves that attribute semantics are **compiler authority rather than an accidental consequence of having source available**.

---

# 2. Why This Implementation Is Significant

Without this closure, Telos can compile and execute sophisticated attributed programs from source but cannot safely treat the resulting compiler artifacts as interchangeable authority.

That blocks or weakens:

- source-free package execution;
- package artifact distribution;
- artifact-only dependency composition;
- Universe artifact closure;
- incremental reuse of canonical attribute publication products;
- deterministic reproducible builds for attributed packages;
- trustworthy reflection from artifact-loaded programs;
- use of attributes in standard-library packages that must operate normally when distributed precompiled;
- final removal of development-only fail-closed guards;
- promotion of ATTR001 from `docs/spec/next/attributes`.

The implementation must therefore preserve a stronger property than "the bytes decode":

> An artifact-loaded attributed program must behave as though the compiler had just produced the same canonical semantic publication and pending runtime lowering from source, without replaying compilation hooks and without trusting serialized runtime consequences.

---

# 3. Audit Integration — Current Implementation State

## 3.1 Completed foundations: do not reimplement

The following have advanced substantially beyond the original P7 plan and should be treated as baseline.

| Area | Current state | Plan treatment |
|---|---|---|
| Attribute syntax / semantic identity | Mature | Out of scope |
| Static attribute staging | Mature | Out of scope |
| Declaration transactions | Mature | Out of scope |
| P2 implementation/provision | Source-runtime complete for supported callable lanes | Preserve |
| P3 dynamic mediation | Substantial / operational | Only close residual `Site` authority |
| P4 hidden `LayoutSlot` | Operational | Persist/materialize correctly |
| P4.2 registration | Operational | Persist/materialize correctly |
| P5 `StorageRepresentation<T>` | Source-runtime complete | Persist/materialize correctly |
| Reflection provenance | Substantially implemented | Artifact-equivalence/caching only |
| Generic logical type reflection | Implemented fail-closed | Preserve |
| Attribute wire DTO | Implemented | Integrate |
| `AttributeSectionLimitsV1` accounting | Implemented | Preserve/test |
| `ATTRIBUTE_PUBLICATION` capability | Implemented | Wire into builders/loaders |
| Capability/section mismatch rejection | Implemented at container layer | Preserve/test |
| Semantic attribute import | Substantial | Integrate into normal artifact path |
| Executable attribute capture | Substantial | Transport it |
| Hidden inherited offset projection | Fixed | Preserve/test |
| V14/V15 executable compatibility | Fixed | Preserve/test |
| `finish()` fail-closed | Implemented | Preserve |
| `ValidatedExecutableImage::with_attributes` | Implemented | Connect |
| Executable materialization guard | Fail-closed | Replace only when complete |

## 3.2 Focused verification already obtained

The previous implementation slice established:

```text
cargo test -p telos-compiler-artifact \
  --test executable_image_codec_test executable_schema_
    => 7 passed

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo check -p telos-core --lib
    => passed

git diff --check
    => passed
```

This covers the V14/V15 executable schema regression and core compilation at that implementation point.

These are baseline gates, **not P7 completion evidence**.

## 3.3 Remaining release blockers

### P0/P1 — artifact transport authority

Current package compiler projection emits:

```text
MODULE_WORLD
SEMANTIC_WORLD
QUERY_IMAGE
METADATA
[PRESENTATION]
[TEST_CATALOG]
```

but not:

```text
ATTRIBUTES
```

`PackageProjection` currently contains no attribute section.

`build_container()` currently sets only ordinary compiler capabilities and does not set `ATTRIBUTE_PUBLICATION`.

This is the first hard P7 blocker.

### P0/P1 — full executable artifact merging

`capture_package_executable()` currently ends in:

```rust
let image = capture.finish(vm, &source)?;
StagedExecutableSectionV1::from_image(&image)
```

even though the capture machinery now exposes `finish_with_attributes()`.

Consequently the normal full-package pipeline cannot transport:

```text
PortableExecutableAttributeSectionV1
```

The same architectural gap exists for canonical Universe executable construction.

### P0/P1 — staging and decoding

`StagedCompilerSections` currently has:

```rust
pub module_world: &'a [u8],
pub semantic_world: &'a [u8],
pub query_image: &'a [u8],
pub metadata: &'a [u8],
pub executable: Option<&'a [u8]>,
```

and no `attributes`.

`StagedTeloscCompilerWire` similarly carries module/semantic/query products but no decoded `AttributeArtifactSectionV1`.

Thus the normal compiler artifact load path currently cannot pass attribute authority into semantic reconstruction or executable admission.

### P0 — executable relocation/materialization

`ExecutableMaterializer::install()` intentionally executes:

```rust
self.install_executable_attribute_lowering()?;
```

before class authority installation.

That method currently rejects any non-empty executable attribute payload.

This is correct safety behavior today and must remain until relocation is complete.

### P1 — executable validation authority completeness

`validate_executable_attribute_section()` exists and already performs meaningful structural checks, but must be strengthened before it becomes the trust boundary for arbitrary `.telosc` bytes.

The remaining validation must cover exact relationships between:

- semantic publication;
- applications;
- effects;
- executable chains;
- callable targets;
- call evidence;
- protocol witnesses;
- forward recipes;
- storage targets;
- representations;
- registrations;
- reflection rows;
- executable semantic-pool references.

### P1 — executable call-evidence persistence

The wire format explicitly carries:

```rust
PortableExecutableCallEvidenceV1 {
    type_bindings,
    conformance_slots,
}
```

but executable capture has historically projected empty evidence in several attribute recipes.

The finalized artifact authority must not preserve a semantically meaningful field as `{}` merely because source runtime lowering already had the information elsewhere.

P7 must settle this decisively:

> Preserve the actual compiler-certified `StagedCallEvidence` in executable recipes and validate/relocate it.

Do not redefine the field as decorative metadata.

### P1 — `AttributePublication` query-product reconstruction

`query_product_import.rs` reconstructs structural query families, but `ImportedReadyQueryProduct` currently has no dependency list and publication currently calls:

```rust
std::iter::empty()
```

for every imported product.

`SemanticProduct::AttributePublication` is not reconstructed as a ready query product.

Thus artifact import can reconstruct semantic attribute information without yet making the corresponding incremental query result authoritative and reusable.

### P1 — residual P3 `Site` authority

The V15 compiler-proven caller contract exists for ordinary proven send sites.

However bilateral projected send sites still have paths equivalent to:

```rust
ExecutableSendSite::Proven {
    caller_surface: ...,
    caller_contract: None,
}
```

and dynamic declaration mediation can fall back to reconstructing `Site` from runtime route candidates.

That violates the final semantic rule:

```text
S     = compiler-owned
Site  = compiler-owned
Arm   = runtime-selected
```

This must be closed before artifact equivalence can be claimed.

### P1 — `LayoutSlot.getOrInit` reentrancy

The runtime currently distinguishes uninitialized vs initialized hidden slots, but not an explicit in-flight initialization state.

Recursive initialization of the same `(receiver, slot)` can therefore re-enter initialization.

Final hardening requires:

```text
UNINITIALIZED
    ↓ claim
INITIALIZING
    ↓ success
INITIALIZED
```

with deterministic reentrant failure and cleanup on abnormal transfer.

### P2 — hot-path performance

Correctness currently permits avoidable repeated work:

- attributed sends can repeatedly flatten immutable method-chain topology;
- hidden-slot access can repeatedly resolve `(application, key)` against layout maps;
- reflection may rebuild immutable descriptor structures repeatedly.

These do not block initial artifact integration, but they are part of the ATTR001 final performance contract.

---

# 4. Completion Requirements

## R1 — Single durable attribute authority

All semantic and executable attribute persistence must travel through:

```rust
AttributeArtifactSectionV1 {
    semantic_modules: Vec<PortableModuleAttributeSemanticV1>,
    executable: Option<PortableExecutableAttributeSectionV1>,
}
```

No second competing attribute artifact format may be introduced.

## R2 — Capability/section equivalence

For every emitted `.telosc`:

```text
ATTRIBUTE_PUBLICATION capability
    ⇔
SectionKind::Attributes exists
```

when attribute authority is present.

If the capability is set, `ATTRIBUTES` is required.

If the section exists without capability declaration, reject.

## R3 — Compiler-only artifacts carry semantic attribute authority

A package may need attribute publication for downstream compilation even when no executable section is requested.

Therefore semantic `ATTRIBUTES` emission belongs to the compiler-artifact build, not only the full executable build.

## R4 — Full executable builds merge, never replace

The executable build extends the compiler-produced attribute section:

```text
semantic_modules
    +
executable recipes
    =
one AttributeArtifactSectionV1
```

It must not construct a disconnected second semantic projection.

## R5 — Semantic import precedes executable validation

Executable recipes reference semantic identities and must be validated against imported publication authority.

Required load order:

```text
container structural validation
    ↓
decode compiler sections
    ↓
decode ATTRIBUTES
    ↓
import semantic world
    ↓
import semantic attribute publication
    ↓
publish/construct semantic snapshot generation
    ↓
validate executable image
    ↓
validate executable attribute recipes against imported publication
    ↓
materialize
```

## R6 — No hook replay

Artifact load reconstructs frozen publication and pending runtime recipes.

It never executes:

```text
layout(...)
implementation(...)
dynamic(...)
registration(...)
```

attribute hooks.

## R7 — Exact evidence persistence

Executable attribute recipes containing call evidence must receive the actual compiler-certified evidence.

No systematic empty-evidence serialization is allowed.

## R8 — Validation before mutation

No attribute-bearing executable recipe may mutate the VM until all executable attribute authority has been structurally and semantically validated.

## R9 — Owner-local hidden layouts

A class artifact records only hidden slots reserved by that declaration.

Inherited slots contribute through parent layout totals, not duplicated child map entries.

## R10 — Physical offsets are recomputed

Artifact payload contains:

```text
application
key
reservation_ordinal
```

and never trusts a serialized slot offset.

## R11 — Pending method chains reconstruct source-equivalent lowering

Artifact load reconstructs:

```text
AttributeExecutableChainLoweringSpec
MethodAttributeChain::Pending(...)
```

or the exact current equivalent.

It does not persist or synthesize `Ready` runtime chains.

## R12 — P5 artifact recipes remain logical/physical coherent

Every represented storage recipe must validate:

- application;
- storage owner;
- logical target;
- `Physical`;
- protocol witnesses;
- call evidence;
- module ownership.

## R13 — Registration remains atomic and non-invocation authority

Registration recipes are relocated before initializers require them and published through the existing registration lifecycle.

They must not become arbitrary callable invocation authority merely because they are serialized.

## R14 — Reflection remains descriptive

Artifact reflection rows must reproduce source reflection provenance but never grant hidden runtime capabilities.

## R15 — Imported `AttributePublication` is a real query product

Artifact import must publish:

```rust
SemanticProduct::AttributePublication(...)
```

with its correct dependencies and fingerprints.

## R16 — Exact `Site`

User-program declaration mediation may not reconstruct compiler `Site` from the runtime receiver route.

`Proven` without an exact compiler contract must be rejected for dynamic declaration mediation.

## R17 — Reentrant hidden initialization is deterministic

The same receiver/hidden-slot pair may have at most one active initializer.

## R18 — Cold / incremental / semantic artifact / executable artifact equivalence

All four paths must have identical observable semantics.

## R19 — Determinism

Equivalent source must produce byte-identical attribute sections and whole artifacts independent of:

- build directory;
- heap address;
- allocation order;
- `ObjRef`;
- `TypeId`;
- runtime environment IDs;
- `HashMap` iteration order;
- filesystem path;
- process identity;
- source-machine accidents.

## R20 — Undecorated dispatch remains zero-cost with respect to attributes

An undecorated send must not perform:

- attribute publication lookup;
- attribute-chain flattening;
- attribute reflection construction;
- hidden-slot resolution.

---

# 5. Core Invariants

## I1 — Publication invariant

For a declaration `D`:

```text
source frozen publication(D)
=
imported semantic publication(D)
```

modulo native identity relocation.

## I2 — Product fingerprint invariant

For every imported publication:

```text
stored product_fingerprint
=
recomputed AttributePublicationProduct fingerprint
```

before publication into `SemanticDb`.

## I3 — Dependency invariant

A reusable imported `AttributePublication` root is valid only if every declared dependency is:

- present;
- relocated;
- fingerprint-valid;
- part of the imported closed dependency graph.

## I4 — Semantic/executable agreement invariant

An executable attribute application must correspond to a semantic publication application with compatible owner, application identity, effect category, and target.

## I5 — Hidden-slot invariant

For declaration `D`:

```text
own hidden physical offset
=
parent total field_count
+ own ordinary field count
+ reservation_ordinal
```

with bounds checking.

## I6 — No inherited duplication invariant

`ClassLayout.hidden_attribute_slots` contains declaration-owned hidden slot entries only.

## I7 — Method-chain identity invariant

For every portable method-chain row:

```text
constant_id
→ Method constant
→ canonical callable
→ chain.target
```

must identify the same callable authority.

## I8 — Provider invariant

`AttributeProvided` method body kind requires exactly the corresponding provider chain body authority.

A provided method without provider authority is rejected.

## I9 — Evidence invariant

Every executable evidence binding must resolve under the chain's canonical generic/conformance layout.

## I10 — Witness invariant

Every protocol witness recipe must correspond to the expected privileged protocol requirement and must resolve through certified conformance authority.

## I11 — Representation invariant

For represented storage:

```text
logical T
+
physical P
+
StorageRepresentation<T> witness
+
storage target
```

must agree with the source publication.

## I12 — Registration invariant

A portable registration row belongs to its declared module and to an application whose publication records a registration effect.

## I13 — Reflection invariant

Reflection rows describe existing canonical declaration/member/component/callable identities.

They cannot invent new semantic owners.

## I14 — `S` / `Site` / `Arm` invariant

```text
S     — static compiler caller surface
Site  — static compiler site contract
Arm   — selected runtime route arm
```

Neither `S` nor `Site` may be derived from `Arm` after dispatch.

## I15 — Artifact materialization invariant

Materialization must not perform semantic analysis that requires source.

All required decisions must already exist in validated portable authority.

## I16 — Initialization-order invariant

Attribute lowerings needed by module initialization must be installed before the initializer executes.

## I17 — Registration publication invariant

Registration publication occurs through the existing module-initialization success boundary.

A failing initializer cannot leave partially published registrations.

## I18 — `getOrInit` cleanup invariant

Every exit from `INITIALIZING`, including raise/NLR/decline/error, either:

- publishes the initialized value and clears the claim; or
- leaves the slot uninitialized and clears the claim.

No poisoned claim survives.

## I19 — Structural identity invariant

Behavior-only attributes do not perturb unrelated route/type/callable structural identities.

## I20 — No silent degradation invariant

When authoritative attribute data is expected but unavailable or inconsistent:

```text
reject
```

never:

```text
invent default / ignore / degrade to RuntimeRetained / Top / empty evidence
```

---

# 6. Target Architecture

```text
                       SOURCE BUILD
                           │
                           ▼
                  SemanticSnapshot
                           │
                 AttributePublication
                           │
                ┌──────────┴───────────┐
                │                      │
                ▼                      ▼
        compiler semantic export   runtime lowering
                │                      │
                ▼                      ▼
 PortableModuleAttributeSemantic   executable capture
                │                      │
                │                      ▼
                │           PortableExecutableAttributeSection
                │                      │
                └──────────┬───────────┘
                           ▼
              AttributeArtifactSectionV1
                           │
                           ▼
                    ATTRIBUTES section
                           │
                           ▼
                       .telosc
                           │
        ┌──────────────────┴──────────────────┐
        │                                     │
        ▼                                     ▼
semantic import                       executable validation
        │                                     │
AttributePublicationProduct           │
        │                                     │
SemanticDb / snapshot ───────────────► │
                                              ▼
                                     validated recipes
                                              │
                                              ▼
                                         relocation
                                              │
                                              ▼
                              source-equivalent pending lowerings
                                              │
                                              ▼
                                         existing VM
```

---

# 7. Proposed Changes

# Phase 0 — Re-pin Baseline and Protect Completed Compatibility Work

## Goal

Establish the exact execution baseline and prevent P7 transport work from regressing recently fixed executable compatibility.

### [VERIFY] `telos-compiler-artifact/src/executable/image.rs`

Confirm the final compatibility ordering recognizes:

```text
V15 — proven argument/result site contracts
V14 — caller surface / prior V14 features
V13
...
```

and that no V14-only image is incorrectly emitted as an older schema.

Do not change V14 wire layout.

### [VERIFY] `telos-core/src/artifact/capture.rs`

Confirm:

- hidden layout arithmetic uses owner-local ordinary fields;
- `finish()` rejects a produced executable attribute section;
- `finish_with_attributes()` returns it;
- no stale duplicate projection helper remains.

### [VERIFY] `telos-core/src/artifact/materialize.rs`

Confirm attribute-bearing images remain rejected by:

```rust
install_executable_attribute_lowering()
```

until Phase 6 is complete.

### Baseline verification

```sh
cargo test -p telos-compiler-artifact \
  --test executable_image_codec_test executable_schema_

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo check -p telos-core --lib

git diff --check
```

**Gate P7.G0:** No code after Phase 0 may proceed if V14/V15 compatibility is failing.

---

# Phase 1 — Close Remaining Compiler Authority Gaps Before Persistence

## Goal

Freeze the remaining semantic authority that artifacts must preserve rather than serialize an already-known ambiguity.

---

## [MODIFY] `telos-core/src/modules/semantic_lowering.rs`

### Bilateral proven send-site contracts

Current bilateral send-site projection can preserve `caller_surface` while omitting `caller_contract`.

Change bilateral lowering so **each orientation** carries its exact compiler-established:

```rust
ProvenCallSiteSpec {
    arguments,
    result,
}
```

when it may enter dynamic declaration mediation.

Direct and reflected orientations must preserve their own site contract.

Do not use the runtime-selected orientation to reconstruct the caller's static contract.

### Required outcome

For every user-program proven send capable of attribute declaration mediation:

```text
ExecutableSendSite::Proven
    caller_surface   = Some(...)
    caller_contract  = Some(...)
```

If a send cannot establish an exact contract, it must be `Checked` or otherwise explicitly non-proven.

---

## [MODIFY] `telos-core/src/vm/attribute.rs`

### Remove runtime `Site` synthesis from declaration mediation

Tighten dynamic call-evidence capture to:

```text
Proven + exact caller contract    → accept
Checked + exact checked contract  → accept
Unrecorded                        → reject for declaration mediation
Proven + no caller contract       → reject for declaration mediation
```

`attribute_proven_route_site(...)` must not serve as a fallback for ordinary attributed user sends.

If internal VM-only synthetic sends require a compatibility helper, isolate it behind an explicitly internal path that cannot be confused with compiler-certified `DeclarationInvocation<S, Site, Arm>` semantics.

### Forwarding

Forwarding must preserve the initiating static `S` and `Site` while allowing normal fresh dispatch to choose a new target arm.

---

## [MODIFY] `telos-core/src/artifact/capture.rs`

### Preserve real executable call evidence

Replace all systematic uses equivalent to:

```rust
evidence: empty_executable_call_evidence()
```

for compiler-authoritative recipes with projection of actual staged lowering evidence.

Cover:

- implementation mediators;
- dynamic mediators;
- provider bodies;
- P5 representation specs;
- P4.2 registration specs.

Project:

```text
StagedCallEvidence.type_bindings
    → PortableExecutableTypeBindingV1

StagedCallEvidence conformances / witness layout
    → PortableExecutableConformanceBindingV1
```

using canonical stable identities and the executable attribute semantic pool.

### Requirement

If a recipe requires evidence in the source-runtime representation, its portable form must carry equivalent evidence.

No "source path has evidence but artifact path can reconstruct something similar later" exception.

---

## Phase 1 verification

Add focused regressions for:

1. bilateral direct orientation exact Site;
2. bilateral reflected orientation exact Site;
3. dynamic bilateral mediation with generic witness consumption;
4. artifact projection round-trip of non-empty:
  - mediator evidence;
  - provider evidence;
  - representation evidence;
  - registration evidence;
5. rejection of `Proven { caller_contract: None }` at declaration mediation.

**Gate P7.G1:** Portable recipes now encode all compiler authority required to reproduce source runtime behavior.

---

# Phase 2 — Emit Semantic `ATTRIBUTES` Authority in Compiler Artifacts

## Goal

Make compiler-only package and Universe artifacts carry canonical semantic attribute publication even when no executable section is requested.

This phase creates the first complete source-free semantic path.

---

## [MODIFY] `telos-core/src/modules/package_artifact.rs`

### Extend `PackageProjection`

Add semantic attribute projection fields, conceptually:

```rust
struct PackageProjection {
    // existing
    module_world: ...,
    semantic_world_bytes: Vec<u8>,
    query_image: ...,
    metadata: ...,

    // new
    attributes: Option<AttributeArtifactSectionV1>,
    attributes_bytes: Option<Vec<u8>>,

    ...
}
```

The exact private shape is flexible.

### Project package-owned attribute publications

During `project_package_sections(...)`:

1. identify package-owned modules;
2. export canonical attribute semantic publication from the same `SemanticSnapshot`;
3. use the same `StableIdentityContext` as all other sections;
4. create:

```rust
AttributeArtifactSectionV1 {
    semantic_modules,
    executable: None,
}
```

5. omit the section only when the section is semantically empty.

### Deterministic ordering

Require canonical ordering of:

- modules;
- declarations;
- applications;
- hidden slots;
- class-wide targets;
- pending providers;
- argument packs;
- extra argument analyses.

Do not depend on `HashMap` iteration.

---

## [MODIFY] `telos-core/src/modules/package_artifact.rs` — `build_container`

When semantic attribute authority is present:

```rust
header.capabilities |= TeloscCapabilities::ATTRIBUTE_PUBLICATION;
header.section_count += 1;

builder.add_section(
    SectionKind::Attributes,
    ATTRIBUTE_SECTION_SCHEMA_V1,
    SectionFlags::REQUIRED,
    attributes_bytes,
);
```

No optional/non-required semantic attribute section.

The existing compiler artifact without attributes must remain byte-compatible except for unrelated existing differences.

---

## [MODIFY] `telos-core/src/modules/package_artifact.rs` — external identity closure

Attribute rows can reference projects absent from ordinary structural surfaces.

Extend `collect_external_projects(...)` to collect all external stable project identities referenced through:

- semantic applications;
- attribute declaration owners;
- storage targets;
- pending providers;
- class-wide callables;
- static type values;
- executable semantic-pool identities when present later.

Prefer one canonical visitor/helper instead of parallel ad-hoc scans.

---

## [MODIFY] `telos-core/src/modules/canonical_artifact.rs`

Perform equivalent semantic attribute projection for the canonical Universe artifact.

Universe and package builders must use the same section schema and authority semantics.

Do not create Universe-only attribute encoding.

---

## [MODIFY] `TeloscBuildSummary` owner

Add explicit accounting if the summary currently lacks it:

```rust
attributes_bytes: usize
```

Update compiler-only and full artifact summaries consistently.

This is diagnostic/build telemetry, not semantic identity.

---

## [VERIFY / NO REDESIGN] `telos-compiler-artifact/src/attribute.rs`

Preserve existing:

```rust
AttributeArtifactSectionV1
ATTRIBUTE_SECTION_SCHEMA_V1
AttributeSectionLimitsV1
validate_limits(...)
```

The current resource-accounting implementation is already substantive. Only fix defects found by new integration tests.

---

## [VERIFY / NO REDESIGN] `telos-compiler-artifact/src/container.rs`

Retain existing fail-closed capability/section pairing.

Add integration regressions rather than duplicating the logic in `telos-core`.

---

## Phase 2 verification

Required tests:

```text
compiler-only package with no attributes
    → no ATTRIBUTES section
    → no ATTRIBUTE_PUBLICATION bit

compiler-only package with passive attribute
    → ATTRIBUTES present
    → REQUIRED
    → capability present

compiler-only package with privileged attribute publication
    → semantic publication survives decode

capability without section
    → reject

section without capability
    → reject
```

Also compare two builds of the same semantic attribute package for deterministic `ATTRIBUTES` bytes.

**Gate P7.G2:** Source-free compiler artifacts can transport canonical semantic attribute publication independently of executable recipes.

---

# Phase 3 — Merge Executable Attribute Recipes Into Full `.telosc`

## Goal

Connect the already-existing executable capture output to the container.

---

## [MODIFY] `telos-core/src/modules/package_executable.rs`

### Change executable capture return boundary

Current:

```rust
let image = capture.finish(vm, &source)?;
StagedExecutableSectionV1::from_image(&image)
```

Replace with a private capture result carrying both:

```text
StagedExecutableSectionV1
PortableExecutableAttributeSectionV1?
```

using:

```rust
capture.finish_with_attributes(...)
```

Do not call `finish()` from the full package executable builder.

`finish()` remains the fail-closed API for callers that have not opted into attribute transport.

---

## [MODIFY] `freeze_full_package(...)`

The compiler artifact produced in Phase 2 may already contain:

```rust
AttributeArtifactSectionV1 {
    semantic_modules: ...,
    executable: None,
}
```

When executable capture returns attribute recipes:

1. decode or retain the compiler projection in typed form;
2. set:

```rust
attributes.executable = Some(executable_attributes);
```

3. re-encode the single `ATTRIBUTES` section;
4. ensure `ATTRIBUTE_PUBLICATION` remains set;
5. preserve `SectionFlags::REQUIRED`;
6. update section count only if this is the first attribute authority introduced.

If semantic publication is empty but executable recipes exist, the section is still required.

Prefer avoiding encode/decode churn by carrying typed section state through the internal builder if practical.

---

## [MODIFY] `telos-core/src/modules/canonical_artifact.rs`

Perform the equivalent change for Universe executable capture:

```text
compiler semantic ATTRIBUTES
    +
captured executable attributes
    =
full Universe ATTRIBUTES
```

The canonical Universe builder must stop calling the plain `finish()` path for an attribute-bearing executable.

---

## [MODIFY] `telos-core/src/artifact/capture.rs`

Preserve current fail-closed APIs.

Required interface semantics:

```text
finish_with_attributes()
    → executable image + optional executable attribute recipes

finish()
    → succeeds iff executable attribute recipes are absent
```

Do not reintroduce silent discard.

---

## Executable section merge invariants

### E1

Semantic publication is produced once from the canonical semantic snapshot.

### E2

Executable capture cannot overwrite semantic modules.

### E3

A full artifact has at most one `ATTRIBUTES` section.

### E4

Executable attribute recipes cannot exist in a full artifact while the capability bit is absent.

### E5

A compiler-only artifact's semantic attribute bytes are identical to the semantic half of the corresponding full artifact.

---

## Phase 3 verification

Add focused tests:

1. package compiler-only attribute section;
2. same package full artifact;
3. compare decoded `semantic_modules` for equality;
4. assert full artifact adds only `executable`;
5. Universe equivalent;
6. `finish()` still rejects an attributed capture;
7. `finish_with_attributes()` succeeds for the same capture.

**Gate P7.G3:** `.telosc` now physically transports both semantic and executable attribute authority without loss.

---

# Phase 4 — Stage, Decode, and Import `ATTRIBUTES`

## Goal

Make the normal source-free artifact load pipeline consume the new authority rather than merely carrying bytes.

---

## [MODIFY] `telos-core/src/modules/telosc_staging.rs`

Extend:

```rust
pub(crate) struct StagedCompilerSections<'a> {
    pub module_world: &'a [u8],
    pub semantic_world: &'a [u8],
    pub query_image: &'a [u8],
    pub metadata: &'a [u8],
    pub attributes: Option<&'a [u8]>,
    pub executable: Option<&'a [u8]>,
}
```

When:

```rust
header.capabilities.contains(
    TeloscCapabilities::ATTRIBUTE_PUBLICATION
)
```

require:

```rust
SectionKind::Attributes
```

and retain its borrowed bytes.

The container-level mismatch validation remains authoritative; staging should still fail clearly if the required section is inaccessible.

---

## [MODIFY] `telos-core/src/modules/telosc_compiler_wire.rs`

Extend:

```rust
pub(crate) struct StagedTeloscCompilerWire {
    header: TeloscHeaderV2,
    module_world_schema: u32,
    pub module_world: ModuleWorldV8,
    pub semantic_world: SemanticWorldV4,
    pub query_image: QueryImageV4,
    pub attributes: Option<AttributeArtifactSectionV1>,
}
```

Decode using:

```rust
AttributeArtifactSectionV1::decode_with_allocation_budget(
    bytes,
    limits,
    &AttributeSectionLimitsV1::default(),
    allocations,
)
```

or the project's canonical non-default limits if one already exists.

Attribute decoding participates in the same global allocation transaction as the rest of artifact admission.

---

## [MODIFY] semantic import integration in `telos-core/src/modules/telosc_compiler_wire.rs`

The existing `telos-semantic/src/artifact/attribute_import.rs` already performs substantial semantic validation.

Wire it into generation construction.

Required sequence for each artifact generation:

```text
decode portable semantic world
    ↓
construct stable-owner catalogue
    ↓
import ordinary semantic authority
    ↓
import semantic attribute modules
    ↓
reconstruct AttributePublicationProduct map
    ↓
attach/publish into generation snapshot
    ↓
reconstruct reusable query products
```

The resulting imported snapshot must expose the same declaration-scoped publication map used by source compilation.

---

## [MODIFY] `telos-semantic/src/artifact/attribute_import.rs` only where integration reveals defects

Do not rewrite the importer.

Preserve its existing validation of:

- duplicate modules;
- owner declarations;
- canonical ordinals;
- application IDs;
- argument IDs;
- privileged payload;
- type relocation;
- hidden slots;
- class-wide targets;
- pending providers;
- argument Packs;
- publication digest;
- product fingerprint.

Add only missing validation needed to make imported publication fully equivalent to source publication.

---

## [MODIFY] package and Universe loaders

Ensure both loaders retain imported publication authority in their resulting semantic generations.

Do not add a side channel where only the executable loader can see attribute publication.

Downstream package compilation against an artifact dependency must see imported `AttributePublication` through the normal semantic snapshot.

---

## Phase 4 verification

### Semantic artifact fixture

Build:

```text
package A
  defines privileged attributes
  applies them to exported declarations
```

Load `A.telosc` without `A` source.

Compile:

```text
package B
  imports A
  semantically inspects/depends on A's exported declaration authority
```

Assert compilation succeeds using artifact-only semantic authority.

### Corruption tests

Reject:

- bad publication digest;
- bad product fingerprint;
- duplicate application identity;
- invalid source ordinal;
- hidden slot referencing absent application;
- class-wide target referencing unknown callable;
- pending provider referencing invalid callable;
- malformed argument Pack authority.

**Gate P7.G4:** Source-free semantic artifact import contains canonical attribute publication and supports downstream compilation without hooks or source.

---

# Phase 5 — Strengthen Executable Attribute Validation and Attach Authority

## Goal

Turn decoded executable attribute recipes into validator-certified authority.

---

## [MODIFY] `telos-core/src/artifact/validate.rs`

Retain:

```rust
ValidatedExecutableImage {
    image,
    route_arms,
    attributes,
}
```

and the existing:

```rust
with_attributes(...)
```

seam.

The ordinary package and Universe admission paths must now call it.

---

## [MODIFY] package executable admission

Current package admission validates the executable image and stores it directly.

Change the sequence to:

```rust
let validated = validate_package_executable_image(...)?;

let validated = validated.with_attributes(
    decoded_attribute_section
        .as_ref()
        .and_then(|section| section.executable.clone())
        ...,
    Some(imported_attribute_publications),
)?;
```

Use the exact generation's imported publication authority.

An executable belonging to package `P` may reference upstream identities only according to the existing executable prefix rules.

It may not validate its own attribute applications against another generation's publication accidentally.

---

## [MODIFY] Universe executable admission

Attach the executable half of the Universe `ATTRIBUTES` section using the same validator.

No special trusted bypass for canonical Universe bytes.

---

## [MODIFY] `validate_executable_attribute_section(...)`

Strengthen validation into an actual trust boundary.

### 5.1 Semantic pool

Validate the executable attribute semantic pool using the same referential rules as ordinary executable semantic pools where possible.

Reject:

- bad type parameter references;
- unknown stable declarations;
- invalid conformance slots;
- unknown witness owners;
- invalid call-environment references;
- malformed type recipes.

Do not maintain two subtly different semantic-pool validators if one reusable validator can cover both.

### 5.2 Hidden layouts

For every hidden layout:

- class exists;
- class belongs to the image or admitted allowed owner;
- application exists in imported publication;
- publication records the corresponding hidden-state effect;
- `(application, key)` is unique;
- `reservation_ordinal` is canonical and gap-free according to source publication;
- no child row duplicates an inherited slot as an owned slot.

### 5.3 Method chains

For every chain:

```text
constant_id
    ↓
ConstantRecipeV1::Method
    ↓
canonical callable
    =
entry.callable
    =
chain.target
```

Validate:

- body kind;
- source callable;
- application identity;
- mediator tier/frame;
- witness;
- call evidence;
- rest Pack;
- forward targets;
- forward call environments;
- forward receiver recipe.

Every `AttributeProvided` method must have a provider body.

Every ordinary method marked `Existing` must not acquire provider semantics solely from malformed artifact data.

### 5.4 Actual call evidence

For each:

```rust
PortableExecutableCallEvidenceV1
```

validate:

- unique type binding parameters;
- parameter belongs to allowed generic environment;
- runtime type recipe is valid;
- conformance key corresponds to the expected generic/trait relation;
- conformance slot recipe is valid;
- no binding refers to a runtime-only environment ID.

### 5.5 Protocol witness specs

Validate:

```rust
PortableProtocolWitnessSpecV1
```

against the expected protocol operation.

Examples:

- transform mediator → implementation transformer requirement;
- provider body → provider requirement;
- dynamic mediator → dynamic interception requirement;
- representation → initialize/read/write requirements.

The artifact may not point at an arbitrary callable that happens to type-check.

### 5.6 Representations

Validate:

- owning module;
- application;
- `Represent` effect in semantic publication;
- exact storage identity;
- logical target;
- physical type recipe;
- representation descriptor;
- initialize/read/write witness recipes;
- call evidence;
- no duplicate representation for one storage target unless the source semantics explicitly permit it.

### 5.7 Registrations

Fix any current condition equivalent to:

```rust
if application_module != module_row.module
    && !owned_modules.contains(&module_row.module)
```

where the second conjunct is already guaranteed false by the outer loop.

Require directly:

```text
application module == registration module
```

plus:

- application exists;
- semantic publication records Registration effect;
- target callable is valid;
- target belongs to the permitted module authority;
- key/metadata descriptors are valid;
- call evidence is valid.

### 5.8 Reflection rows

Validate exact identity of:

- declaration;
- storage member;
- data component;
- variant;
- callable;
- application count;
- source ordinal;
- stage;
- effects.

Reflection data must agree with publication; it is not independent authority.

### 5.9 Canonical ordering and duplicates

Reject duplicate or noncanonical rows where ordering is part of deterministic encoding.

---

## Phase 5 hostile matrix

Add mutations that reject:

```text
unknown executable semantic-pool type
chain constant is not a Method
chain callable != chain.target
method constant callable mismatch
AttributeProvided without Provided body
Provided body on incompatible method
bad application owner
bad effect category
bad witness requirement
bad call evidence parameter
bad conformance slot
bad forward environment
bad forward target
bad rest Pack recipe
unknown representation storage
representation without Represent effect
bad physical recipe
registration module mismatch
registration without Registration effect
reflection callable mismatch
reflection application count mismatch
duplicate hidden key
bad reservation ordinal
```

**Gate P7.G5:** `ValidatedExecutableImage` is sufficient authority for materialization; materializer does not need to re-decide semantic validity.

---

# Phase 6 — Relocate and Install Executable Attribute Lowering

## Goal

Replace the intentional materializer rejection with source-equivalent pending runtime authority.

This is the key Path-D activation phase.

---

## [MODIFY] `telos-core/src/artifact/materialize.rs`

Do not implement this as one large mutation function.

Split into two conceptual stages:

```text
A. relocate portable attribute recipes
B. install relocated runtime authority
```

Recommended install order:

```rust
certify_route_arms()?;

relocate_executable_attribute_lowering()?;

install_class_authority()?;

install_relocated_attribute_authority()?;

materialize module initializer closures;
materialize methods / detached methods;
run eager initializers;
publish registrations;
```

Exact private method names are flexible.

---

## 6.1 Relocate executable attribute semantic pool

Materialize the executable attribute pool once.

Produce runtime recipes for:

- type bindings;
- conformance slots;
- runtime type recipes;
- call environments;
- static descriptors.

Do not repeatedly relocate the same pool entry per chain.

---

## 6.2 Reconstruct method chains

For each portable chain:

1. resolve method constant;
2. resolve canonical callable;
3. relocate rest Pack;
4. relocate mediators;
5. relocate actual call evidence;
6. relocate witness;
7. relocate provider body if present;
8. relocate forward recipes;
9. produce:

```rust
Arc<AttributeExecutableChainLoweringSpec>
```

10. store by `constant_id` in:

```rust
attribute_chains_by_constant
```

11. ensure materialized `MethodObject` receives:

```text
MethodAttributeChain::Pending(...)
```

through the same path source compilation uses.

Do not immediately flatten to `Ready`.

---

## 6.3 Reconstruct module lowering authority

For each owned module reconstruct:

- `AttributeRepresentationLoweringSpec`;
- `AttributeRegistrationLoweringSpec`;
- `DeclarationReflectionLoweringSpec`;
- any required attribute chain publication index.

Integrate these into the module's existing `ModuleLoweringSemantics`.

Do not replace existing artifact-restored route/static lowering data.

Merge only the attribute-owned fields.

---

## 6.4 Hidden layouts

Preserve the recently corrected owner-local arithmetic.

For class `C`:

```text
base_field_count =
    full parent field_count

own_ordinary_fields =
    ordinary fields contributed by C

hidden_offset =
    base_field_count
    + own_ordinary_fields
    + reservation_ordinal
```

Populate:

```rust
ClassLayout.hidden_attribute_slots
```

with **only C-owned hidden entries**.

Ensure total `field_count` and uninitialized hidden-slot tracking agree exactly with the source compiler.

Add multi-level inheritance regression:

```text
Base
  + ordinary
  + hidden A

Middle
  + ordinary
  + hidden B

Child
  + ordinary
  + hidden C
```

Assert all physical slots are distinct and source/artifact layouts agree.

---

## 6.5 Representations

After classes/data storage are available but before attributed initializers can require representation behavior:

- install relocated class representation authority;
- install data-component representation authority;
- ensure logical/physical type recipes resolve under correct generic environment;
- reuse current source-runtime representation registry/installers.

Never invoke the original layout hook.

---

## 6.6 Registrations

Store relocated registration recipes in module lowering before module initialization.

Continue to invoke:

```text
publish_module_attribute_registrations(module)
```

only at the existing successful initialization boundary.

A failing initializer must publish none of its registration catalog.

---

## 6.7 Reflection lowering

Install portable reflection lowering into module authority before reflection APIs can observe the module.

Artifact-loaded reflection must use the same provenance lookup path as source-loaded reflection.

No artifact-specific descriptor objects.

---

## 6.8 Remove fail-closed guard only at end of phase

Only after all required executable attribute recipe families are relocated and installed may:

```rust
install_executable_attribute_lowering()
```

stop rejecting a non-empty attribute section.

Do not temporarily accept only hidden layouts while silently skipping chains/representations/registrations/reflections.

Partial support remains fail-closed.

---

## Phase 6 verification

Path-D focused execution must cover:

- implementation transform;
- provider;
- getter;
- setter;
- repeated `proceed`;
- dynamic interceptor;
- inherited/class-wide interceptor;
- rest/open Pack;
- constrained generic mediator;
- forwarding;
- bilateral send;
- hidden `get`;
- hidden `set`;
- hidden `getOrInit`;
- inherited hidden slots;
- registration;
- represented field;
- represented data component;
- logical reflection.

**Gate P7.G6:** Attribute-bearing package and Universe executable artifacts can load and execute without source and without replaying hooks.

---

# Phase 7 — Reconstruct `AttributePublication` Query Products

## Goal

Make source-free semantic artifact import incrementally equivalent, not merely semantically readable.

---

## [MODIFY] `telos-semantic/src/artifact/query_product_import.rs`

### Extend imported ready products

Change conceptually from:

```rust
pub(crate) struct ImportedReadyQueryProduct {
    pub key: QueryKey,
    pub input_fingerprint: InputFingerprint,
    pub product_fingerprint: ProductFingerprint,
    pub product: SemanticProduct,
}
```

to:

```rust
pub(crate) struct ImportedReadyQueryProduct {
    pub key: QueryKey,
    pub input_fingerprint: InputFingerprint,
    pub product_fingerprint: ProductFingerprint,
    pub product: SemanticProduct,
    pub dependencies: Vec<(QueryKey, ProductFingerprint)>,
}
```

Structural zero-dependency products use an empty vector.

---

## 7.1 Reconstruct `AttributePublication`

For each portable query root of kind `AttributePublication`:

1. relocate owner;
2. find the already imported canonical publication product;
3. reconstruct:
   ```rust
   QueryKey::AttributePublication(owner)
   ```
4. recompute input fingerprint;
5. recompute product fingerprint;
6. verify portable root fingerprint;
7. resolve each `dependency_indices` entry;
8. relocate dependency query key;
9. validate dependency fingerprint;
10. require the dependency to exist in the closed imported graph;
11. create:
    ```rust
    SemanticProduct::AttributePublication(product)
    ```

Do not reconstruct a second publication object independently from the semantic attribute section.

The semantic attribute import owns the product.

The query importer makes that product reusable as query authority.

---

## 7.2 Dependency-aware publication

Update:

```rust
publish_into_empty_db(...)
```

so publication passes actual dependencies to:

```rust
db.publish_product_ready(...)
```

Publish dependency products before roots.

Use deterministic topological ordering.

Reject:

- dependency cycle;
- missing dependency;
- fingerprint mismatch;
- root depending on non-imported authority;
- duplicate relocated query key.

---

## 7.3 Incremental reuse

After imported publication:

```text
first downstream query
```

must hit the imported ready product rather than rerunning attribute staging.

Add instrumentation/test authority to distinguish:

```text
cache reuse
```

from:

```text
coincidentally recomputed same answer
```

---

## 7.4 Selective invalidation

Test at least:

### No-op rebuild

No changed source:

```text
AttributePublication reused
```

### Ordinary unrelated body edit

Does not invalidate unrelated declaration publication.

### Attribute argument edit

Invalidates exactly the affected publication and dependents.

### Attribute ordering edit

Invalidates publication because source ordinal/composition changes.

### Attribute removal

Invalidates publication and downstream dependent products.

---

## Phase 7 verification

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-semantic attribute_import

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-semantic query_product_import
```

plus focused incremental integration tests.

**Gate P7.G7:** Artifact-imported attribute publication participates in the same incremental query model as clean source compilation.

---

# Phase 8 — Runtime Hardening and Hot-Path Caching

## Goal

Close the known correctness/performance debts that remain after artifact equivalence.

Correctness changes precede caching.

---

# 8.1 `LayoutSlot.getOrInit` initialization claim

## [MODIFY] `telos-core/src/vm/attribute.rs`

Introduce an explicit private claim keyed by physical receiver identity and resolved hidden slot.

Recommended shape:

```rust
struct HiddenSlotInitializationKey {
    receiver: ObjRef,
    slot: u16,
}
```

Maintain:

```rust
HashSet<HiddenSlotInitializationKey>
```

on VM/runtime attribute state.

State machine:

```text
UNINITIALIZED
    │ getOrInit
    ▼
INITIALIZING
    │ normal return
    ▼
INITIALIZED
```

Reentrant same-slot `getOrInit`:

```text
INITIALIZING
    → deterministic RuntimeError::NotAllowed / equivalent
```

---

## [MODIFY] `telos-core/src/vm/control.rs`

Every abnormal initializer exit must release the claim:

- raise;
- non-local return;
- operator decline;
- VM error;
- rejected continuation path.

The physical slot remains uninitialized.

Define `set` during initialization explicitly.

Preferred simple rule:

```text
set on the same INITIALIZING slot is rejected
```

unless existing Telos semantics make a stronger alternative clearly preferable.

---

# 8.2 Cache hidden-slot resolution

## [MODIFY] `AttributeLayoutSlotObject`

Avoid repeated semantic key lookup after successful capability resolution.

Cache immutable:

```text
resolved physical slot
+
host declaration/class identity needed for receiver validation
```

using `OnceCell`, initialization-time resolution, or equivalent.

A cached slot does not remove receiver hierarchy validation.

---

# 8.3 Cache resolved method attribute activation plan

## [MODIFY] `telos-core/src/vm/attribute.rs`
## [MODIFY] method object storage

Today immutable alias/chain topology can be traversed and cloned repeatedly.

Introduce an immutable resolved plan equivalent to:

```rust
struct ResolvedAttributeActivationPlan {
    body_method: ObjRef,
    rest_arm_pack: Option<RuntimeTypeRecipe>,
    mediators: Arc<[RuntimeAttributeMediator]>,
    body: RuntimeAttributeChainBody,
    forward_recipes: AttributeForwardRecipes,
    has_dynamic: bool,
    generation: RuntimeWorldGeneration,
}
```

Cache it against an authority generation/version.

Invalidation occurs only when the underlying method/world authority changes.

Do not introduce cache invalidation based on arbitrary mutable attribute state: chain topology is frozen authority.

---

# 8.4 Reflection projection caching

Cache immutable descriptor/application projections at canonical declaration/callable identity granularity where viewer accessibility permits.

Do not share a descriptor across visibility contexts if that could expose otherwise-hidden applications.

---

## Phase 8 verification

Correctness:

```text
recursive same-slot getOrInit rejects
initializer exception permits later retry
initializer NLR clears claim
two different slots can initialize independently
two different receivers can initialize independently
ordinary get after initialization returns cached value
```

Performance:

```text
second LayoutSlot access does not rescan hidden slot table
second attributed send does not flatten chain topology
repeated reflection avoids rebuilding invariant descriptors
```

**Gate P7.G8:** Runtime attribute semantics are reentrancy-safe and the steady-state attributed path avoids unnecessary structural work.

---

# Phase 9 — Four-Path Equivalence, Hostile Artifacts, Determinism, Performance, and Certification

## Goal

Prove ATTR001 rather than infer completion from individual unit tests.

---

# 9.1 [NEW] Attribute artifact equivalence integration suite

Recommended location:

```text
telos-core/tests/core/modules/attribute_artifact_equivalence.rs
```

or the repository's canonical equivalent test module.

Define the oracle:

```text
A = clean source
B = incremental source
C = source-free semantic artifact
D = source-free executable artifact
```

For each case compare:

- returned values;
- side effects;
- method execution count;
- registration catalog;
- logical reflected types;
- reflected application provenance;
- application source ordinals;
- effect categories;
- hidden-state behavior;
- equality/hash outcome where applicable.

---

## 9.2 Required feature matrix

| Feature | A | B | C | D |
|---|---:|---:|---:|---:|
| passive retained attribute | ✓ | ✓ | ✓ | ✓ |
| implementation transform | ✓ | ✓ | ✓ | ✓ |
| provider | ✓ | ✓ | ✓ | ✓ |
| getter transform/provider | ✓ | ✓ | ✓ | ✓ |
| setter transform | ✓ | ✓ | ✓ | ✓ |
| dynamic mediator | ✓ | ✓ | ✓ | ✓ |
| repeated `proceed()` | ✓ | ✓ | ✓ | ✓ |
| argument replacement | ✓ | ✓ | ✓ | ✓ |
| result boundary | ✓ | ✓ | ✓ | ✓ |
| generic mediator | ✓ | ✓ | ✓ | ✓ |
| conformance witness | ✓ | ✓ | ✓ | ✓ |
| rest/open Pack | ✓ | ✓ | ✓ | ✓ |
| forwarding | ✓ | ✓ | ✓ | ✓ |
| nested forwarding | ✓ | ✓ | ✓ | ✓ |
| bilateral direct orientation | ✓ | ✓ | ✓ | ✓ |
| bilateral reflected orientation | ✓ | ✓ | ✓ | ✓ |
| class-side mediation | ✓ | ✓ | ✓ | ✓ |
| class-wide inherited mediation | ✓ | ✓ | ✓ | ✓ |
| hidden reserve/get/set | ✓ | ✓ | ✓ | ✓ |
| inherited hidden slots | ✓ | ✓ | ✓ | ✓ |
| `getOrInit` | ✓ | ✓ | ✓ | ✓ |
| registration | ✓ | ✓ | ✓ | ✓ |
| represented class field | ✓ | ✓ | ✓ | ✓ |
| generic represented field | ✓ | ✓ | ✓ | ✓ |
| represented data component | ✓ | ✓ | ✓ | ✓ |
| logical Eq/Hash observation | ✓ | ✓ | ✓ | ✓ |
| method reflection | ✓ | ✓ | ✓ | ✓ |
| declaration reflection | ✓ | ✓ | ✓ | ✓ |
| storage reflection | ✓ | ✓ | ✓ | ✓ |
| generic logical type reflection | ✓ | ✓ | ✓ | ✓ |

---

# 9.3 Hostile artifact matrix

Every malformed authority must reject before VM mutation.

Required corruption cases:

### Container

```text
ATTRIBUTE_PUBLICATION set, ATTRIBUTES absent
ATTRIBUTES present, capability absent
wrong ATTRIBUTES schema
ATTRIBUTES exceeds resource limits
```

### Semantic publication

```text
duplicate module
duplicate declaration publication
duplicate application
bad source ordinal
bad product digest
bad product fingerprint
bad argument identity
bad hidden application
bad class-wide target
bad pending provider
bad argument Pack
```

### Hidden layouts

```text
unknown class
duplicate hidden key
duplicate reservation ordinal
reservation gap
slot not present in semantic publication
child claims inherited slot as own
```

### Chains

```text
constant out of bounds
constant not Method
callable mismatch
chain.target mismatch
AttributeProvided without provider body
invalid mediator application
invalid mediator witness
invalid call evidence
invalid rest Pack
invalid forward environment
invalid forward receiver
unknown forward target
```

### Representation

```text
unknown module
unknown application
application lacks Represent effect
unknown storage member
wrong storage owner
invalid Physical recipe
invalid initialize witness
invalid read witness
invalid write witness
invalid evidence
```

### Registration

```text
module mismatch
unknown application
application lacks Registration effect
unknown target callable
invalid key descriptor
invalid metadata descriptor
invalid evidence
```

### Reflection

```text
unknown declaration
unknown field/component/variant/callable
application count mismatch
application ordinal mismatch
stage mismatch
effect mismatch
```

### Query products

```text
AttributePublication root fingerprint mismatch
missing dependency
dependency fingerprint mismatch
duplicate relocated key
dependency cycle
unclosed dependency graph
```

---

# 9.4 Determinism proof

Build the same attributed project:

```text
checkout A: /tmp/telos-a/...
checkout B: /tmp/telos-b/...
```

using fresh processes.

Assert:

```text
ATTRIBUTES bytes A == ATTRIBUTES bytes B
full .telosc A == full .telosc B
ArtifactDigest A == ArtifactDigest B
```

Run the same comparison with:

- different source absolute paths;
- dependency arguments supplied in different order where semantics are identical;
- clean process state.

Inspect failures for accidental serialization of:

- filesystem path;
- pointer address;
- `ObjRef`;
- `TypeId`;
- runtime project/session ID;
- allocation order;
- unordered map traversal.

---

# 9.5 Performance / no-scan proof

Measure or instrument at minimum:

```text
ordinary undecorated send
1 implementation mediator
2 implementation mediators
dynamic mediator
repeated proceed
forwarding
hidden get
hidden set
first getOrInit
cached getOrInit
represented read
represented write
reflection cold
reflection warm
```

Hard invariant:

```text
ordinary undecorated send:
    zero attribute publication scans
    zero chain flattening
    zero attribute descriptor construction
```

P7 does not require every attributed operation to equal undecorated dispatch cost.

It does require eliminating avoidable repeated reconstruction from immutable topology.

---

# 9.6 Full release certification

After all focused gates pass:

```sh
cargo fmt --all -- --check

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo build --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo clippy --workspace --all-targets -- -D warnings

git diff --check
```

Run any repository-specific graph/spec validation required by the live workflow documentation.

Record exact test counts and any unrelated pre-existing failures.

Do not mark certification green based only on selected filters.

---

# 10. Detailed File-Level Change Map

| File / area | Action | Purpose |
|---|---|---|
| `telos-core/src/modules/semantic_lowering.rs` | `[MODIFY]` | Complete bilateral exact Proven `Site` contracts |
| `telos-core/src/vm/attribute.rs` | `[MODIFY]` | Remove runtime Site synthesis; getOrInit claim; caches |
| `telos-core/src/vm/control.rs` | `[MODIFY]` | Hidden-slot initialization claim cleanup |
| `telos-core/src/artifact/capture.rs` | `[MODIFY]` | Persist real call evidence; preserve `finish_with_attributes` boundary |
| `telos-core/src/modules/package_artifact.rs` | `[MODIFY]` | Project semantic ATTRIBUTES; capability; external owners |
| `telos-core/src/modules/package_executable.rs` | `[MODIFY]` | Capture/merge executable attribute recipes; attach on load |
| `telos-core/src/modules/canonical_artifact.rs` | `[MODIFY]` | Universe ATTRIBUTES build/load |
| `telos-core/src/modules/telosc_staging.rs` | `[MODIFY]` | Stage ATTRIBUTES bytes |
| `telos-core/src/modules/telosc_compiler_wire.rs` | `[MODIFY]` | Decode/import attribute authority |
| `telos-core/src/artifact/validate.rs` | `[MODIFY]` | Full executable attribute trust boundary |
| `telos-core/src/artifact/materialize.rs` | `[MODIFY]` | Relocate/install pending attribute lowering |
| `telos-semantic/src/artifact/attribute_import.rs` | `[MODIFY AS NEEDED]` | Complete semantic artifact integration |
| `telos-semantic/src/artifact/query_product_import.rs` | `[MODIFY]` | Reconstruct AttributePublication with dependencies |
| `telos-compiler-artifact/src/attribute.rs` | `[VERIFY / MINIMAL MODIFY]` | Preserve section DTO/limits; add only integration helpers if justified |
| `telos-compiler-artifact/src/container.rs` | `[VERIFY]` | Preserve capability/section fail-closed contract |
| `telos-compiler-artifact/src/executable/*` | `[VERIFY]` | Preserve V14/V15 compatibility |
| core attribute artifact integration tests | `[NEW / MODIFY]` | Four-path and hostile matrix |
| semantic artifact tests | `[MODIFY]` | AttributePublication query import/invalidation |
| implementation records | `[MODIFY]` | Final checkpoint/walkthrough/handoff |

---

# 11. Recommended Commit Slices

The implementation should be committed in coherent, independently reviewable slices.

## Commit 1 — semantic artifact transport

```text
feat(attributes): persist semantic publication in telosc attributes section
```

Contains:

- package semantic projection;
- Universe semantic projection;
- capability/section wiring;
- external identity collection;
- focused semantic section tests.

Does **not** enable executable attribute materialization.

---

## Commit 2 — executable section transport

```text
feat(attributes): transport executable attribute recipes through telosc
```

Contains:

- `finish_with_attributes`;
- package merge;
- Universe merge;
- staging;
- decoding;
- build-summary accounting.

Materialization remains fail-closed.

---

## Commit 3 — imported publication authority

```text
feat(attributes): import semantic attribute authority from artifacts
```

Contains:

- semantic import integration;
- generation/snapshot publication;
- source-free downstream semantic tests.

---

## Commit 4 — executable validation and evidence

```text
feat(attributes): certify executable attribute recipes
```

Contains:

- real call evidence projection;
- exact Site residual fixes if not already isolated;
- validator hardening;
- `with_attributes` admission wiring;
- hostile validator tests.

Materializer may still fail closed.

---

## Commit 5 — executable relocation/materialization

```text
feat(attributes): relocate and install executable attribute lowering
```

Contains:

- semantic-pool relocation;
- chains;
- hidden layouts;
- representations;
- registrations;
- reflection lowering;
- guard retirement;
- source-free executable tests.

This commit is the first one allowed to execute attribute-bearing Path D.

---

## Commit 6 — incremental publication reconstruction

```text
feat(attributes): rehydrate attribute publication query products
```

Contains:

- query dependencies;
- fingerprint checks;
- dependency-first publication;
- selective invalidation tests.

---

## Commit 7 — runtime hardening

```text
fix(attributes): harden hidden initialization and cache frozen lowering
```

Contains:

- `INITIALIZING` claim;
- abnormal cleanup;
- hidden-slot resolution cache;
- activation-plan cache;
- reflection caching where appropriate.

---

## Commit 8 — certification

```text
test(attributes): certify source artifact and incremental equivalence
```

Contains:

- four-path matrix;
- hostile artifact matrix;
- determinism;
- no-scan/performance instrumentation;
- checkpoint;
- walkthrough;
- handoff.

---

# 12. Verification Plan

Verification follows the implementation dependency graph rather than running the entire workspace after every edit.

## Stage A — compatibility baseline

```sh
cargo test -p telos-compiler-artifact \
  --test executable_image_codec_test executable_schema_

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo check -p telos-core --lib
```

Expected baseline from prior slice:

```text
executable_schema_*: 7 passed
telos-core --lib: passed
```

---

## Stage B — compiler artifact section

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-compiler-artifact --test attribute_section_test
```

Plus focused package/Universe artifact builder tests.

Verify:

- section/capability relation;
- schema;
- limits;
- semantic publication round trip;
- deterministic bytes.

---

## Stage C — semantic artifact import

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-semantic attribute_import
```

Add a source-free downstream compilation integration test.

---

## Stage D — executable validation

Run:

- executable attribute validator unit tests;
- hostile DTO mutations;
- schema codec regression.

No materialization required yet.

---

## Stage E — executable materialization

Run focused Path-D tests for each executable recipe family.

Do not treat one "attribute invoice" fixture as sufficient closure.

Each of:

```text
hidden
chain
provider
dynamic
representation
registration
reflection
```

must have direct artifact-loaded evidence.

---

## Stage F — incremental query reconstruction

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-semantic query_product_import
```

and focused incremental reuse/invalidation tests.

---

## Stage G — runtime hardening

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test -p telos-core attribute
```

including reentrant hidden initialization.

---

## Stage H — four-path equivalence

Run the new differential integration suite.

Success criterion is not merely "all paths run":

```text
observable(A)
=
observable(B)
=
observable(C)
=
observable(D)
```

---

## Stage I — certification

```sh
cargo fmt --all -- --check

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo build --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo test --workspace --all-targets

RUSTFLAGS='' RUSTC_WRAPPER='' \
cargo clippy --workspace --all-targets -- -D warnings

git diff --check
```

---

# 13. Required Test Cases in Detail

## T1 — semantic-only passive attribute

Proves semantic publication transport without executable recipes.

## T2 — hidden state

Proves:

- application identity;
- key;
- reservation ordinal;
- inherited layout arithmetic;
- source/artifact equality.

## T3 — implementation transform

Proves a normal declared method is wrapped identically after artifact load.

## T4 — provider

Proves `AttributeProvided` method body survives source-free executable load.

## T5 — dynamic repeated continuation

Proves dynamic chain and `proceed()` cursor survive artifact relocation.

## T6 — constrained generic mediation

Proves actual call evidence and witness relocation.

The method body must consume the witness; metadata presence alone does not count.

## T7 — rest/open Pack

Proves exact Pack recipe survives executable serialization and relocation.

## T8 — forwarding

Proves initiating and target environments, receiver evidence, and result boundaries.

## T9 — bilateral dispatch

Proves per-orientation static `Site` authority.

## T10 — class-wide inheritance

Proves descendant-local inherited callable publication remains stable through artifacts.

## T11 — registration

Proves source/artifact catalog equality and atomic initializer failure semantics.

## T12 — represented field

Proves physical storage execution with logical observation.

## T13 — represented data component

Proves P5 component authority survives artifacts.

## T14 — generic representation

Proves exact generic parameter identity rather than name-based substitution.

## T15 — reflection

Proves:

```text
MethodDescriptor.attributeApplications
declarationMetadata(viewedFrom:)
storage/component metadata
generic logical type
provenance
```

are source/artifact equivalent.

## T16 — incremental reuse

Proves imported `AttributePublication` is reused as a query product.

## T17 — selective invalidation

Proves argument/order edits invalidate exactly the intended graph.

## T18 — getOrInit reentrancy

Proves recursive initialization fails and retry is possible after abnormal exit.

## T19 — hostile artifact

Proves every authority boundary fails closed.

## T20 — deterministic rebuild

Proves bytes/digest independent of checkout path and process.

---

# 14. Risks and Mitigations

| Risk | Severity | Mitigation |
|---|---:|---|
| Semantic and executable attribute projections diverge | Critical | One `AttributeArtifactSectionV1`; validate executable recipes against imported semantic publication |
| Artifact load accidentally reruns hooks | Critical | No hook invocation APIs in import path; test side-effecting hooks |
| Empty call evidence becomes de facto ABI | High | Persist actual evidence before declaring artifact closure |
| Materializer mutates VM before finding malformed recipe | Critical | Entire executable attribute section validated before install |
| Hidden inherited slots overlap | Critical | Owner-local schema + parent total count + ordinal test matrix |
| Bilateral Site reconstructed from runtime arm | High | Exact per-orientation Proven contract; reject missing contract |
| Query import returns same result but misses cache authority | High | Instrument actual ready-product reuse |
| Imported dependency graph is incomplete | High | Closed dependency validation + topological publication |
| Runtime attribute path becomes expensive | Medium | Post-correctness immutable plan/resolution caching |
| Reflection leaks hidden authority | High | Reflection rows remain descriptive; no runtime capability persistence |
| V14 artifact compatibility regresses | Critical | Preserve V14 bytes; run focused schema suite after artifact changes |
| ATTRIBUTES section accidentally optional | Critical | `REQUIRED` + capability coupling + hostile container tests |

---

# 15. Explicit Non-Goals

This plan does **not** authorize:

- new privileged protocols;
- new attribute syntax;
- additional storage layout features such as `@bits`;
- redesign of `StorageRepresentation<T>`;
- redesign of `DeclarationInvocation`;
- redesign of route dispatch;
- introducing runtime annotation scanning;
- replay-based artifact reconstruction;
- attribute-dependent canonical structural identity;
- unrelated artifact ABI modernization;
- unrelated testing infrastructure redesign;
- weakening existing fail-closed guards just to make artifact builds pass.

---

# 16. Completion Gates

## G0 — compatibility

```text
V14/V15 tests green
core compiles
```

## G1 — semantic authority frozen

```text
exact Site
real executable call evidence
```

## G2 — semantic transport

```text
compiler-only ATTRIBUTES works
```

## G3 — executable transport

```text
full package/Universe ATTRIBUTES carries executable half
```

## G4 — semantic artifact authority

```text
source-free downstream compilation sees AttributePublication
```

## G5 — executable trust boundary

```text
all portable recipes fully certified
```

## G6 — executable materialization

```text
Path D executes every attribute recipe family source-free
```

## G7 — incremental equivalence

```text
AttributePublication imported as ready dependency-aware query product
```

## G8 — runtime hardening

```text
getOrInit safe
frozen topology cached
```

## G9 — four-path equivalence

```text
A = B = C = D
```

## G10 — determinism

```text
same semantics → same ATTRIBUTES bytes → same artifact digest
```

## G11 — performance

```text
undecorated dispatch performs no attribute scan
```

## G12 — release certification

```text
focused suites green
workspace build/test/clippy green or explicitly reconciled
implementation records complete
```

---

# 17. Definition of Done

ATTR001.C1.P7 is complete only when all of the following are true.

## Semantic durability

- [ ] Package compiler artifacts emit semantic `ATTRIBUTES`.
- [ ] Universe compiler artifacts emit semantic `ATTRIBUTES`.
- [ ] Capability and section presence agree.
- [ ] Attribute publication imports without source.
- [ ] No privileged hook is replayed.
- [ ] Downstream compilation uses imported publication.

## Executable durability

- [ ] Package executable capture uses `finish_with_attributes()`.
- [ ] Universe executable capture uses `finish_with_attributes()`.
- [ ] Executable recipes merge into the same attribute section.
- [ ] Real call evidence is serialized.
- [ ] Executable attribute semantic pool is validated.
- [ ] Hidden layouts validate.
- [ ] Chains validate.
- [ ] Providers validate.
- [ ] Forward recipes validate.
- [ ] Representations validate.
- [ ] Registrations validate.
- [ ] Reflection rows validate.
- [ ] Package admission calls `with_attributes`.
- [ ] Universe admission calls `with_attributes`.
- [ ] Materializer reconstructs pending chains.
- [ ] Materializer reconstructs representation lowering.
- [ ] Materializer reconstructs registration lowering.
- [ ] Materializer reconstructs reflection lowering.
- [ ] Hidden layouts reconstruct source-equivalent physical offsets.
- [ ] No runtime hook replay occurs.
- [ ] Fail-closed materializer guard is removed only after all above are true.

## Dynamic correctness

- [ ] Every declaration-mediated proven user send carries exact Site.
- [ ] Bilateral orientations carry independent exact Site evidence.
- [ ] Runtime route selection changes Arm, not Site.
- [ ] No ordinary dynamic mediation path reconstructs Site from runtime route candidates.

## Incremental correctness

- [ ] `SemanticProduct::AttributePublication` reconstructs.
- [ ] Imported dependencies are retained.
- [ ] Imported product fingerprints are recomputed.
- [ ] Dependency products publish before roots.
- [ ] No-op rebuild reuses imported publication.
- [ ] Attribute edit selectively invalidates affected products.

## Runtime hardening

- [ ] Hidden-slot initialization has `INITIALIZING`.
- [ ] Reentrant same-slot initialization rejects.
- [ ] Abnormal initializer transfer clears claim.
- [ ] Hidden-slot steady-state lookup is cached.
- [ ] Frozen chain topology is cached.
- [ ] Reflection immutable projection is cached where safe.

## Certification

- [ ] Four-path equivalence matrix passes.
- [ ] Hostile artifact matrix passes.
- [ ] Deterministic build test passes.
- [ ] Undecorated dispatch no-scan invariant passes.
- [ ] Workspace certification passes or all unrelated failures are separately documented.
- [ ] `CHECKPOINT.md` reflects actual evidence.
- [ ] P7 walkthrough exists.
- [ ] P7 handoff exists.
- [ ] Stale P7 plan assumptions are reconciled.
- [ ] ATTR001 promotion recommendation is based on evidence rather than implementation presence.

---

# 18. Final Acceptance Equation

The final implementation must satisfy:

```text
Canonical source publication
    =
Incremental reused publication
    =
Semantic artifact imported publication
```

and:

```text
Source runtime pending lowering
    =
Executable artifact relocated pending lowering
```

therefore:

```text
Behavior(clean source)
    =
Behavior(incremental)
    =
Behavior(semantic artifact consumer)
    =
Behavior(executable artifact)
```

while also preserving:

```text
no hook replay
no runtime handles in artifacts
no serialized physical hidden offsets
no attribute-dependent structural identity
no silent degradation
no runtime reconstruction of compiler Site
no attribute scan on undecorated dispatch
```

---

# 19. Recommended Immediate Execution Order

The next implementation agent should execute the work in this exact dependency order:

```text
1. Re-pin and protect V14/V15 baseline.
2. Close bilateral/exact-Site residual semantics.
3. Persist real executable call evidence.
4. Add semantic ATTRIBUTES to package compiler artifacts.
5. Add semantic ATTRIBUTES to Universe compiler artifacts.
6. Change package executable capture to finish_with_attributes().
7. Change Universe executable capture to finish_with_attributes().
8. Merge executable recipes into the one ATTRIBUTES section.
9. Stage/decode ATTRIBUTES through telosc_staging/telosc_compiler_wire.
10. Integrate semantic AttributePublication import into artifact generations.
11. Strengthen executable attribute validation.
12. Attach executable attribute authority via ValidatedExecutableImage::with_attributes().
13. Implement semantic-pool and chain relocation.
14. Reconstruct module representation/registration/reflection lowering.
15. Activate owner-local hidden layout reconstruction under validated authority.
16. Retire executable attribute materialization rejection.
17. Reconstruct AttributePublication query products and dependencies.
18. Add getOrInit initialization claim.
19. Add immutable topology/resolution caches.
20. Run A=B=C=D equivalence.
21. Run hostile matrix.
22. Run determinism/no-scan/performance gates.
23. Run full certification.
24. Reconcile CHECKPOINT/walkthrough/handoff.
```

The most important sequencing rule is:

> **Do not jump directly from captured executable DTOs to VM installation. First make `ATTRIBUTES` a real compiler artifact authority, then import semantic publication, then validate executable recipes against that publication, and only then enable relocation/materialization.**

That preserves the central ATTR001 architecture: attributes remain compiler-certified semantic authority across every execution mode rather than becoming trusted serialized runtime state.