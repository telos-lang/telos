# ARTF005.C1.P1 — Continuation Handoff: Semantic Docsite Implementation

## 1. Current State Anchor

- **Worktree:** `/Users/altunhasanli/dev/phalcom/phalcom/.worktrees/semantic-docsite`
- **Branch:** `feat/semantic-docsite` (tracking `origin/feat/semantic-docsite`)
- **Current HEAD Commit:** `95612dd29effea52cb3da07d3c71e09581e94a8d` (`feat(docsite): complete A1 wire foundations and validation tests`)
- **Lifecycle Metadata:**
  - Status: `IN_PROGRESS`
  - Completion: `PARTIAL` (4 of 32 tasks completed: D1, B2, B3, A1)
  - Verification: `FOCUSED_TESTED`

---

## 2. Completed Prerequisites

1. **Task D1 (Metaclass Runtime Analysis):**
   - Read `phalcom-core/src/vm/api.rs` (`VM::create_class`) and `phalcom-core/tests/core/object_model/invariants.rs`.
   - Proved only nominal `Class` declarations receive runtime class objects / metaclasses. Trait and data declarations do not.
   - Proved `Object class -> Class` is a direct `Inherits` superclass edge in `VM::create_class`.
   - Proved `Metaclass` is a stable declaration in `packages/universe/src/object/metaclass.ph` and `Class` is in `packages/universe/src/object/class.ph`. Every metaclass emits `InstanceOf -> Metaclass`.
   - Settled **OQ-5** and **OQ-11**; updated `docs/implementation-spec/docsite/02-semantic-presentation-model.md` and `10-open-questions.md`.

2. **Task B2 (Syntax Tokens & Contrast Verification):**
   - Added `--syntax-*` CSS variables in light and dark mode in `apps/telos-docs/src/styles.css` with `@theme inline` mappings (`text-syntax-*`).
   - Adjusted `--api-type` away from red hue (oklch hue 25) to hue 190.
   - Created `apps/telos-docs/src/components/docs/semantic/semantic-token.ts` with complete `ALL_TOKEN_ROLES` and `tokenRoleClass` map.
   - Verified **AT-UI-2** (no error hues in [10, 55]), **AT-UI-3** (WCAG AA contrast >= 4.5:1 against code background), and **AT-UI-4** (all token roles mapped) via `apps/telos-docs/tests/syntax-tokens.test.ts`.

3. **Task B3 (Wadler/Oppen Signature Line Wrapping):**
   - Implemented `wrap.ts` in `apps/telos-docs/src/components/docs/semantic/wrap.ts` with greedy line breaking and delimiter lookahead (`widthUntilNextBreak`).
   - Verified **AT-UI-1** golden tests in `apps/telos-docs/tests/wrap.test.ts` across widths 120, 80, and 50.

4. **Task A1 (Wire Foundations & Referential Validation):**
   - Updated `phalcom-compiler-artifact/src/limits.rs` adding `max_presentation_references`, `max_elements_per_signature`, `max_signature_group_depth`, and `max_presentation_relationships`.
   - Updated `phalcom-compiler-artifact/src/presentation.rs` with:
     - Typed targets (`PortableApiTargetV1`, `PortableApiBinderOwnerV1`, `PortableApiFoundationV1`).
     - Reference table (`PortableApiReferenceV1`, `PortableApiReferenceKindV1`).
     - Declaration shapes (`PortableApiDeclarationShapeV1`, `PortableApiSuperclassOriginV1`).
     - Member kinds (`PortableApiMemberKindV1`, `PortableApiMutabilityV1`, `PortableApiTypeProvenanceV1`, `PortableApiMemberFlagsV1`).
     - Token roles (`PortableApiTokenRoleV1`, 13 roles).
     - Group roles (`PortableApiGroupRoleV1`, 15 roles).
     - Elements (`PortableApiSignatureElementV1`: `Token`, `GroupStart`, `GroupEnd`, `Break`).
     - Signatures (`PortableApiSignature`, `PortableApiSignatureShapeV1`).
     - Symbol & Member structures (`PortableApiSymbol`, `PortableApiMember`, `PortableApiRelationship`).
     - Section decoder with referential validation rules W4.1..W4.7 and W5 project collection.
   - Added comprehensive tests in `phalcom-compiler-artifact/tests/presentation_test.rs`:
     - **AT-PRES-3:** Byte-identical roundtrip (`encode -> decode -> encode`).
     - **AT-PRES-4:** Decoder rejects unbalanced groups, break outside active group, out-of-range reference indices, duplicate anchors, duplicate symbol IDs, non-root class without superclass, and group depth over limit.
     - **AT-PRES-5:** Stale artifact rejection with clear diagnostics (proves **OQ-1** in-place layout change is sound).
     - **AT-PRES-7:** `collect_external_projects` includes reference targets and relationship endpoints.
     - **AT-PRES-8:** Exhaustive compile-time assurance that old token kinds (`Identifier`, `Type`, `Constraint`, `Modifier`, `Text`) are completely absent.
   - Verified passing: `cargo test -p phalcom-compiler-artifact --test presentation_test` (10/10 passed).

5. **Task A3 Research Findings Settled:**
   - **T4 Verification:** Verified against live tree (`packages/universe`) that none of `Any`, `Never`, `Unit`, `Dynamic`, or the kind `Type` are module declarations in Universe. All are intrinsic `Foundation` forms (`PortableApiFoundationV1`). Recorded in `02-semantic-presentation-model.md`.
   - **Associated Type Name Lookup:** Verified that `AssociatedTypeRequirementId` maps to its source-level name directly via `snapshot.trait_surfaces.get(&req.owner).and_then(|surface| surface.associated_type(req)).map(|r| r.name.clone())`.

---

## 3. Stable Interface & Takeover Map

| Area | Symbol / Path | Interface Status |
|---|---|---|
| Wire Types | `phalcom_compiler_artifact::presentation::*` | Stable, fully tested, and committed in `95612dd29`. |
| Validation Limits | `phalcom_compiler_artifact::limits::ValidationLimits` | Stable and committed. |
| CSS Syntax Tokens | `apps/telos-docs/src/styles.css` (`--syntax-*`) | Stable, satisfies AT-UI-2/3/4. |
| Token Role Map | `apps/telos-docs/src/components/docs/semantic/semantic-token.ts` | Stable (`ALL_TOKEN_ROLES`, `tokenRoleClass`). |
| Wrapping Engine | `apps/telos-docs/src/components/docs/semantic/wrap.ts` | Stable, satisfies AT-UI-1. |

---

## 4. Inherited Architecture & Invariants (Do Not Redesign)

1. **Single Source of Semantic Truth (DS-I1, DS-I9):**
   - The compiler produces lossless, typed presentation data; the frontend renders it without parsing strings.
2. **Identity vs Presentation (DS-I2):**
   - Target (`PortableApiTargetV1`), display name (`Box<str>`), and qualified name (`Box<str>`) are distinct.
3. **Topology from Relationships Only (DS-I3, G1):**
   - `superclass`, `conformances`, and `metaclass` fields are removed from symbols. The bundle and frontend derive topology strictly from `relationships`.
4. **Context-Free Signatures (DS-I5, D5):**
   - Callables never store `@class` or `Self.`. Receiver qualification is a view decision based on `dispatch_side`.
5. **No `TypeStore::format_type` in Presentation (AT-PRES-6):**
   - `store.format_type` must NOT be called for display. The new `SemanticTypePresenter` is the sole source of type signatures.
6. **No Wildcard Matching on `TypeData` (03 §2.2):**
   - `SemanticTypePresenter` must match all 28 `TypeData` variants exhaustively without `_ =>`.
7. **Release-Age Policy (OQ-8):**
   - `@radix-ui/react-hover-card`, `@xyflow/react`, and `elkjs` must not be installed until they meet the 2-week release age requirement. Tasks B4 and E1 remain deferred; all other tasks proceed without new dependencies.

---

## 5. Known Repository Drift & Build Mode Status

- `phalcom-semantic/src/api_surface.rs` currently does not compile against the new `presentation.rs` wire schema (32 type mismatches from old `PortableApiSignatureToken`, old `PortableApiSymbol` fields, etc.).
- `phalcom-core/src/modules/canonical_artifact.rs` and `package_artifact.rs` call `PresentationSectionV1::with_api_surface` with 6 arguments instead of 7 (missing `references`).
- **Policy:** This is expected intermediate BUILD MODE state. Tasks A2 through A7 incrementally rebuild `phalcom-semantic`'s presentation layer:
  - A2 creates `SemanticTypePresenter`.
  - A4 updates symbol headers and shapes in `api_surface.rs`.
  - A5 updates member kinds, storage, and mutability.
  - A6 updates context-free callables.
  - A7 updates relationships and adds `references` to `ApiSurfaceProjection`.

---

## 6. Next Plan Objective: Task A2

**Goal:** Implement `SemanticTypePresenter` in `phalcom-semantic/src/presentation/type_presenter.rs`.

### Implementation Requirements for A2:
1. **Module Structure:**
   - Create `phalcom-semantic/src/presentation/mod.rs` and `phalcom-semantic/src/presentation/type_presenter.rs`.
   - Add `pub mod presentation;` to `phalcom-semantic/src/lib.rs`.

2. **Types to Implement in `type_presenter.rs`:**
   - `ElementSink`:
     - Struct holding `Vec<PortableApiSignatureElementV1>`.
     - Helpers: `push_token(role, text, reference)`, `push_keyword(text)`, `push_punctuation(text)`, `push_operator(text)`, `push_space()`, `break_flat(flat)`, `group(role, closure)`, `into_boxed_slice()`.
   - `BinderScope`:
     - Maps `TypeParameterId` to `(PortableApiBinderOwnerV1, u32, Box<str>)`.
     - Created per declaration/callable generic signature.
   - `ReferenceTableBuilder`:
     - Interns `PortableApiReferenceV1` (target, display_name, qualified_name, kind) and returns `u32` reference index.
     - Provides a `finish(...)` method that canonicalizes (sorts by target, deduplicates) and remaps any indices if needed.
   - `SignaturePresentationReport`:
     - Counters: `unresolved_associated_names`, `unbound_type_parameters`, `fallback_placeholders`.
     - `is_clean() -> bool`.
   - `SemanticTypePresenter<'s>`:
     ```rust
     pub struct SemanticTypePresenter<'s> {
         pub store: &'s TypeStore,
         pub snapshot: &'s SemanticSnapshot,
         pub scope: BinderScope,
         pub references: &'s mut ReferenceTableBuilder,
         pub report: &'s mut SignaturePresentationReport,
     }
     ```
     - Methods:
       - `pub fn type_term(&mut self, term: &TypeTerm, out: &mut ElementSink)`
       - `pub fn type_id(&mut self, ty: TypeId, out: &mut ElementSink)`
       - `pub fn kind(&mut self, kind: KindId, out: &mut ElementSink)`
       - `pub fn constraint(&mut self, c: &GenericConstraint, out: &mut ElementSink)`
       - `pub fn generic_parameters(&mut self, g: &GenericSignature, out: &mut ElementSink)`
       - `pub fn where_clause(&mut self, g: Option<&GenericSignature>, out: &mut ElementSink)`

3. **Exhaustive Matching on `TypeData` (28 variants, NO `_ =>`):**
   - Nominal, Applied, Never, Unit, ClassObject, StaticDomainForm, ExactCase, Union, Tuple, Record, TypePack, LabeledTypePack, CompleteTypePack, TypePackConcat, LabeledTypePackConcat, TupleFromPacks, Pack, PackFromPacks, CallableFromPacks, Callable, Family, Parameter, Lambda, SelfType, AssociatedProjection, TypeMemberProjection, ConstInt, StaticData.
   - In `AssociatedProjection`:
     - Look up source name via `self.snapshot.trait_surfaces.get(&proj.trait_ref.declaration).and_then(|s| s.associated_type(&proj.requirement)).map(|r| r.name.clone())`.
     - If found: emit `Member` token referencing `PortableApiTargetV1::AssociatedType { owner, name }`.
     - If missing: increment `report.unresolved_associated_names`, emit `Item#<index>`.

4. **Verification for A2:**
   - Unit tests covering each `TypeData` variant in `03 §2.3`.
   - Gate: **AT-ASSOC-5** (no `_ =>` wildcard, associated projection renders `<I as Iterator>::Item`).

---

## 7. Recommended First Commands for Next Agent

```sh
cd /Users/altunhasanli/dev/phalcom/phalcom/.worktrees/semantic-docsite
# Confirm clean worktree at commit 95612dd29
git status --short

# Read the presentation spec
cat docs/implementation-spec/docsite/03-signature-presentation.md

# Verify existing tests still pass
RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test

# Begin A2 implementation in phalcom-semantic/src/presentation/
```
