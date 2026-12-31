# Track 3 Plan — Coverage Algebra, Selector/Interception Proofs & Witness/LSP Tooling

- **Program:** Telos Pattern Matching Completion
- **Track:** Track 3 (Coverage Algebra, Selector/Interception Proofs & Witness/LSP Tooling)
- **Status:** Planning Artifact (read-only audit complete against live worktree `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate`)
- **Authoritative Spec Root:** `docs/workflow/plans/language/matching/spec/`

---

## 0. Scope Ownership

### 0.1 Owned Crates & Modules

| Crate | Owned Files (Existing & Planned) | Responsibility |
|---|---|---|
| `telos-common` | `src/selector.rs` (coordinated with Track 1) | Shared `RESERVED_ROOT_SELECTOR_ENCODINGS` / `is_reserved_any_root_selector` (`ROOT-PROXY-LOCAL`), selector-kind 5-way bucket slicing helpers |
| `telos-semantic` | `src/checker/coverage/{mod.rs, pattern.rs, subject.rs, domain.rs, inhabitation.rs, usefulness.rs, intervals.rs (NEW), record_domain.rs (NEW), selector_domain.rs (NEW)}` | Unified three-state pattern-space coverage, usefulness, irrefutability, inhabitation, bounded record splitting, `BigInt`/`Char` interval algebras, selector/closed-surface coverage |
| `telos-semantic` | `src/checker/selector_interception.rs (NEW)`, `src/checker/expression.rs` (match/guard coverage & interception hooks), `src/checker/pattern.rs` (`coverage_pattern_for_resolution`, `#name` disambiguation, nested OR-usefulness plumbing), `src/checker/gadt_proof.rs`, `src/types/projection.rs` (`Site::Sel`, `Arm::Arguments`, `Arm::Result` branch proof reduction) | `Symbol` vs `Selector` disambiguation, `SelectorSubjectProvenance`, single-arm and multi-arm `Invocation.selector` / `Site::Sel` refinement, `S::Pick<P>` narrowing, `ROOT-PROXY-LOCAL` exclusion |
| `telos-semantic` | `src/match_semantics.rs` (`CoverageWitness`, `PatternSpaceSummary`, `BranchProofEnvironment::selector_refinements`), `src/core_surface/identity.rs` (`DispatchUniverseIds::invocation`, `CoreDeclarationIds::selector`) | Canonical witness IR, selector branch proof IR, core identity constants |
| `telos-semantic` | `src/tooling/{mod.rs, patterns.rs, witness_format.rs (NEW)}`, `src/diagnostic_presentation.rs`, `src/editor.rs` | Authority-filtered round-trippable witness formatter (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`), `MissingCaseEditPlan`, `GeneratedMatchPlan`, `PatternCompletionContext`, `match.non-exhaustive` presentation |
| `telos-lsp` | `src/code_actions.rs`, `src/completion.rs`, `src/diagnostics.rs` | Real missing-arm quick fix backed by `MissingCaseEditPlan`, `Generate Match` code action backed by `GeneratedMatchPlan`, viewer-safe enum/pattern completion backed by `PatternCompletionContext` |

### 0.2 Owned Spec Chapters

- `guards-and-coverage.md` — full ownership (§1.3 T1077 guard exhaustiveness, §2 unified coverage lattice & three-state proofs, §3 authority-filtered round-trippable witnesses)
- `selectors-and-interception.md` — full ownership (§1–§4)
- `literals-and-ranges.md` — §§2–3 (normalized scalar identity & `Int`/`Char` discrete interval coverage)
- `products-sums-and-collections.md` — §§1–5 (coverage precision, bounded optional-field record splitting, sequence length domain, `Map` empty/non-empty, nominal projection witnesses)
- `type-tests-and-or-patterns.md` — §§1.3, 2.4 (recursive `P is T` / `TestOf<B>` coverage, per-alternative OR usefulness, proof intersection)
- `diagnostics-and-conformance.md` — owned diagnostic codes and conformance obligations below

### 0.3 Owned Invariants, Diagnostics & Conformance Rows

- **Primary Invariants:** `MATCH-I15` (T1077 guard coverage), `MATCH-I16` (three-state coverage proofs), `MATCH-I17` (authority-filtered round-trippable witnesses & tooling), `MATCH-I18` (selector/selector-pattern & `ROOT-PROXY-LOCAL` interception routing).
- **Enforced Cross-Cutting Invariants:** `MATCH-I06` (normalized literal/range coverage identity), `MATCH-I07`/`MATCH-I08`/`MATCH-I09`/`MATCH-I10`/`MATCH-I11` (product/sum/tuple/record/sequence/map coverage & witness projection), `MATCH-I12` (`TT-ONE-MEMBERSHIP-KERNEL` reuse), `MATCH-I14` (per-alternative OR usefulness & proof intersection).
- **Owned Diagnostic Codes (Spec Catalog):** `match.non-exhaustive`, `match.unreachable-arm`, `match.coverage-blocked`, `match.guard-always-false`, `match.guard-always-true`, `pattern.ambiguous-symbol-or-selector`, `pattern.type-test-always-true`, `pattern.irrefutable-if-let`, `declaration.pattern_refutable` (irrefutability oracle), `proof.refinement.escape` (selector/interception branch proofs).
- **Owned Conformance Rows:** `MC-LIT-02`, `MC-LIT-03`, `MC-LIT-04`, `MC-LIT-05`, `MC-PROD-01`, `MC-PROD-04`, `MC-PROD-07` (no-leak witnesses/diagnostics), `MC-PROD-09`, `MC-TYPE-05`, `MC-GRD-02`, `MC-GRD-03`, `MC-SEL-01`, `MC-SEL-02`, `MC-SEL-03`, `MC-SEL-04`, `MC-SEL-05`, `MC-SEL-06`, `MC-COL-03` (coverage), `MC-SITE-01` (irrefutability).

---

## Part I — Live-Codebase Exploration Report

### 1. Verified Live Inventory

#### 1.1 Coverage Engine (`telos-semantic/src/checker/coverage/`)

| File | Live Contents & Exact Anchors |
|---|---|
| `mod.rs:1-14` | Exports `domain`, `inhabitation`, `pattern`, `subject`, `usefulness` (`CoverageEngine`, `summarize_pattern`, `decompose_domain`, `open_variant_case`). |
| `pattern.rs:1-83` | `CoveragePatternArena` (`wildcard = CoveragePatternId(0)`) and 12-variant `CoveragePattern`: `Wildcard`, `Impossible`, `Blocked(BlockReason)`, `Char(char)`, `TypePredicate { target }`, `BoundedTypePredicate { bound }`, `Variant { candidates, exact_cases, fields }`, `Or(Box<[CoveragePatternId]>)`, `Tuple(Box<[(usize, CoveragePatternId)]>)`, `Product { ty, fields }`, `List { prefix, rest }`, `RecordPredicate`, `MapPredicate`. |
| `subject.rs:1-38` | `CoverageSubject { canonical: TypeId, local: LocalType }` — pairs canonical `TypeId` with query-local `LocalType` for constructor-opened rigids. |
| `domain.rs:1-633` | `DomainDecomposition` (`Empty`, `Closed`, `Char`, `ClosedWithChar`, `Open`, `Blocked`); `ConstructorHead` (`Variant`, `Tuple { arity }`, `Product { ty }`, `ListNil`, `ListCons`); `open_variant_case` (`domain.rs:64-156`) unifying GADT + local rigids via `checker/gadt_proof.rs`; `decompose_variant_domain` (`domain.rs:230-270`) fast path for non-generic plain sums; `decompose_domain` (`domain.rs:278-451`) handling `Never`, `Char`, `ExactCase`, `Tuple`, spelling-matched `List`, fixed concrete `DataInfo` nominal products (`domain.rs:373-398`), closed `EnumInfo`, and `Union`. |
| `inhabitation.rs:1-382` | Least productive fixed-point worklist (`check_inhabitation`, `check_exact_inhabitation`), charging `control.charge_step()` and one `control.charge_scc_iteration()` per worklist run. Explicitly calls out the legacy spelling-based `List` shortcut at `inhabitation.rs:195-207`. |
| `usefulness.rs:1-1766` | `CoverageEngine` (`usefulness.rs:41-54`) with `PlainEnumResidual` O(1)-per-arm fast path (`usefulness.rs:56-130`), `classify_arm` (`usefulness.rs:208-291`), `commit_arm` (`usefulness.rs:293-312`), `check_or_alternative` (`usefulness.rs:314-386`), `finalize_exhaustiveness` (`usefulness.rs:402-502`), `summarize_residual` (`usefulness.rs:504-546`), `summarize_pattern` (`usefulness.rs:571-701`), recursive `useful_internal` (`usefulness.rs:703-1197`), `useful_char_domain` (`usefulness.rs:1287-1365`), `useful_closed_constructors` (`usefulness.rs:1367-1431`), `construct_case_witness` (`usefulness.rs:1632-1671`). `MAX_COVERAGE_WITNESSES = 8` (`usefulness.rs:19`). |

#### 1.2 Coverage Callers & Semantic Products

- `telos-semantic/src/match_semantics.rs:1-317`:
  - `CoverageWitness` (`match_semantics.rs:287-297`): only 6 variants (`Char`, `Variant`, `Tuple`, `List`, `Opaque`, `Wildcard`).
  - `PatternSpaceSummary` (`match_semantics.rs:301-317`): `Empty`, `Char`, `Blocked`, `Opaque`, `Union`, `Variant`, `Tuple`, `List`.
  - `ExhaustivenessResult` (`match_semantics.rs:279-283`): `Proven`, `Missing(Box<[CoverageWitness]>)`, `Blocked(BlockReason)`.
  - `BranchProofEnvironment<R, K>` (`match_semantics.rs:236-259`): `bindings`, `equalities`, `local_bindings`, `local_equalities` — no selector/interception proof field.
- All live `CoverageEngine::new` call sites (verified via `rg`):
  1. `telos-semantic/src/checker/expression.rs:11723` (`synthesize_match_expr`)
  2. `telos-semantic/src/checker/expression.rs:1448` (`Expr::IfLet`)
  3. `telos-semantic/src/checker/expression.rs:1547` (`Expr::WhileLet`)
  4. `telos-semantic/src/checker/statement.rs:384, 470, 553` (`for` / statement pattern sites)
  5. `telos-semantic/src/checker/pattern.rs:97` (`resolve_declaration_product` irrefutability check)
  6. `telos-semantic/src/checker/pattern.rs:210` (`Pattern::Or` local usefulness check)
- `telos-semantic/src/checker/pattern.rs:1783-1872`: `coverage_pattern_for_resolution` lowers `PatternResolution` into `CoveragePatternArena`; currently maps `Record` → `RecordPredicate` (`pattern.rs:1869`) and `Map` → `MapPredicate` (`pattern.rs:1870`).
- `telos-semantic/src/checker/type_test.rs:527-582, 918-935`: `classify_pattern_type_test` and `prove_disjoint` implement `TT-ONE-MEMBERSHIP-KERNEL` for `name is T` (including `TypeTestRuntimeEvidence::RuntimeCarrier` for `TestOf<B>`).
- `telos-semantic/src/checker/control.rs:170-275, 418`: `ConditionTruth`, `analyze_condition_split_with_typed`, `diagnose_open_runtime_proof_conditions`, and `check_branch_proof_escape` already implement `TDR-0106` proof-predicate flow splitting and escape checking for `if`/`while`.

#### 1.3 Selectors, Interception & Universe Declarations

| Location | Live Fact |
|---|---|
| `telos-common/src/selector.rs:14-44, 536-565` | `SelectorBase` has only `Named(String)` and `Subscript`. `SelectorKind` has all 5 kinds (`Getter`, `Setter`, `Method`, `SubscriptGet`, `SubscriptSet`). `SelectorPattern` stores `pub base: SelectorBase` — **no wildcard-base (`#_`, `#_=(_)`, `#_(...)`, `#_...`) and no universal `#...`**. `SelectorDomain` (`selector.rs:45-282`) already has `contains`, `covers`, `intersection`, `restrict` (`SelectorDomainRestriction`), `is_within_pattern`, and `intersects`. |
| `packages/universe/src/callable/dispatch.telos:81-247` | Declares `CallSite<S>` (`type Sel: Selector`, `type Generics`, `type Arguments`, `type Result`), `Call<S> |= CallSite<S>`, `ArmOf<S> |= CallSite<S>`, `Intercepted<S> |= ArmOf<S>`, `Intercept<S>`, `TransformSend<S, FA, FR>`, `Invocation<S, Site, Arm>` (`native arguments -> Arm::Arguments`, `selector -> Selector`), and `Transformation<S, FA, FR, Site, ExposedArm>` (`arguments -> ExposedArm::Arguments`, `selector -> Selector`). |
| `packages/universe/src/bool.telos:8-13` | `Bool` is declared as `export const native data Bool { True, False }` (a two-variant closed sum!). |
| `packages/universe/src/selector.telos:35-40` | `Selector` is declared as `export const intrinsic data Selector internal(base: SelectorBase, kind: SelectorKind, slots: (*: SelectorSlot))`. |
| `telos-semantic/src/core_surface/identity.rs:195-290, 436-526` | `CoreDeclarationIds` has `bool_`, `int`, `char_`, `string`, `symbol`, `list`, `array`, `vector`, `map` (no `selector` field yet; callers use `universe_declaration(UniverseKey::Selector)`). `DispatchUniverseIds` has `call_site`, `call`, `arm_of`, `intercepted`, `mapped_arm_of`, `transformation`, `interceptor`, `transformer` — **missing `invocation`**. |
| `telos-semantic/src/checker/expression.rs:2996-3043` | `synthesize_call_key_selector` resolves `P::Sel` for `P |= CallSite<S> / Call<S> / ArmOf<S> / Intercepted<S>` to `AssociatedResolutionKind::CallKeySelector { parameter, value_type: Selector }`. |
| `telos-semantic/src/types/row.rs:187-205, 840-921` | `SurfaceRowData { entries, rest_entries, tail }` and `pick_surface_fragment(store, row, pattern)` already implement `S::Pick<P>` for closed rows (`types/projection.rs:2299-2323` wires `IntrinsicTypeOperation::ProtocolPick`). |
| `telos-core/src/modules/semantic_lowering.rs:2464-2476` | `RESERVED_ROOT_SELECTORS: [&str; 8]` (`class`, `toString`, `==(_)`, `!=(_)`, `matches(_)`, `send(_,with)`, `doesNotUnderstand(_)`, `methodFor(_)`) exists **only** in `telos-core`, inaccessible to `telos-semantic`. |

#### 1.4 Witness Formatting, Tooling & LSP

| Location | Live State |
|---|---|
| `telos-semantic/src/tooling/patterns.rs:1-164` | Defines `PatternCompletionCandidate`, `PatternCompletionContext`, `MissingCaseEditPlan`, `GeneratedMatchPlan`. `format_variant_pattern` (`patterns.rs:48-71`) checks `MemberVisibility::Public` and uses `projected_selector()`/`projected_fields()`. `MissingCaseEditPlan::from_witnesses` handles only `Char` and `Variant`, collapsing `Tuple`, `List`, `Opaque`, `Wildcard` to `_`. **Zero non-test callers in the entire workspace** (only called in `telos-semantic/tests/semantic/adts/vertical_gadt.rs:69-114`). |
| `telos-semantic/src/checker/expression.rs:11907-11913` | Emits static message `"non-exhaustive match: reachable values remain uncovered"` — never formats `ExhaustivenessResult::Missing(witnesses)`. |
| `telos-semantic/src/diagnostic_presentation.rs:150-350` | `DiagnosticPresenter::headline` / `explanation_lines` / `guidance_lines` have no `MatchNonExhaustive` witness rendering. |
| `telos-lsp/src/code_actions.rs:65-70, 119-146` | `fill_missing_match_arms_action` hardcodes `"  _ => todo()\n"` without inspecting `MatchResolution` or `MissingCaseEditPlan`. No `Generate Match` code action exists. |
| `telos-lsp/src/completion.rs:455-545` | Double-colon completion (`Owner::`) uses raw `variant_id.selector.encode()` and raw `info.constructor.parameters` without viewer visibility or `projected_fields()` filtering. No contextual match-arm pattern completion exists. |
| `telos-lsp/src/format.rs:1-262` | Formats callable/declaration/field/variant hover signatures; no pattern/witness formatting helpers. |

#### 1.5 Artifact, Proof & Incremental Schema Anchors (Cross-Track Blast Radius)

- Live artifact schema: `SEMANTIC_WORLD_SCHEMA_V78` (`telos-compiler-artifact/src/semantic/world.rs:6885`).
- Live type metadata schema: `TYPE_METADATA_SCHEMA_VERSION = 29`, `NATIVE_SURFACE_SCHEMA_VERSION = 2` (`telos-type-meta/src/header.rs:42-45`).
- Live `CoverageWitness` serialization & fingerprinting touchpoints:
  - `telos-compiler-artifact/src/semantic/world/proof.rs:559-564, 2058-2075` (`CallableCoverageWitnessV1`)
  - `telos-semantic/src/artifact/export/proof.rs:685-705`
  - `telos-semantic/src/artifact/import/proof.rs:683-695`
  - `telos-semantic/src/artifact/roots.rs:947-965`
  - `telos-semantic/src/db/fingerprint.rs:4650-4684`
- Live `BranchProofEnvironment` touchpoints:
  - `telos-semantic/src/types/proof.rs:333-351` (`ProofFreezer::proof`)
  - `telos-semantic/src/db/fingerprint.rs:4617`
  - `telos-semantic/src/artifact/{export/proof.rs, import/proof.rs, roots.rs}`
  - `telos-semantic/src/checker/gadt_proof.rs` (`merge_branch_proofs`, `apply_branch_proof`)

---

### 2. Reuse vs Refactor vs Delete/Retire Matrix

| Component | Decision | Rationale & C1/C3 Accounting |
|---|---|---|
| `PlainEnumResidual` (`usefulness.rs:56-130`) | **REUSE** | Already lands O(1)-per-arm wide payload-free sum optimization (`opt.semantic.coverage-gadt-row-budget-scaling.md`). Keep intact and add metric attribution. |
| `open_variant_case` (`domain.rs:64-156`) & `gadt_proof.rs` | **REUSE + EXTEND** | Solid GADT + local rigid opening (`C3`). Extend `apply_branch_proof` & `merge_branch_proofs` to also propagate/intersect `selector_refinements`. |
| `check_inhabitation` (`inhabitation.rs:37-382`) | **REUSE + REFACTOR** | Solid monotone worklist fixed point. Replace spelling-based `List` check (`inhabitation.rs:200`) with canonical `CoreDeclarationIds::{list, array, vector}` and recognize `Bool`, `Int`, `Record`, `Map`, `Selector`. |
| `checker/type_test.rs` (`classify_pattern_type_test`, `prove_disjoint`) | **REUSE** | Single membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`). Coverage consumes `TypeTestClassification` and `prove_disjoint` directly; never duplicates membership logic. |
| `types/row.rs::pick_surface_fragment` & `SelectorDomain` | **REUSE + EXTEND** | Already handles closed `S::Pick<P>` and `SelectorDomain::{contains, covers, is_within_pattern, intersects, restrict}`. Extend with Track 1's wildcard-base `SelectorPattern`. |
| `data_semantics.rs::NominalProductProjection` & `VariantInfo::{projected_selector, projected_fields}` | **REUSE** | Landed in `C3/P10`. Reuse as the sole viewer-projection authority in the centralized witness formatter and LSP completion. |
| `checker/control.rs::{ConditionTruth, analyze_condition_split_with_typed, check_branch_proof_escape}` | **REUSE** | Reuse directly for guard `ProvenTrue`/`ProvenFalse` classification, `TDR-0106` guard-to-body flow, and selector-proof escape checking. |
| `usefulness.rs::useful_internal` single-witness return & `construct_case_witness` | **REFACTOR** | Replace `Option<CoverageWitness>` with column-aligned `Vec<CoverageWitness>`; pack 13 params into `&mut CoverageEvalCtx`; add explicit recursion depth guard (`max_type_depth`) and per-query domain-decomposition memoization. |
| `domain.rs` (`Tuple`, `List`, `Char`, `Product`) | **REFACTOR** | Fix spelling-based `List` (`domain.rs:344`), fix open/labeled `Tuple` erasure (`domain.rs:319`), add `Bool`, `Int`, `CharRange`, `String`/`Symbol`, `Record`, `Map`, `Selector` (open + closed surface). |
| `pattern.rs::CoveragePattern` | **REFACTOR** | Replace `RecordPredicate`/`MapPredicate`/flat `TypePredicate`/`Char(char)` with full recursive domain patterns (`Bool`, `IntRange`, `CharRange`, `StringLit`, `SymbolLit`, `Selector`, `Tuple`, `Record`, `Sequence`, `Map`, recursive `TypeTest`/`RuntimeTypeTest`). |
| `telos-core/src/modules/semantic_lowering.rs:2467` `RESERVED_ROOT_SELECTORS` | **RETIRE LOCAL COPY → MOVE TO `telos-common::selector`** | Eliminate duplication so semantic interception coverage and VM proxy generation share one canonical `ROOT-PROXY-LOCAL` table. |
| `telos-lsp/src/code_actions.rs:119-146` hardcoded `"  _ => todo()\n"` | **DELETE / REPLACE** | Replace with `MissingCaseEditPlan`-driven quick fix + add `Generate Match`. |
| `telos-lsp/src/completion.rs:460-474` raw `variant_id.selector` / `info.constructor` snippet | **REFACTOR (SECURITY/PRIVACY FIX)** | Replace with viewer-filtered `projected_selector()`/`projected_fields()` (fixes live `DATA-DIAG-NO-LEAK` violation). |
| Proper `Pack` patterns (`TDR-0111`) | **AUDITED — ZERO REMNANTS IN COVERAGE** | Verified via `rg`: zero `Pack` pattern handling in `checker/coverage/`, `match_semantics.rs`, `checker/pattern.rs`, or `tooling/patterns.rs`. Guard against introducing any `Pack` domain in coverage (note: `TypeData::Pack` remains only as an internal callable-pack artifact in `types/row.rs:230` — map `Arm::Arguments` to `Tuple` shape, never a `Pack` pattern). |

---

### 3. Live Bugs, Collisions & Architectural Risks Discovered

1. **Multi-column witness truncation (`usefulness.rs:24, 1632-1665`):** `UsefulnessSearch::Useful(Option<CoverageWitness>)` returns at most one witness regardless of matrix width `n`. `construct_case_witness` drops witnesses for fields `1..k` (filling them with `Opaque`) and discards tail-column witnesses. Additionally, `finalize_exhaustiveness` (`usefulness.rs:486-490`) returns at most 1 witness when `prior_matrix` is non-empty instead of up to `MAX_COVERAGE_WITNESSES`.
2. **OR-alternative redundancy blind to prior match arms (`checker/pattern.rs:210` + `usefulness.rs:437-501`):** `Pattern::Or` creates a fresh `CoverageEngine` with an empty `prior_matrix`, so arm 1 `Some(1)` followed by arm 2 `Some(1) | Some(2)` fails to flag `Some(1)` as unreachable/redundant.
3. **List rest non-wildcard soundness bug (`usefulness.rs:1572-1589`) + spelling-based `List` matching (`domain.rs:344`):** `domain.rs:344` matches `origin_decl.name == "List"`, ignoring `Array`/`Vector` and false-positiving on user `data List<T>`. When `List { prefix: [], rest: Some(r) }` specializes on `ListCons`, `usefulness.rs:1580` binds `tail = r` instead of matching the full list against `r`, which is unsound for any non-wildcard `r` (e.g. `[*[1]]`).
4. **Open/labeled `Tuple` conflation (`domain.rs:319-339`, `usefulness.rs:1545`):** `decompose_domain` ignores `TupleType::positional_remainder`, `TupleType::labeled_remainder`, and `TupleTypeElement::label`, treating open tuples as closed fixed-arity positional tuples.
5. **`TypePredicate` coverage holes (`usefulness.rs:782-868, 937-987`):** No inner pattern `P` inside `P is T`; prior constructor rows (`true`, `false`, `Some(_)`, `0..`) are ignored when testing usefulness of a later `is T`; prior `TypePredicate` rows (`_ is Int`) fail to make later concrete literals (`0`) redundant unless subject is a top-level `TypeData::Union`.
6. **Universe `Bool` is a two-variant `data` sum (`packages/universe/src/bool.telos:8-13`):** Both `true`/`false` literal patterns and `Bool::True`/`Bool::False` variant patterns inhabit `Bool`. Coverage must unify them under one 2-value constructor head AND work when Universe enum tables are not loaded.
7. **Universe `Selector` is an `intrinsic data` product (`packages/universe/src/selector.telos:35-40`):** `domain.rs:373` would decompose `Selector` as a nominal 3-component product `(base, kind, slots)` unless `Selector` domain decomposition takes precedence for selector matching.
8. **`SelectorPattern` lacks wildcard-base forms (`telos-common/src/selector.rs:544`):** `SelectorPattern::base` is `SelectorBase` (`Named` | `Subscript`), so `#_`, `#_=(_)`, `#_=`, `#_()`, `#_(...)`, `#_...`, and `#...` cannot be represented yet. Also `SelectorPattern::intersection` (`selector.rs:1051-1063`) returns `Unrepresentable` for gapless `NamedAccessors` (`#save=`) intersected with `AnyNamed` (`#save...`).
9. **Interception `Invocation.selector` / `Site::Sel` provenance erased (`dispatch.telos:175`, `expression.rs:3027`):** Both type as plain `Selector`; neither `CoverageSubject` nor `BranchProofEnvironment` retains `(S, Site, Arm)` provenance, `ROOT-PROXY-LOCAL` exclusion, route-set narrowing (`#format(_)`), or `S::Pick<P>` refinement.
10. **LSP witness/quick-fix stubs and privacy leak (`code_actions.rs:124`, `completion.rs:460-474`, `expression.rs:11907`):** `Fill missing match arms` inserts `"  _ => todo()\n"`, `match.non-exhaustive` prints zero witnesses, `tooling/patterns.rs` is dead outside one unit test, and `completion.rs:460-474` leaks private variant names and slot-only constructor fields (`DATA-DIAG-NO-LEAK` violation).
11. **Diagnostic code & severity collisions (`diagnostic.rs:510-521` vs `diagnostics-and-conformance.md`):** Underscore vs hyphen (`match.non_exhaustive` vs `match.non-exhaustive`), `match.analysis.blocked` vs `match.coverage-blocked`, and redundant/impossible arms emitted as `Error` under three separate codes instead of `Warning` under `match.unreachable-arm`.
12. **Stack depth & missing memoization (`usefulness.rs:703`, `opt.semantic.coverage-gadt-row-budget-scaling.md`):** `useful_internal` carries 13 parameters, clones `CoveragePattern` + multiple `Vec`s per frame, has no recursion-depth cap (`max_type_depth` is unchecked in coverage), and re-runs `decompose_domain` repeatedly for identical subjects.
13. **Wildcard overriding prior `Blocked` (`usefulness.rs:513-520`):** `if !has_wildcard` allows a trailing `_` to turn a match with an earlier `Blocked` arm into `ExhaustivenessResult::Proven`, contradicting `MATCH-I16` ("`Blocked` never justifies `Exhaustive`").

---

## Part II — Architectural & Patch-Grade Implementation Plan

### 1. Plan Authority Contract (per `AGENTS.md`)

#### FIXED (Must Preserve Without Redesign)
1. **Single membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`, `MATCH-I12`):** All `P is T` / `is T` / `TestOf<B>` classification and disjointness checks in coverage consume `checker/type_test.rs` (`classify_pattern_type_test`, `prove_disjoint`, `TypeTestClassification`, `TypeTestRuntimeEvidence`). Never duplicate class/surface/generic membership checks inside `checker/coverage/`.
2. **Three-state proof discipline (`MATCH-I16`):** Every coverage query returns `Proven` / `Refuted` (or `Missing(witnesses)` / `Useful` / `NotUseful`) / `Blocked(BlockReason)`. `Blocked`, `BudgetExceeded`, `Cancelled`, and `SelectorPatternIntersection::Unrepresentable` NEVER collapse to `Impossible`, `Redundant`, or `Exhaustive`.
3. **T1077 sound guard exhaustiveness (`MATCH-I15`):** Pattern reachability runs before guard classification. `ProvenFalse` guard → unreachable + 0 space; `ProvenTrue` guard → consumes `space(P)`; runtime guard → `Useful` + **0 space**. Never add heuristic SMT/arithmetic guard complement proving.
4. **Zero `Pack` patterns (`TDR-0111`, `MATCH-I08`):** `Tuple` (two ordered lanes) and `Record` (unordered `FieldKey` map) are the sole anonymous product domains.
5. **`ROOT-PROXY-LOCAL` exclusion (`MATCH-I18`):** Reserved `Any` root selectors (`#class`, `#toString`, `#==(_)`, `#!=(_)`, `#matches(_)`, `#send(_, with)`, `#doesNotUnderstand(_)`, `#methodFor(_)`) are excluded from `Intercept<S>` / `TransformSend<S, ...>` selector domains using one shared authority table in `telos-common::selector`.
6. **Bounded polynomial Record splitting (`MC-PROD-04`):** Record coverage branches ONLY on optional keys referenced in the pattern matrix (`O_active`), abstracting untouched optional keys (`O_untouched`) plus open tails into one binary `ExtraState ∈ { Empty, NonEmpty }`.
7. **Authority-filtered round-trippable witnesses (`MATCH-I17`, `DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`):** Internal coverage retains complete state for inhabitation; all user-facing witnesses, diagnostics, quick fixes, completion items, and Generate Match skeletons pass through one centralized viewer-filtered formatter whose output parses and resolves cleanly.
8. **Zero user dispatch (`MATCH-I06`):** Scalar/range/selector/sequence/map domains rely solely on canonical semantic identities and mathematical/Unicode order.

#### MECHANICALLY FLEXIBLE (Implementer May Adapt Locally)
- Internal module layout inside `telos-semantic/src/checker/coverage/` (`intervals.rs`, `record_domain.rs`, `selector_domain.rs` vs combined helpers).
- Private helper/struct names, internal `SmallVec` vs `Vec` choices, and exact `CoverageMetrics` field layout.
- Exact heuristic for choosing between `..0` vs `..=-1` when formatting negative open-lower `IntRange` witnesses (as long as the formatted syntax is canonical and round-trips to the exact same `IntInterval`).
- Internal cache key structure for query-local domain-decomposition memoization (provided it includes `canonical`, `local` rigid identity, and `selector_provenance`).

#### VERIFY-FIRST (Check Before Coding Each Slice)
1. **Track 1 `SelectorPattern` API:** Verify exact variant names of `SelectorBasePattern` and `SelectorKindPattern::Any` once Track 1 lands `telos-common/src/selector.rs`, and verify `SelectorPattern::encode()` produces valid `#`-stripped spellings for `#_`, `#_=(_)`, `#_(...)`, `#_...`, `#...`.
2. **Track 2 `PatternResolution` & Guard IR:** Verify exact field names on `PatternResolution` for `Bool`, `Int`, `IntRange`, `CharRange`, `String`, `Symbol`, `Selector`, `SelectorPattern`, `Record` (with rest), `Tuple` (with lane rests), `Map` (empty/any/subset), recursive `TypeTest { inner, .. }`, and `MatchArm` guard classification before wiring `coverage_pattern_for_resolution` and `synthesize_match_expr`.
3. **Track 4 Artifact Schema Number:** Verify the target `SEMANTIC_WORLD_SCHEMA_V*` constant agreed with Track 4 before modifying `telos-compiler-artifact/src/semantic/world/proof.rs`.
4. **Telos Char Escape Syntax:** Verify `telos-ast` lexer's accepted character escapes (`\0`, `\n`, `\r`, `\t`, `\'`, `\\`, `\u{HEX}`) so `witness_format.rs` emits strictly lexable `Char` literals (note: Rust's `char::escape_default()` emits `\u{0}` for NUL, which Telos accepts — verify `\0` vs `\u{0}` in `telos-ast/src/lexer.rs`).

---

### 2. Concrete Data-Structure & Algorithm Designs

#### 2.1 Pillar A — Unified Coverage Lattice & Stack-Safe Matrix Engine

##### A.1 Expanded `CoveragePattern` (`telos-semantic/src/checker/coverage/pattern.rs`)

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum CoveragePattern {
    Wildcard,
    Impossible,
    Blocked(BlockReason),

    Bool(bool),
    IntRange(IntInterval),       // exact Int literal n is [n, n]
    CharRange(CharInterval),     // exact Char literal c is [ord(c), ord(c)]
    StringLit(Box<str>),         // normalized UTF-8 value
    SymbolLit(Box<str>),         // normalized interned symbol text
    Selector(SelectorPattern),   // exact #sel via SelectorPattern::exact(&sel)

    Variant {
        candidates: Box<[VariantId]>,
        exact_cases: Box<[TypeId]>,
        fields: Box<[CoveragePatternId]>,
    },
    Product {
        owner: DeclarationId,
        ty: TypeId,
        fields: Box<[(usize, CoveragePatternId)]>, // canonical DataComponentId::index
        has_discard_rest: bool,
    },
    Tuple {
        positional: Box<[CoveragePatternId]>,
        pos_rest: Option<CoveragePatternId>,
        labeled: Box<[(Box<str>, CoveragePatternId)]>,
        lab_rest: Option<CoveragePatternId>,
        complete_rest: Option<CoveragePatternId>,
    },
    Record {
        fields: Box<[(FieldKey, CoveragePatternId)]>, // sorted by FieldKey::canonical_cmp
        rest: RecordPatternRest,
    },
    Sequence {
        prefix: Box<[CoveragePatternId]>,
        rest: Option<CoveragePatternId>,
    },
    Map(MapCoveragePattern),

    /// Static positive type test `P is T` (TT-ONE-MEMBERSHIP-KERNEL).
    TypeTest {
        target: TypeId,
        inner: CoveragePatternId,
    },
    /// Runtime `TestOf<B>` carrier `P is t`. Reachability upper-bounded by `bound`;
    /// consumes ZERO residual coverage space.
    RuntimeTypeTest {
        bound: TypeId,
        inner: CoveragePatternId,
    },
    Or(Box<[CoveragePatternId]>),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RecordPatternRest {
    Closed,
    Discard,
    Capture(CoveragePatternId),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum MapCoveragePattern {
    Empty,
    Any,
    Subset(Box<[(FieldKey, CoveragePatternId)]>),
}
```

##### A.2 `Int` Arbitrary-Precision Interval Algebra (`intervals.rs`)

```rust
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum IntLower { NegInf, Included(BigInt) }

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(crate) enum IntUpper { Included(BigInt), PosInf }

/// Non-empty closed interval [lo, hi] in Z ∪ {-∞, +∞}.
/// Half-open `a..b` normalizes to `[Included(a), Included(b - 1)]` (exact BigInt).
/// `..b` normalizes to `[NegInf, Included(b - 1)]`; `a..` to `[Included(a), PosInf]`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct IntInterval {
    pub lo: IntLower,
    pub hi: IntUpper,
}
```

- **Elementary-interval partition algorithm** for column 0 of domain `Int`:
  1. Collect finite cut-points $P$ from all `IntRange(I)` in column 0 of `matrix` and `candidate`:
     - If `I.lo == Included(a)` → insert `a` into `BTreeSet<BigInt>`.
     - If `I.hi == Included(b)` → insert `b + 1` into `BTreeSet<BigInt>`.
     - Charge `control.charge_step()` per pattern visited.
  2. Sorted cut-points $p_0 < p_1 < \dots < p_{m-1}$ induce $m + 1$ pairwise-disjoint elementary intervals covering $(-\infty, +\infty)$:
     - $E_0 = (-\infty, p_0 - 1]$
     - $E_j = [p_{j-1}, p_j - 1]$ for $1 \le j < m$
     - $E_m = [p_{m-1}, +\infty)$
     - (If $m = 0$, the single interval $(-\infty, +\infty)$.)
  3. Restrict to elementary intervals $E_j$ contained in the candidate head's interval (all $m + 1$ when candidate head is `Wildcard`).
  4. **Key invariant:** Every `IntRange(I)` in `matrix` column 0 either completely contains $E_j$ or is completely disjoint from $E_j$. Therefore matrix specialization for $E_j$ simply keeps rows whose column 0 covers $E_j$ (`Wildcard`, covering `TypeTest`, or `IntRange(I)` with $E_j \subseteq I$), drops column 0, and recurses on columns `1..`.
  5. When recursion returns `Useful(tail_wits)`:
     - Construct witness for $E_j$: if $E_j = [a, a]$ emit `CoverageWitness::Int(StaticInt::new(a))`; else emit `CoverageWitness::IntRange { lo, hi }`. Prepend to `tail_wits` and return!
  6. **Complexity:** At most $2R + 1$ elementary intervals per column ($O(R \log R)$). Handles arbitrary-precision `BigInt` (`MC-LIT-04`) with zero fixed-width overflow.

##### A.3 `Char` Unicode Scalar Interval Algebra (`intervals.rs`)

- Define dense ordinal bijection over valid Unicode scalar values `[0x0000..=0xD7FF] ∪ [0xE000..=0x10FFFF]` (total cardinality `CHAR_ORD_COUNT = 0x10F800 = 1_112_064`):
  ```rust
  pub(crate) const CHAR_ORD_MAX: u32 = 0x10F7FF; // maps to '\u{10FFFF}'
  pub(crate) fn scalar_to_ord(ch: char) -> u32 {
      let cp = ch as u32;
      if cp <= 0xD7FF { cp } else { cp - 0x800 }
  }
  pub(crate) fn ord_to_scalar(ord: u32) -> char {
      let cp = if ord <= 0xD7FF { ord } else { ord + 0x800 };
      char::from_u32(cp).expect("valid dense Unicode scalar ordinal")
  }
  #[derive(Clone, Copy, Debug, Eq, PartialEq)]
  pub(crate) struct CharInterval { pub lo_ord: u32, pub hi_ord: u32 } // lo_ord <= hi_ord <= CHAR_ORD_MAX
  ```
- **Surrogate-gap proof (`MC-LIT-05`):** `scalar_to_ord('\u{D7FF}') == 0xD7FF` and `scalar_to_ord('\u{E000}') == 0xD800`. Because `0xD7FF + 1 == 0xD800`, `[0..=0xD7FF]` and `[0xD800..=0x10F7FF]` are directly adjacent and partition `[0..=CHAR_ORD_MAX]` with zero uncovered gap!
- Apply the exact same elementary-interval partition algorithm over `u32` ordinals in `[0..=CHAR_ORD_MAX]`. Witness maps single ordinal to `CoverageWitness::Char(ord_to_scalar(lo))` and multi-ordinal gap to `CoverageWitness::CharRange { lo: ord_to_scalar(lo), hi: ord_to_scalar(hi) }`.

##### A.4 `Bool`, `String`, `Symbol` Domains

- **`Bool`:** Closed 2-case domain `{ ConstructorHead::Bool(true), ConstructorHead::Bool(false) }`.
  - Normalization invariant: `CoveragePattern::Bool(true)` AND `CoveragePattern::Variant` containing canonical `Bool::True` both match `ConstructorHead::Bool(true)` (likewise `false` / `Bool::False`). Works identically whether Universe `enum_table` contains `Bool` or only core declarations are bootstrapped.
  - Witnesses: `CoverageWitness::Bool(true)` / `CoverageWitness::Bool(false)`.
- **`String` & `Symbol`:** Open infinite discrete domains (`DomainDecomposition::OpenDiscrete { ty }`).
  - Candidate `StringLit(s)` / `SymbolLit(s)`: specialize `matrix` keeping rows matching `Wildcard`, covering `TypeTest`, or equal normalized `StringLit(s)` / `SymbolLit(s)` (`MC-LIT-03`).
  - Candidate `Wildcard`: infinite domain guarantees a fresh value outside any finite set of literals; specialize `matrix` to default rows (those that match an arbitrary fresh literal: `Wildcard` and covering `TypeTest`) and recurse on columns `1..`. Witness is `CoverageWitness::Opaque(ty)`.

##### A.5 Ordered Two-Lane `Tuple` Domain (`domain.rs` + `usefulness.rs`)

- Replace live `ConstructorHead::Tuple { arity }` with `DomainDecomposition::Tuple(TupleDomain)`:
  ```rust
  pub(crate) struct TupleDomain {
      pub pos_fixed: Box<[CoverageSubject]>,
      pub pos_tail: AnonymousTupleRemainder,       // None | Unconstrained | Typed(TypeId)
      pub lab_fixed: Box<[(Box<str>, CoverageSubject)]>, // ordered!
      pub lab_tail: AnonymousTupleRemainder,
  }
  ```
- **Closed two-lane (`pos_tail == None && lab_tail == None`):**
  - Single product constructor with `P = pos_fixed.len()` positional slots followed by `L = lab_fixed.len()` ordered labeled slots.
  - Pattern matching rules:
    - Fixed positional prefix length $p$: if `pos_rest.is_none() && complete_rest.is_none()`, require $p == P$; else require $p \le P$.
    - Fixed labeled prefix labels $[l_0, \dots, l_{q-1}]$: require $q \le L$ (and $q == L$ when `lab_rest.is_none() && complete_rest.is_none()`) AND `lab_fixed[..q].labels == [l_0, ..., l_{q-1}]` **in exact order** (`MC-PROD-05`).
    - Remainder sub-patterns:
      - If `pos_rest == Some(r)` (non-wildcard): evaluate `r` against the residual closed positional tuple `(pos_fixed[p..])` (or if `r` is `Wildcard`, expand to `P - p` wildcards).
      - If `lab_rest == Some(r)`: evaluate `r` against residual closed labeled tuple `(lab_fixed[q..])`.
      - If `complete_rest == Some(r)`: evaluate `r` against residual closed two-lane tuple `(pos_fixed[p..], lab_fixed[q..])`.
  - Witness reconstructs exact `CoverageWitness::Tuple { positional, pos_open: false, labeled, lab_open: false }`.
- **Open positional and/or labeled lane (`pos_tail != None || lab_tail != None`):**
  - Positional lane decomposes over non-negative lengths `P, P+1, ..., max_p, >= max_p + 1` (identical to sequence length partition, where `>= max_p + 1` is uninhabited iff `pos_tail == Typed(Never)`).
  - Labeled lane decomposes over ordered-label prefixes referenced in column 0 + an `open_extra_labels` branch (requiring `lab_rest`, `complete_rest`, or `Wildcard`; uninhabited iff `lab_tail == Typed(Never)`).
  - Witness sets `pos_open` / `lab_open` accurately so open gaps render with `...` (e.g., `(0, ...)` or `(..., k: _)`).

##### A.6 Unordered `Record` Bounded Optional-Field Splitting (`record_domain.rs`)

Given `RecordRowData { fields, tail }`:
1. Partition `fields` into required keys $R$ and optional keys $O$.
2. **Collect referenced keys $K_{\text{ref}}$** from column 0 of `matrix` and `candidate` (descending through `Or`, `TypeTest`, and any nested closed `Record` inside `Capture(r)`).
3. Split $O$ into:
   - $O_{\text{active}} = O \cap K_{\text{ref}}$ (only optional keys inspected by at least one pattern);
   - $O_{\text{untouched}} = O \setminus K_{\text{ref}}$ (never named by any pattern in column 0).
4. **Abstract extra-key state** `ExtraState`:
   - `has_possible_extra = (tail != RecordRowTail::Closed) || !O_untouched.is_empty()` (checking that at least one untouched optional field or open tail value type is not `Never`!).
   - `extra_states = if has_possible_extra { [ExtraState::Empty, ExtraState::NonEmpty] } else { [ExtraState::Empty] }`.
5. **Demand-driven recursive split over `(active_idx, chosen_present, extra_state)`:**
   - Base case: once all discriminating keys in $O_{\text{active}}$ are assigned `Present` or `Absent` (stopping early when no remaining row in `matrix` distinguishes the remaining keys in $O_{\text{active}}$!):
     - Let $K_{\text{present}} = R \cup \text{chosen\_present}$.
     - A pattern `Record { fields: P_f, rest }` matches `(K_present, extra_state)` iff:
       1. Every key $k \in P_f$ is in $K_{\text{present}}$ (or, if `extra_state == NonEmpty` and `tail != Closed`, $k$ is admitted by `tail`'s key domain — note: keys outside $R \cup O$ can only appear when `tail != Closed`, so include such referenced tail keys in $O_{\text{active}}$ as optional keys of `tail`'s value type!).
       2. If `rest == RecordPatternRest::Closed`: `extra_state == Empty` AND $P_f.\text{keys} == K_{\text{present}}$ (exact key-set equality — closed-by-default `MC-PROD-01`, `MC-PROD-02`!).
       3. If `rest == Discard | Capture(r)`: $P_f.\text{keys} \subseteq K_{\text{present}}$ (valid for both `Empty` and `NonEmpty`!).
     - Specialize columns: expand matched keys in $K_{\text{present}}$ as child columns (plus 1 residual-record column if any row has non-wildcard `Capture(r)`), recurse on `useful_internal`.
   - **Polynomial Complexity Proof (`MC-PROD-04`):**
     - Subject: `{ id: Int, f1?: Int, ..., f30?: Int }`. Patterns: `{ id, f1, ... }` and `{ id, ... }`.
     - $R = \{\text{id}\}$, $|O| = 30$, $K_{\text{ref}} = \{\text{id}, \text{f1}\}$, so $|O_{\text{active}}| = 1$ (`f1`) and $|O_{\text{untouched}}| = 29$.
     - Splitting examines `f1 ∈ {Present, Absent}` × `ExtraState ∈ {Empty, NonEmpty}` = at most **4** leaves (actually 2, because neither arm is `Closed`, so `ExtraState` is not even discriminated!). Time is $O(|R| + |O| + |K_{\text{ref}}| \cdot \text{rows})$ — strictly polynomial, completely avoiding $2^{30}$ blowup.
   - **Witness construction:** emit `CoverageWitness::Record { fields: [(k, child_wit_k) for k in K_present], has_rest: extra_state == NonEmpty }`. For `{ id: Int, tag?: String }` missing `{ id }`, emits `{ id: _ }` (`has_rest = false`); for open `{ id: Int, ... }` missing `{ id, ... }`, emits `{ id: _, ... }` (`has_rest = true`).

##### A.7 Recognized Sequences (`List`/`Array`/`Vector`) & `Map`

- **Sequence Domain (`domain.rs` + `usefulness.rs`):**
  - Identify strictly by canonical `DeclarationId`: `owner == core_ids.list || owner == core_ids.array || owner == core_ids.vector` (retiring `origin_decl.name == "List"` at `domain.rs:344`!).
  - **Normalization fix for `[*r]`:** Before specialization, normalize `CoveragePattern::Sequence { prefix: [], rest: Some(r) }` directly to `r`! (Eliminates the live `ListCons` bug on non-wildcard rest patterns like `[*[1, 2]]`.)
  - **Length-partition decomposition:**
    - Compute $K = \max(\{ \text{prefix.len()} \mid \text{Sequence in col 0 of matrix or candidate} \})$.
    - Check element inhabitation of `elem_ty`: if `Uninhabited` (`List<Never>`), only length `0` is reachable!
    - Otherwise, test exact lengths $L = 0, 1, \dots, K$ and one open tail case `LenAtLeast(K + 1)`:
      - Exact length $L$: `Sequence { prefix, rest }` matches iff `(rest.is_none() && prefix.len() == L) || (rest.is_some() && prefix.len() <= L)`. Expands into $L$ element columns (filling positions `prefix.len()..L` from `rest`: `Wildcard` if `rest == Some(Wildcard)`, or recursive expansion if `rest` is a nested `Sequence`!).
      - Open tail `>= K + 1`: matches iff `rest.is_some()` (expanding `prefix` into the first `prefix.len()` columns, wildcards up to `K + 1`, and checking non-wildcard `rest` against `Sequence` tail).
    - Witnesses: `CoverageWitness::Sequence { elements, open_tail: false }` for exact length $L$; `CoverageWitness::Sequence { elements, open_tail: true }` for `>= K + 1` (e.g., `[_, _, ...]`).
- **`Map` Domain:**
  - Identify strictly by canonical `core_ids.map`.
  - Decompose into 2 constructors: `ConstructorHead::MapEmpty` and `ConstructorHead::MapNonEmpty`.
  - `MapCoveragePattern::Empty` matches `MapEmpty` only.
  - `MapCoveragePattern::Any` matches both `MapEmpty` and `MapNonEmpty`.
  - `MapCoveragePattern::Subset(entries)`:
    - Candidate `Subset`: check each entry value pattern against `V` (if any entry value is `Impossible` against `V`, the whole `Subset` is `Impossible`!); otherwise check usefulness against prior rows covering `MapNonEmpty` (`Wildcard`, `Map(Any)`, covering `TypeTest`).
    - When in `matrix`: `Subset` NEVER matches `MapEmpty` and NEVER covers `MapNonEmpty` (dropped when specializing `MapNonEmpty` for a subsequent `Wildcard`/`Map(Any)` candidate — `MC-COL-03`).
  - Witnesses: `CoverageWitness::MapEmpty` (`Map {}`) and `CoverageWitness::MapNonEmpty` (`Map { ... }`).

##### A.8 Recursive `P is T`, `TestOf<B>`, Guarded Arms (T1077) & Per-Alternative OR Usefulness

- **Recursive `P is T` (`CoveragePattern::TypeTest { target, inner }`):**
  - Narrow subject: `S' = narrow_subject(store, hierarchy, head_subject, target)` using `checker/type_test::prove_disjoint` and subtype check:
    - If `prove_disjoint(S, T)` → `NotUseful` (`Impossible`).
    - If `S <: T` → `S' = S`.
    - Else if `T <: S` → `S' = T`.
    - Else → `S' = store.intersection(&[S, T])` (and for union `S = M_1 | ... | M_k`, filter out members disjoint from `T`!).
  - Rewrite candidate head to `inner` under subject `S'`.
  - Specialize `matrix` column 0 against `S'`:
    - Prior `Wildcard` → stays `Wildcard`.
    - Prior `TypeTest { target: T_p, inner: P_p }`:
      - If `S' <: T_p` proven → rewrite to `P_p`!
      - Else if `prove_disjoint(S', T_p)` → drop row!
      - Else if `T_p` is a union → split into members matching `S'`.
      - Else → drop row conservatively (since `T_p` does not cover all of `S'`; when `inner == Wildcard` and `S'` is a union, split `S'` across its members first so partial union covers like `Int` + `String` covering `Int | String` succeed!).
    - Prior `RuntimeTypeTest` → **always dropped** (consumes zero space!).
    - Prior constructor/range/literal rows → **retained unchanged** so prior constructors (e.g., `true`, `false`, or `..0`, `0..`) properly cover a subsequent `is Bool` or `is Int`!
  - Symmetrically, when candidate head is a concrete constructor/literal/range (e.g., `0` on `Any`) and a prior row in `matrix` is `TypeTest { target: T_p, inner: P_p }`:
    - Let `C_ty` be the canonical type of the candidate constructor (`Int` for `0`, `Bool` for `true`, `Option<T>::Some(_)` for `Some(_)`).
    - If `C_ty <: T_p` proven → rewrite that prior row's head to `P_p` before specializing on the candidate constructor! (Makes `_ is Int` followed by `0` cleanly `Redundant`!)
  - When candidate head is `Wildcard` and `matrix` contains `TypeTest` rows on a `Union` subject `M_1 | ... | M_k`: split by member `M_i`; if `M_i` is uncovered and `M_i != head_subject`, emit `CoverageWitness::TypeTest { target: M_i, inner: Box::new(member_wit) }` (formatting as `is String` or `Some(_) is Option<Int>`!).
- **Runtime `TestOf<B>` (`CoveragePattern::RuntimeTypeTest { bound, inner }`):**
  - Reachability: check `inner` under `narrow_subject(S, bound)` against prior rows covering `S & bound`. If `prove_disjoint(S, bound)` → `Impossible`.
  - Space consumption: **ZERO**. Never matches in `matrix` for subsequent arms or exhaustiveness (`MC-TYPE-05`).
- **Guarded Arms `P if G` (T1077, `MATCH-I15`, `MC-GRD-02`, `MC-GRD-03`):**
  - Add `GuardCoverageEffect` enum passed by `synthesize_match_expr`:
    ```rust
    pub(crate) enum GuardCoverageEffect {
        Unguarded,
        ProvenTrue,
        ProvenFalse,
        Runtime,
    }
    ```
  - Classification order per arm `i`:
    1. Run `engine.classify_arm_with_or_diagnostics(..., coverage_pat)` BEFORE checking `G`. If `Impossible` or `Redundant`, arm is unreachable (`match.unreachable-arm`); skip committing.
    2. Classify `G` (using Track 2's static constant/proof classifier reusing `control::condition_truth`, `TypeTestAnalysis::constant_result`, `MatchTestAnalysis::constant_result`, and `TDR-0106` closed proof evaluation):
       - `ProvenFalse` → emit `match.guard-always-false` (Warning); arm unreachable; **do NOT call `engine.commit_arm`**.
       - `ProvenTrue` → emit `match.guard-always-true` (Warning); **call `engine.commit_arm(coverage_pat)`**.
       - `Runtime` → arm is `Useful`; **do NOT call `engine.commit_arm`** (residual $R_{i+1} = R_i$).
- **Per-Alternative OR Usefulness (`MATCH-I14`):**
  - Remove the isolated `CoverageEngine::new` inside `checker/pattern.rs:210`!
  - Introduce `CoverageEngine::check_arm_or_alternatives(...)` which walks the arm's `CoveragePattern` tree against the LIVE `self.prior_matrix` (representing $R_i$):
    - For top-level `Or(alts)`: initialize `running_matrix = self.prior_matrix.clone()`, iterate `alt` in `alts`:
      - Check `useful_internal(&[], &[alt], ...)` (impossible?) and `useful_internal(&running_matrix, &[alt], ...)` (redundant against earlier arms OR earlier alternatives in this OR!).
      - Record `PatternUsefulness` per alternative index so `synthesize_match_expr` emits `match.unreachable-arm` on that exact alternative's `SourceRange`!
      - Push `vec![alt]` onto `running_matrix` (updating $R^{(k)} = R^{(k-1)} \setminus \text{space}(P_k)$).
    - For nested `Or` inside constructors (e.g., `Some(1 | 2)` after prior arm `Some(1)`): recursively specialize `running_matrix` down to the nested column before checking alternatives!
- **Stack Safety & Budget Hygiene (`opt.semantic.coverage-gadt-row-budget-scaling.md`):**
  - Refactor `useful_internal` into `CoverageEvalCtx<'a>` holding immutable references (`declarations`, `hierarchy`, `enum_table`, `data_table`, `control`) + mutable references (`store`, `rigids`, `arena`, `metrics`, `domain_cache`), passing only `(matrix, candidate, subjects, proof, depth)` on the call stack.
  - Enforce `depth > control.budget.max_type_depth` → `UsefulnessSearch::Blocked(BlockReason::BudgetExceeded(BudgetReport::new(BudgetKind::TypeDepth, ...)))`, preventing default-stack overflow on deep recursive ADTs (like canonical `Result` self-match) while failing closed under `MATCH-I16`.
  - Memoize `decompose_domain` per `(CanonicalSubject, LocalType, Option<SelectorSubjectProvenance>)` inside `CoverageEngine` (reset only when `store` changes; no cross-query leak).
  - Fix `finalize_exhaustiveness` wildcard + blocked interaction: if `self.blocked.is_some()`, return `ExhaustivenessResult::Blocked(reason)` unconditionally (never let a trailing `_` hide an earlier arm's `Blocked` proof!).
  - Multi-witness collection: when `finalize_exhaustiveness` finds a witness `w_1`, collect up to `MAX_COVERAGE_WITNESSES` (8) distinct witnesses by splitting top-level constructors/intervals (for `Closed`, `Int`, `Char`, `Bool`, `ClosedSurface`, `Record`) or appending `pattern_from_witness(w_k)` to a scratch matrix up to 8 iterations (bounded by `control.charge_step()`).

---

#### 2.2 Pillar B — Selector & Interception Proofs (`MATCH-I18`)

##### B.1 Shared Reserved Root Selector Authority (`telos-common/src/selector.rs`)

Move `RESERVED_ROOT_SELECTORS` from `telos-core/src/modules/semantic_lowering.rs:2467-2476` into `telos-common/src/selector.rs`:
```rust
pub const RESERVED_ROOT_SELECTOR_ENCODINGS: [&str; 8] = [
    "class",
    "toString",
    "==(_)",
    "!=(_)",
    "matches(_)",
    "send(_,with)",
    "doesNotUnderstand(_)",
    "methodFor(_)",
];

pub fn is_reserved_any_root_selector(selector: &Selector) -> bool {
    let encoded = selector.encode();
    RESERVED_ROOT_SELECTOR_ENCODINGS.contains(&encoded.as_str())
}
```
Update `telos-core/src/modules/semantic_lowering.rs` to import `telos_common::selector::RESERVED_ROOT_SELECTOR_ENCODINGS`.

##### B.2 `Symbol` vs Getter-`Selector` Disambiguation (`MC-SEL-05`)

In `telos-semantic/src/checker/pattern.rs` (when resolving Track 1's ambiguous `#name` AST node):
1. Look up `symbol_ty = ctx.core_type(&ctx.core_ids.symbol)` and `selector_ty = ctx.core_type(&ctx.core_ids.selector)`.
2. Determine domain overlap against `subject`:
   - `may_be_selector = subject.selector_provenance.is_some() || (!matches!(ctx.store.get(subject.canonical), TypeData::Never) && !prove_disjoint(ctx.store, &ctx.hierarchy, subject.canonical, selector_ty))` (note: `Any` and `Dynamic` yield `true`).
   - `may_be_symbol = subject.selector_provenance.is_none() && (!matches!(ctx.store.get(subject.canonical), TypeData::Never) && !prove_disjoint(ctx.store, &ctx.hierarchy, subject.canonical, symbol_ty))` (note: `Any` and `Dynamic` yield `true`).
   - Also check `knowledge`: if `TypeKnowledge::Dynamic(_)` → both `may_be_selector` and `may_be_symbol` are `true`!
3. Dispatch:
   - `(true, false)` → resolve to `PatternResolution::Selector(Selector::getter(name))`!
   - `(false, true)` → resolve to `PatternResolution::Symbol(name)`!
   - `(true, true)` → emit error `pattern.ambiguous-symbol-or-selector` with guidance `"write \`#{name} is Symbol\` or \`#{name} is Selector\`"` and return blocked/error sentinel!
   - `(false, false)` → resolve to `PatternResolution::Symbol(name)` (coverage marks it `Impossible` → `match.unreachable-arm`).
4. Unambiguous selector spellings (`#name=(_)`, `#f(_)`, `#[_]`, `#f...`, `#name=`, `#_`, `#_=(_)`, `#...`, `#+(_)`, `#-`) bypass disambiguation and resolve directly as `Selector` / `SelectorPattern` (`MC-SEL-06`).

##### B.3 Open `Selector` 5-Way Partition Coverage (`selector_domain.rs`, `MC-SEL-04`)

Represent open `Selector` domain as 5 disjoint `SelectorKind` buckets:
```rust
const ALL_SELECTOR_KINDS: [SelectorKind; 5] = [
    SelectorKind::Getter,
    SelectorKind::Setter,
    SelectorKind::Method,
    SelectorKind::SubscriptGet,
    SelectorKind::SubscriptSet,
];
```
- Helper `slice_selector_pattern_for_kind(pat: &SelectorPattern, kind: SelectorKind) -> Option<SelectorPattern>` projects any `SelectorPattern` onto one exact `SelectorKind` bucket (returning `None` if disjoint from `kind`):
  - `#...` → universal pattern in all 5 buckets (`#_`, `#_=(_)`, `#_(...)`, `#[...]`, `#[...]=(_)`).
  - `#_...` → universal in `Getter`, `Setter`, `Method`; `None` in `SubscriptGet`, `SubscriptSet`.
  - `#[...]=` → universal in `SubscriptGet`, `SubscriptSet`; `None` in named kinds.
  - `#_=` → universal in `Getter`, `Setter`.
  - `#save...` → exact `#save` in `Getter`, exact `#save=(_)` in `Setter`, `#save(...)` in `Method`.
- **Coverage evaluation for `DomainDecomposition::OpenSelector`:**
  - When candidate head is `Wildcard` or `Selector(cand_pat)`:
    - Iterate `kind` in `ALL_SELECTOR_KINDS`:
      - Project `cand_slice = slice(cand_pat, kind)` (skip if `None`; for `Wildcard`, use the bucket's universal pattern).
      - Project every row in `matrix` column 0 onto `kind` (`Wildcard` → bucket universal; `Selector(p)` → `slice(p, kind)`).
      - Check whether prior rows in `kind` cover `cand_slice`:
        1. If any prior row has `prior_slice.subsumes(&cand_slice)` (using Track 1's extended `SelectorPattern::contains`), specialize columns `1..` on all covering rows; if columns `1..` are covered, this bucket is covered!
        2. If `cand_slice` is a named-base or universal pattern and prior rows contain only concrete-named patterns (e.g., `#save...`), since named bases are infinite, there ALWAYS exists a fresh base name not mentioned in `matrix`! So specialize columns `1..` on only the wildcard-base prior rows that cover `cand_slice` — if uncovered, bucket is uncovered with witness `CoverageWitness::SelectorPattern(cand_slice)`!
        3. If a prior row has `cand_slice.intersection(prior_slice) == SelectorPatternIntersection::Unrepresentable` and no prior row subsumes `cand_slice`:
           - For arm usefulness: cannot prove `Redundant`; treat as `Useful` (if fresh witness exists outside the crossing overlap) or `Blocked(BlockReason::ReflectionBoundary)` (never collapse `Unrepresentable` to `Redundant` or `Impossible`!).
           - For exhaustiveness: never mark bucket `Covered`; retain as uncovered/blocked!
    - **Verification on `MC-SEL-04`:**
      - Arm 1 (`#_=(_) | #[...]=(_)`): covers `Setter` and `SubscriptSet` universally.
      - Arm 2 (`#save... | #delete...`): projects into `Getter(#save|#delete)`, `Setter(...)` (covered), `Method(#save(...)|#delete(...))`. Both `Getter` and `Method` have zero covering prior rows → Arm 2 is **`Useful`**!
      - Arm 3 (`#_ | #_(...) | #[...]`): covers `Getter`, `Method`, `SubscriptGet` universally.
      - Exhaustiveness: all 5 buckets have universal prior rows → **`ExhaustivenessResult::Proven`**!

##### B.4 Interception Provenance & Closed-Surface Coverage (`selector_interception.rs`, `MC-SEL-01..03`)

1. **Extend `DispatchUniverseIds`** (`telos-semantic/src/core_surface/identity.rs:436`) with `pub invocation: DeclarationId` (`universe.callable.dispatch::Invocation`) and `CoreDeclarationIds` with `pub selector: DeclarationId` (`UniverseKey::Selector`).
2. **Extend `CoverageSubject`** (`checker/coverage/subject.rs`) with:
   ```rust
   pub selector_provenance: Option<SelectorSubjectProvenance>,
   pub arm_arguments_provenance: Option<ArmArgumentsProvenance>,
   ```
   where:
   ```rust
   #[derive(Clone, Debug, Eq, PartialEq)]
   pub(crate) struct SelectorSubjectProvenance {
       pub surface: TypeId,
       pub site_param: Option<TypeParameterId>,
       pub arm_param: Option<TypeParameterId>,
       pub invocation_binding: Option<BindingId>,
       pub exclude_reserved_root: bool,
   }

   #[derive(Clone, Debug, Eq, PartialEq)]
   pub(crate) struct ArmArgumentsProvenance {
       pub arm_param: TypeParameterId,
       pub surface: TypeId,
       pub selector: Selector,
       pub candidate_arms: Box<[ResolvedInterceptArm]>,
   }
   ```
3. **Provenance Extraction (`coverage_subject_for_expression` in `expression.rs:11665`):**
   - **Site 1 (`Site::Sel` / `Arm::Sel`):** Inspect `ctx.associated_resolutions.get(&expr_id)` for `AssociatedResolutionKind::CallKeySelector { parameter, .. }`. Look up `parameter |= CallSite<S> / Call<S> / ArmOf<S> / Intercepted<S>` in `ctx.effective_generic_evidence()` to recover `S` (checking active `BranchProofEnvironment` for any outer `S::Pick<P>` narrowing!). Set `exclude_reserved_root = true` iff bounded by `Intercepted<S>` or inside `Intercept<S>` / `TransformSend<S, ...>`.
   - **Site 2 (`invocation.selector` / `transformation.selector`):** When scrutinee is a `#selector` getter send whose receiver has type `Applied { origin: Invocation, arguments: [S, Site, Arm] }` (or `Transformation<S, FA, FR, Site, ExposedArm>` → effective surface `TransformedSurface<S, FA, FR>`), extract `(S, Site, Arm, receiver_binding)` with `exclude_reserved_root = true`! Apply any active outer `S::Pick<P>` refinement on `Site`/`Arm` from `ctx.active_selector_refinements`.
   - **Site 3 (`invocation.arguments` inside a multi-arm `#sel` branch — `MC-SEL-03`):** When scrutinee is an `#arguments` getter send whose receiver has `Arm` narrowed by an active `SelectorRefinementKind::Exact { selector, resolved_arms }` with `resolved_arms.len() > 1`, construct the subject canonical type as `store.union(&[arm.arguments_tuple for arm in resolved_arms])` and attach `ArmArgumentsProvenance { arm_param, surface, selector, candidate_arms: resolved_arms }`!
4. **Closed-Surface Decomposition (`DomainDecomposition::ClosedSurface`):**
   - Normalize `surface` via `normalize_type` (resolving protocol aliases, `T::Surface`, `S::Pick<P>`, `TransformedSurface<...>`).
   - If `TypeData::Surface(row_id)` (or unfolded `RecursiveSurface(row_id)`) with `row.tail == SurfaceRowTail::Closed`:
     - Exact entries: `row.entries.iter().filter(|e| !(exclude_reserved_root && is_reserved_any_root_selector(&e.selector)))` (retains BOTH required and optional entries!).
     - Rest entries: `row.rest_entries.iter()` (each `SurfaceRestDomain`).
     - **Arm usefulness:**
       - Reserved root selector pattern (e.g. `#toString`) when `exclude_reserved_root == true`: matches 0 exact entries and 0 rest entries → `NotUseful` (`Impossible` → `match.unreachable-arm`) (`MC-SEL-01`).
       - Otherwise, check whether pattern matches at least one uncovered exact entry OR intersects at least one uncovered rest entry (`domain.intersects(pat)`).
       - If pattern partially overlaps a rest entry such that remaining difference is `Unrepresentable`, mark rest entry as `PartiallySliced` (never `Covered`!), and if a later pattern overlaps only a `PartiallySliced` entry without proven containment, return `Blocked(BlockReason::ReflectionBoundary)` rather than fabricating `Redundant`.
     - **Exhaustiveness:** `Proven` iff every exact entry is matched by an earlier unguarded arm AND every rest entry has an earlier unguarded arm with `domain.is_within_pattern(pat)` (or exact covering partition).
     - **Witnesses:** uncovered exact entries → `CoverageWitness::Selector(entry.selector.clone())`; uncovered rest entries → `CoverageWitness::SelectorPattern(domain_to_pattern(domain))` (up to `MAX_COVERAGE_WITNESSES`).
   - If `surface` has an open tail (`SurfaceRowTail::Open`, `Parameter(_)`, or generic `TypeData::Parameter(S)`): fall through to `DomainDecomposition::OpenSelector` (5-way partition).
5. **Branch Proof Refinement & Type Reduction (`MC-SEL-02`, `MC-SEL-03`, §4.3):**
   - Extend `BranchProofEnvironment<R, K>` (`match_semantics.rs:236`) with `pub selector_refinements: Box<[SelectorBranchRefinement]>` (default empty).
   - Compute `SelectorBranchRefinement` per reachable selector arm:
     - **Exact `#sel`:**
       - Look up effective route in normalized `S`:
         - `EffectiveSurfaceRoute::Exact(entry)` → extract `resolved_arms` from `entry.arms` (each `CallableType` → `(arguments_tuple, return_type)`).
         - `EffectiveSurfaceRoute::Declared(rest)` → specialize rest arm to exact `#sel` via `types/row.rs` (`exact_rest_argument_types` / `specialize_declared_rest_domain_arm`), yielding `resolved_arms`.
       - Emit `SelectorRefinementKind::Exact { selector, narrowed_surface, resolved_arms }`.
       - **Single-arm (`resolved_arms.len() == 1`):** also emit canonical `TypeConstraint::Equivalent` equations into `BranchProofEnvironment::equalities`:
         - `Site::Sel == exact(#sel)` and `Arm::Sel == exact(#sel)`
         - `Arm::Arguments == resolved_arms[0].arguments_tuple`
         - `Arm::Result == resolved_arms[0].result_type`
         Note: **DO NOT** conflate `Site::Arguments` with `Arm::Arguments` (`CALL-NO-ARM-CONFLATION`, `typed-dispatch.md` §5)! Only `Arm::Arguments` and `Arm::Result` reduce from declared single-arm evidence.
       - **Multi-arm (`resolved_arms.len() > 1`):** emit `Site::Sel == exact(#sel)` and `Arm::Sel == exact(#sel)`, keep `resolved_arms` in `SelectorRefinementKind::Exact` without collapsing `Arm::Arguments`/`Arm::Result`!
     - **Selector pattern `P`:**
       - Compute `narrowed_surface` via `types/row.rs::pick_surface_fragment(store, row, &P)` when `S` is concrete closed, or construct symbolic `TypeMemberProjection(S, ProtocolPick, [ConstTerm::SelectorPattern(P)])` when `S` is open/generic.
       - **Single-exact-selector collapse (§4.3):** if `narrowed_surface` is a closed `SurfaceRowData` with `rest_entries.is_empty()` and `entries.len() == 1`, promote directly to `SelectorRefinementKind::Exact` for that single entry!
       - Otherwise emit `SelectorRefinementKind::Pattern { pattern: P, narrowed_surface }`.
   - **Nested `invocation.arguments` refinement (`MC-SEL-03`):**
     - When analyzing an arm of `match invocation.arguments` with `ArmArgumentsProvenance { arm_param, candidate_arms, .. }`:
       - Filter `candidate_arms` to those whose `arguments_tuple` is compatible with the arm's `CoveragePattern` (using `useful_internal` / `prove_disjoint` — zero duplicate logic!).
       - If filtered set has **exactly 1** surviving arm `arm_k`, add `Arm::Arguments == arm_k.arguments_tuple` and `Arm::Result == arm_k.result_type` to that nested arm's `BranchProofEnvironment`!
       - If filtered set has $> 1$ surviving arms, keep the narrower `ArmArgumentsProvenance` for deeper nesting.
   - **Hook into `gadt_proof::apply_branch_proof` & `types/projection.rs::normalize_projection`:**
     - `apply_branch_proof` checks `TypeData::AssociatedProjection(proj)` against `proof.equalities` (reducing `Arm::Arguments`, `Arm::Result`, `Site::Sel`, `Arm::Sel` whenever an active equality binds that projection!).
     - Inside `synthesize_match_expr` (`expression.rs:11820`), `branch_expected` already runs `apply_branch_proof(ctx.store, &proof, expected_ty)` and sets `dependent_contextual_result |= specialized != expected_ty`! Also push `proof.selector_refinements` onto a scoped `ctx.active_selector_refinements` stack (restored alongside `ctx.active_local_constraints` at `expression.rs:11839`), so:
       - `invocation.arguments` and `invocation.proceed()` inside the arm see the reduced `Arm::Arguments` and `Arm::Result`!
       - `check_branch_proof_escape` (`control.rs:418`) rejects any branch-local `Site::Sel`/`Arm` proof escaping the arm (`proof.refinement.escape`).
   - **OR-pattern proof intersection (`pattern_common_proof` in `expression.rs:12046`):**
     - Intersect `selector_refinements` across **reachable** alternatives only (skipping `Impossible`/`Redundant` alternatives per `MATCH-I14`). Equalities common to all reachable alternatives survive; differing exact selectors drop exact equality.

---

#### 2.3 Pillar C — Authority-Filtered Round-Trippable Witnesses & LSP Tooling (`MATCH-I17`)

##### C.1 Canonical Semantic `CoverageWitness` IR (`telos-semantic/src/match_semantics.rs`)

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoverageWitness {
    Wildcard,
    Bool(bool),
    Char(char),
    CharRange { lo: char, hi: char },
    Int(crate::scalar::StaticInt),
    IntRange { lo: Option<crate::scalar::StaticInt>, hi: Option<crate::scalar::StaticInt> },
    Selector(telos_common::selector::Selector),
    SelectorPattern(telos_common::selector::SelectorPattern),
    Variant {
        variant: VariantId,
        exact_case: TypeId,
        fields: Box<[CoverageWitness]>,
    },
    Product {
        owner: DeclarationId,
        ty: TypeId,
        fields: Box<[(usize, CoverageWitness)]>,
    },
    Tuple {
        positional: Box<[CoverageWitness]>,
        pos_open: bool,
        labeled: Box<[(Box<str>, CoverageWitness)]>,
        lab_open: bool,
    },
    Record {
        fields: Box<[(FieldKey, CoverageWitness)]>,
        has_rest: bool,
    },
    Sequence {
        elements: Box<[CoverageWitness]>,
        open_tail: bool,
    },
    MapEmpty,
    MapNonEmpty,
    TypeTest {
        target: TypeId,
        inner: Box<CoverageWitness>,
    },
    Opaque(TypeId),
}
```
Update `PatternSpaceSummary` (`match_semantics.rs:301`) compatibly (adding `Bool`, `Int`, `IntRange`, `CharRange`, `Selector`, `SelectorPattern`, `Record`, `MapEmpty`, `MapNonEmpty`) and update `witness_to_summary` (`usefulness.rs:548`).

##### C.2 Single Centralized Witness Formatter (`telos-semantic/src/tooling/witness_format.rs`, NEW)

All diagnostic messages, `MissingCaseEditPlan`, `GeneratedMatchPlan`, and LSP quick fixes call ONE authority-checked formatter:

```rust
pub struct WitnessFormatOptions<'a> {
    pub viewer: &'a ModuleId,
    pub viewer_package: Option<ResolvedProjectId>,
    pub qualify_variants: bool,
    pub emit_placeholder_bindings: bool, // false in diagnostics (`_`), true in IDE quick fixes/generate match
    pub union_subject: bool,             // true when Opaque(T) should render `is T` instead of `_`
}

pub fn format_coverage_witness(
    witness: &CoverageWitness,
    store: &TypeStore,
    enum_table: &EnumSemanticTable,
    data_table: &DataSemanticTable,
    options: &WitnessFormatOptions<'_>,
) -> FormattedWitness // { syntax: String, observable_variant: Option<VariantId>, collapsed_to_wildcard: bool }
```

**Strict Rendering & Privacy Rules (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`, `MATCH-I17`):**
1. **`Variant`:**
   - Check viewer access to `variant.visibility.name` (using canonical module/package visibility rules, NOT only `MemberVisibility::Public`, so same-module `private` / `module` variants still format accurately for authorized viewers while failing closed for weaker viewers!).
   - If name inaccessible → collapse to `_` (`collapsed_to_wildcard = true`).
   - If singleton → `Owner::Name` (or `Name` if `!qualify_variants`).
   - If constructor and `variant.visibility.payload` inaccessible → collapse to `_` (or `Owner::Name*` only when family is visible and safe; never reveal payload count/labels!).
   - Otherwise iterate **only** `variant.projected_fields()` (skipping slot-only `_hidden` fields): recursively format `fields.get(phys_idx)` (or binding name when `emit_placeholder_bindings && child == Wildcard`), prepending `external_label: ` when present.
   - Coalescing in `MissingCaseEditPlan` / `GeneratedMatchPlan`: deduplicate by projected `(owner, projected_selector)` and rendered string; if multiple exact variants project identically, emit once with `variant: None` (never leak hidden overload identity).
2. **`Product`:**
   - Form `NominalProductProjection::form(store, info, ty, |comp| viewer_can_project(viewer, viewer_package, comp))`.
   - If unavailable or non-concrete → collapse to `_`.
   - Iterate **only** visible `projection.materialized.components`:
     - All-hidden (`components.is_empty()`): emit `Owner()` (`DataShape::Tuple`) or `Owner {}` (`DataShape::Record`).
     - Ordered `DataShape::Tuple`: `Owner(w_0, label: w_1, ...)` using each component's canonical index lookup in `witness.fields`.
     - Unordered `DataShape::Record`: `Owner { k_0: w_0, ... }` (using `FieldKey` formatting).
   - Never mention hidden slot count, names, types, or positions.
3. **Scalars & Ranges:**
   - `Bool(true)` / `Bool(false)` → `"true"` / `"false"`.
   - `Char(c)` → `'...'` using canonical Telos char escapes; `CharRange { lo, hi }` → `'lo'..='hi'`.
   - `Int(n)` → canonical decimal `n.to_string()`.
   - `IntRange { lo: None, hi: Some(hi) }` → `format!("..{}", hi.to_bigint() + 1)` (e.g. `..0` for `<= -1`); `{ lo: Some(lo), hi: None }` → `format!("{lo}..")`; `{ lo: Some(lo), hi: Some(hi) }` → `format!("{lo}..={hi}")`.
4. **Selectors:**
   - `Selector(sel)` → `format!("#{}", sel.encode())`.
   - `SelectorPattern(pat)` → `format!("#{}", pat.encode())` (yields `#_`, `#_=(_)`, `#_(...)`, `#[...]`, `#[...]=(_)`, `#...`).
5. **Anonymous Products & Collections (Strict Round-Trip):**
   - `Tuple`:
     - `([], false, [], false)` → `"()"`
     - `([p0], false, [], false)` → `format!("({p0},)")` (trailing comma required to avoid grouping parse!)
     - `([], true, [], true)` → `"(...)"`
     - General: positional items + optional `"..."` (if `pos_open`) + ordered `label: val` items + optional `"..."` (if `lab_open`).
   - `Record`:
     - `([], false)` → `"{}"`; `([], true)` → `"{ ... }"`
     - Entries: bare ident for valid identifier `FieldKey::Symbol`, quoted `#"..."` for non-ident `Symbol`, `[0]`, `["str"]`, `[true]` for non-symbol `FieldKey`s; append `, ...` if `has_rest`.
   - `Sequence`:
     - `([], false)` → `"[]"`; `([], true)` → `"[...]"`
     - `([e0, ...], false)` → `"[e0, ...]"`
     - `([e0, ...], true)` → `"[e0, ..., ...]"` (e.g. `[_, ...]`, `[_, _, ...]`).
   - `MapEmpty` → `"Map {}"`; `MapNonEmpty` → `"Map { ... }"`.
6. **Type Tests & Opaque:**
   - `TypeTest { target, inner }`: render `target` via `TypePresenter`; wrap `target` in `(...)` if `TypeData::Union(_)` (enforcing `CallableTypeNoUnion` `MATCH-I13`!). If `inner == Wildcard` → `format!("is {target_str}")`; else wrap `inner` in `(...)` if `inner` is `TypeTest` or `Or`, and emit `format!("{inner_str} is {target_str}")`.
   - `Opaque(ty)`: if `options.union_subject` and `ty` is a concrete testable proper type (not `Any`/`Dynamic`/unresolved), emit `is {target_str}`; else `"_"`.
   - Never emit placeholder pseudo-syntax (`<hidden>`, bare unapplied type names, or unparenthesized unions).

##### C.3 Diagnostics & LSP Wiring

1. **`match.non-exhaustive` (`expression.rs:11907`, `diagnostic_presentation.rs`):**
   - Format up to 4 witnesses via `format_coverage_witness` (with `emit_placeholder_bindings: false`, `viewer: &ctx.current_module`), deduplicating identical projected strings, and include them in the diagnostic message/notes (e.g., ``non-exhaustive match: missing patterns `Option::None`, `Option::Some(0)` ``, appending `and N more` if truncated).
   - Ensure `DiagnosticPresenter` preserves these formatted witnesses with zero internal debug leakage (`VariantId(`, `TypeId(`, `CoverageWitness {`).
2. **`MissingCaseEditPlan` & `GeneratedMatchPlan` (`tooling/patterns.rs`):**
   - Add `MissingCaseEditPlan::from_match_resolution(snapshot: &SemanticSnapshot, viewer: &ModuleId, resolution: &FrozenMatchResolution) -> Self` delegating to `format_coverage_witness` with `emit_placeholder_bindings: true`.
   - Add `GeneratedMatchPlan::from_subject(snapshot: &SemanticSnapshot, viewer: &ModuleId, subject: TypeId, selector_provenance: Option<&SelectorSubjectProvenance>, expr_syntax: &str) -> Option<Self>` supporting closed sums, `Bool`, nominal products, closed `Record` with optional fields (when `|O| <= 3`), and closed-surface `Invocation.selector` / `Site::Sel` (respecting `ROOT-PROXY-LOCAL`!).
3. **`telos-lsp/src/code_actions.rs`:**
   - Replace hardcoded `"  _ => todo()\n"` in `fill_missing_match_arms_action` (`code_actions.rs:119-146`) with lookup of the `FrozenMatchResolution` matching `diag.primary_range` across `compiler.callable_analyses` → `MissingCaseEditPlan::from_match_resolution` → indented multi-arm insert `{indent}{pattern} => todo()\n` (falling back to `_ => todo()\n` only when no resolution exists or the plan itself emits `_`).
   - Add `generate_match_action` (`CodeActionKind::REFACTOR_REWRITE`, title `"Generate match arms"`): when cursor sits on an expression/binding of closed sum, `Bool`, or closed-surface `Invocation.selector`, call `GeneratedMatchPlan::from_subject` and emit a complete `match <expr> {\n  ...\n}` edit.
4. **`telos-lsp/src/completion.rs`:**
   - **Privacy fix (`completion.rs:460-474`):** check viewer access on `variant_info.visibility.name` and `variant_info.visibility.payload`; generate snippets exclusively from `variant_info.projected_fields()` (never raw `ctor.parameters`!) and coalesce duplicate projected patterns.
   - **Pattern-position completion:** detect cursor inside a `match` arm pattern (or `if let` / `while let` / `matches`), query `editor().pattern_completion_context(module, offset)` (`PatternCompletionContext`) to suggest:
     - uncovered variants (`covers_residual: true` sorted first!),
     - `true` / `false` for `Bool`,
     - uncovered exact `#sel` / `RestMethod` patterns for closed-surface interception `invocation.selector` (excluding reserved `Any` root selectors),
     - visible fields for `Record` / nominal `data` products,
     - `_` when `wildcard_recommended == true`.

---

### 3. Ordered Implementation Slices & Exact File Touch Map

Slices are ordered so each slice compiles and passes focused verification independently, respecting cross-track dependencies.

| Slice | Tasks | Description | Exact File Touch Map |
|---|---|---|---|
| **S1: Coverage Core Refactor & Stack Safety** | `T1`, `T2`, `T3` | `T1`: Refactor `useful_internal` into `&mut CoverageEvalCtx`, change `UsefulnessSearch::Useful` to `Vec<CoverageWitness>`, fix `construct_case_witness` multi-field witness reconstruction, enforce `max_type_depth` recursion guard, add query-local domain-decomposition memoization and `CoverageMetrics` attribution (`opt.semantic.coverage-gadt-row-budget-scaling.md`).<br>`T2`: Fix `finalize_exhaustiveness` multi-witness collection (up to `MAX_COVERAGE_WITNESSES`) and fix `Blocked` stickiness (do not let trailing `_` override prior `Blocked`).<br>`T3`: Move `Pattern::Or` usefulness checking from isolated `CoverageEngine` (`checker/pattern.rs:210`) onto the live match `CoverageEngine` (`R^{(k)} = R^{(k-1)} \ space(P_k)` across prior arms and nested ORs). | `MODIFY`: `telos-semantic/src/checker/coverage/{usefulness.rs, domain.rs, subject.rs, mod.rs}`, `telos-semantic/src/checker/pattern.rs`, `telos-semantic/src/checker/expression.rs` |
| **S2: Scalar, Interval & Collection Coverage Domains** | `T4`, `T5`, `T6`, `T7` | `T4`: Add `intervals.rs` (`IntInterval` arbitrary-precision `BigInt` + `CharInterval` dense surrogate-free ordinal bijection) and expand `CoveragePattern` + `CoverageWitness` + `PatternSpaceSummary`.<br>`T5`: Implement `Bool` unified domain (`true`/`false` ⇔ `Bool::True`/`Bool::False`), `Int` & `Char` elementary-interval coverage (`MC-LIT-02..05`), `String`/`Symbol` normalized literal redundancy.<br>`T6`: Implement ordered two-lane `Tuple` coverage (closed + open lanes, ordered labels) and canonical `List`/`Array`/`Vector` length-partition coverage (retiring `domain.rs:344` spelling check and fixing `[*r]` normalization bug), plus `Map` (`Empty`/`NonEmpty`, `MC-COL-03`).<br>`T7`: Implement `record_domain.rs` bounded optional-field splitting (`O_active` + `ExtraState`, `MC-PROD-01`, `MC-PROD-04`) and update `inhabitation.rs` for all new domains. | `NEW`: `telos-semantic/src/checker/coverage/{intervals.rs, record_domain.rs}`<br>`MODIFY`: `telos-semantic/src/checker/coverage/{mod.rs, pattern.rs, domain.rs, inhabitation.rs, usefulness.rs}`, `telos-semantic/src/match_semantics.rs`, `telos-semantic/src/checker/pattern.rs` |
| **S3: Recursive `P is T`, `TestOf<B>` & T1077 Guards** | `T8`, `T9` | `T8`: Upgrade `TypePredicate` → recursive `TypeTest { target, inner }` and `BoundedTypePredicate` → `RuntimeTypeTest { bound, inner }`, fixing constructor↔type-test interaction and zero-space `TestOf<B>` (`MC-TYPE-05`), plus `pattern.type-test-always-true` warning.<br>`T9`: Integrate `GuardCoverageEffect` (`ProvenTrue`/`ProvenFalse`/`Runtime`) in `synthesize_match_expr` (`MC-GRD-02`, `MC-GRD-03`), emitting `match.guard-always-true`/`match.guard-always-false` and connecting `pattern.irrefutable-if-let` / `declaration.pattern_refutable` to the unified engine (`MC-SITE-01`). | `MODIFY`: `telos-semantic/src/checker/coverage/{pattern.rs, usefulness.rs}`, `telos-semantic/src/checker/{pattern.rs, expression.rs, statement.rs}`, `telos-semantic/src/diagnostic.rs` |
| **S4: Selectors & Interception Proofs** | `T10`, `T11`, `T12` | `T10`: Move `RESERVED_ROOT_SELECTOR_ENCODINGS` / `is_reserved_any_root_selector` to `telos-common/src/selector.rs`; add `DispatchUniverseIds::invocation` & `CoreDeclarationIds::selector`; implement `#name` `Symbol` vs getter-`Selector` disambiguation (`pattern.ambiguous-symbol-or-selector`, `MC-SEL-05`, `MC-SEL-06`).<br>`T11`: Implement `selector_domain.rs` (open 5-way `SelectorKind` partition for `MC-SEL-04` + closed-surface `CallSite<S>` coverage with `ROOT-PROXY-LOCAL` exclusion and `RestMethod` domain tracking for `MC-SEL-01`).<br>`T12`: Implement `selector_interception.rs` (`SelectorSubjectProvenance`, `ArmArgumentsProvenance`, `BranchProofEnvironment::selector_refinements`, single-arm `Arm::Arguments`/`Arm::Result` reduction `MC-SEL-02`, multi-arm route narrowing + nested `invocation.arguments` reduction `MC-SEL-03`, `S::Pick<P>` narrowing + single-exact collapse, OR proof intersection, `proof.refinement.escape`). | `NEW`: `telos-semantic/src/checker/coverage/selector_domain.rs`, `telos-semantic/src/checker/selector_interception.rs`<br>`MODIFY`: `telos-common/src/selector.rs`, `telos-core/src/modules/semantic_lowering.rs`, `telos-semantic/src/core_surface/identity.rs`, `telos-semantic/src/match_semantics.rs`, `telos-semantic/src/checker/{coverage/{mod.rs, subject.rs, domain.rs, usefulness.rs}, pattern.rs, expression.rs, gadt_proof.rs}`, `telos-semantic/src/types/{projection.rs, proof.rs}` |
| **S5: Witness Formatter, Diagnostics & LSP Tooling** | `T13`, `T14`, `T15` | `T13`: Implement centralized viewer-filtered `tooling/witness_format.rs` covering all `CoverageWitness` variants (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`, strict parse/resolve round-trip) and wire into `match.non-exhaustive` & `DiagnosticPresenter`.<br>`T14`: Upgrade `tooling/patterns.rs` (`MissingCaseEditPlan::from_match_resolution`, `GeneratedMatchPlan::from_subject`, `PatternCompletionContext`) and expose via `editor.rs`.<br>`T15`: Wire `telos-lsp/src/code_actions.rs` (real missing-arm quick fix + `Generate Match`) and `telos-lsp/src/completion.rs` (fix `DATA-DIAG-NO-LEAK` privacy leak in `Owner::` completion + add contextual pattern completion). Add witness parse/resolve round-trip test harness. | `NEW`: `telos-semantic/src/tooling/witness_format.rs`<br>`MODIFY`: `telos-semantic/src/tooling/{mod.rs, patterns.rs}`, `telos-semantic/src/diagnostic_presentation.rs`, `telos-semantic/src/checker/expression.rs`, `telos-semantic/src/editor.rs`, `telos-lsp/src/{code_actions.rs, completion.rs, diagnostics.rs}` |

---

### 4. Cross-Boundary Interface Contracts

#### 4.1 Provides To Other Tracks

| Consumer Track | Contract Provided by Track 3 |
|---|---|
| **Track 1** (Surface/AST/Selector Algebra) | Exact requirements on `SelectorPattern` algebra needed by 5-way partition and closed-surface coverage (`SelectorBasePattern`, `SelectorKindPattern::Any`, `subsumes`/`contains`, fixed `NamedAccessors` intersection, canonical `#`-free `encode()` for `#_`, `#_=(_)`, `#_(...)`, `#_...`, `#...`). Also provides `is_reserved_any_root_selector` in `telos-common::selector`. |
| **Track 2** (Semantic Resolution/Flow/Sites/Static Eval) | • `CoverageEngine` API (`classify_arm_with_or_diagnostics`, `commit_arm`, `finalize_exhaustiveness`, `check_irrefutable`) accepting `GuardCoverageEffect` and returning 3-state `ExhaustivenessResult` + per-alternative `PatternUsefulness`.<br>• `SelectorSubjectProvenance` and `ArmArgumentsProvenance` hooks for `match` / `matches` / `if let` / `while let` flow refinement.<br>• `BranchProofEnvironment::selector_refinements` reduced automatically by `apply_branch_proof` and `normalize_projection` (`Site::Sel`, `Arm::Arguments`, `Arm::Result`, `S::Pick<P>`).<br>• `#name` `Symbol`-vs-getter-`Selector` disambiguation rule consuming `CoverageSubject`. |
| **Track 4** (Lowering/VM/Artifacts/Incremental/Opt) | • Exact expanded `CoverageWitness`, `PatternSpaceSummary`, and `BranchProofEnvironment::selector_refinements` definitions for wire export/import (`CallableCoverageWitnessV1`, `CallableBranchProofV1`), `artifact/roots.rs`, `types/proof.rs` (`ProofFreezer`), and `db/fingerprint.rs`.<br>• Certified `ExhaustivenessResult::Proven` guarantee before lowering (and `Blocked` fail-closed gate) plus `RESERVED_ROOT_SELECTOR_ENCODINGS` shared from `telos-common::selector` so VM proxy lowering uses the identical `ROOT-PROXY-LOCAL` set.<br>• `CoverageMetrics` attribution counters for incremental/perf tracking. |

#### 4.2 Expects From Other Tracks

| Provider Track | Contract Expected by Track 3 |
|---|---|
| **Track 1** (Surface/AST/Selector Algebra) | • Extended `telos-common::selector::SelectorPattern` with `SelectorBasePattern` (`Exact(SelectorBase) \| AnyNamed \| Any`) and `SelectorKindPattern::Any`, plus updated `matches`, `contains`/`subsumes`, `intersection` (fixing gapless `NamedAccessors` + wildcard bases), `encode()`, and updated `SelectorDomain::{is_within_pattern, intersects, restrict}`.<br>• AST pattern variants for `Bool`, `Int`, `IntRange`, `CharRange`, `String`, `SymbolOrGetterSelector`, `Selector`, `SelectorPattern`, `Tuple` (two-lane rests), `Record` (closed/`...`/`**rest`), `Sequence` (`*rest`/`...`), `Map` (empty/any/subset), recursive `TypeTest { inner, target }`, and arm `guard: Option<Expr>`. |
| **Track 2** (Semantic Resolution/Flow/Sites/Static Eval) | • Normalized `PatternResolution` nodes for all new patterns (normalized `BigInt` for `-0`/`0x0`/`0_0`, normalized UTF-8 strings for `"\u{61}"` == `"a"`, validated non-empty discrete `Int`/`Char` ranges, sorted canonical `FieldKey`s for `Record`/`Map`, recursive `ResolvedTypeTestPattern { inner, .. }`, canonical sequence family owner).<br>• Guard static classification (`GuardCoverageEffect`: `ProvenTrue`, `ProvenFalse`, `Runtime`) reusing `control::condition_truth`, `TypeTestAnalysis::constant_result`, `MatchTestAnalysis::constant_result`, and `TDR-0106` closed proof evaluator.<br>• Exact `Pattern::Or` alternative `SourceRange`s for per-alternative `match.unreachable-arm` reporting. |
| **Track 4** (Lowering/VM/Artifacts/Incremental/Opt) | • Wire schema extension (coordinated bump from live `SEMANTIC_WORLD_SCHEMA_V78`) in `telos-compiler-artifact/src/semantic/world/proof.rs` and `telos-semantic/src/artifact/{export/proof.rs, import/proof.rs, roots.rs}` + `db/fingerprint.rs` for new `CoverageWitness`, `PatternSpaceSummary`, and `BranchProofEnvironment::selector_refinements` variants, preserving cold/incremental/source-denied `.telosc` parity (`MC-ART-01`). |

---

## Part III — Diagnostics, Conformance & Verification Plan

### 1. Owned Diagnostic Code Reconciliation (Live vs Spec Catalog)

Every discrepancy between live `telos-semantic/src/diagnostic.rs:184-292, 510-578` and `diagnostics-and-conformance.md` §1 is flagged below:

| Spec Code | Spec Severity | Live `DiagnosticCode` Variant | Live Wire String (`diagnostic.rs`) | Live Severity | Discrepancy Flag |
|---|---|---|---|---|---|
| `match.non-exhaustive` | Error | `MatchNonExhaustive` (`:184`) | `"match.non_exhaustive"` (`:510`) | Error | **MISMATCH:** underscore vs hyphen; missing formatted witnesses in message |
| `match.unreachable-arm` | **Warning** | `MatchArmRedundant` (`:185`), `MatchPatternOrRedundant` (`:195`), `MatchPatternImpossible` (`:197`) | `"match.arm_redundant"`, `"match.pattern.or_redundant"`, `"match.pattern.impossible"` (`:511, :518, :519`) | **Error** (`expression.rs:11756,11765`, `pattern.rs:230,240`) | **MISMATCH (CRITICAL):** 3 separate Error codes vs 1 unified Warning code |
| `match.coverage-blocked` | Error | `MatchAnalysisBlocked` (`:199`) | `"match.analysis.blocked"` (`:520`) | Error | **MISMATCH:** `"match.analysis.blocked"` vs `"match.coverage-blocked"` |
| `match.guard-always-false` | Warning | *(missing)* | *(missing)* | — | **NEW** |
| `match.guard-always-true` | Warning | *(missing)* | *(missing)* | — | **NEW** |
| `pattern.ambiguous-symbol-or-selector` | Error | *(missing)* | *(missing)* | — | **NEW** |
| `pattern.type-test-always-true` | Warning | *(missing)* | *(missing)* | — | **NEW** |
| `pattern.irrefutable-if-let` | Warning | *(missing)* | *(missing)* | — | **NEW** |
| `declaration.pattern_refutable` | Error | `DeclarationPatternRefutable` (`:201`) | `"declaration.pattern_refutable"` (`:521`) | Error | **MATCHES** |
| `proof.refinement.escape` | Error | `ProofRefinementEscape` (`:287`) | `"proof.refinement.escape"` (`:575`) | Error | **MATCHES** |
| `proof.refinement.open_runtime_condition` | Error | `ProofRefinementOpenRuntimeCondition` (`:289`) | `"proof.refinement.open_runtime_condition"` (`:576`) | Error | **MATCHES** |

*(Note: Track 2 owns `match.guard-non-bool`, `pattern.duplicate-binding` [live `"match.pattern.duplicate_binding"`], `pattern.or-binding-mismatch` [live `"match.pattern.or_binding_mismatch"`], and the remaining syntax/literal/product diagnostics; Coordinator ruling is requested on the naming/severity unification below.)*

---

### 2. Traceability Matrix (Conformance & Invariants → Tasks → Tests)

| ID | Requirement | Implementing Tasks | Verification Test Target |
|---|---|---|---|
| `MC-LIT-02` | `0` vs `-0` normalized `Int` redundancy (`match.unreachable-arm`) | `T4`, `T5` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::int_normalized_zero_redundant` |
| `MC-LIT-03` | `"a"` vs `"\u{61}"` normalized `String` redundancy | `T5` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::string_normalized_escape_redundant` |
| `MC-LIT-04` | `..0`, `0`, `1..` exhausts `Int` over arbitrary-precision `BigInt` | `T4`, `T5` | `telos-semantic` `--lib` `checker::coverage::intervals::tests` + `adts::matching::exhaustiveness::int_bigint_range_partition` |
| `MC-LIT-05` | `'\u{0}'..='\u{D7FF}'` + `'\u{E000}'..='\u{10FFFF}'` exhausts `Char` (no surrogate gap) | `T4`, `T5` | `telos-semantic` `--lib` `checker::coverage::intervals::tests` + `adts::matching::exhaustiveness::char_surrogate_gap_exhaustive` |
| `MC-PROD-01` | `{ id }` + `{ id, tag }` exhausts `{ id: Int, tag?: String }` | `T7` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::record_optional_field_partition` |
| `MC-PROD-04` | 30 optional Record fields `{ id, f1, ... }` + `{ id, ... }` exhaustive in $O(\text{poly})$ | `T7` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::record_30_optional_fields_polynomial` |
| `MC-PROD-07` | Nominal product witnesses & diagnostics never leak slot-only `_passwordHash` | `T13`, `T14`, `T15` | `telos-semantic` `--test semantic` `adts::matching::diagnostics::nominal_product_witness_no_leak` + `telos-lsp` `--test ide_experience_regression` |
| `MC-PROD-09` | GADT `Expr<Int>` matching `LitInt` only is exhaustive | `T1` (preserved) | `telos-semantic` `--test semantic` `adts::vertical_gadt` & `adts::matching::gadt_refinement` |
| `MC-TYPE-05` | `s is runtimeTest` (`TestOf<Any>`) without `_` is `match.non-exhaustive` | `T8` | `telos-semantic` `--test semantic` `adts::matching::patterns::runtime_test_carrier_not_exhaustive` |
| `MC-GRD-02` | Runtime guards `x if x > 0`, `x if x <= 0` without fallback → `match.non-exhaustive` | `T9` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::runtime_guards_do_not_exhaust` |
| `MC-GRD-03` | `if false` → `match.guard-always-false`; `if true` → `match.guard-always-true` + exhaustive | `T9` | `telos-semantic` `--test semantic` `adts::matching::diagnostics::constant_guards_classified` |
| `MC-SEL-01` | Closed `Store` interception exhaustive without `_`; `#toString` unreachable (`ROOT-PROXY-LOCAL`) | `T10`, `T11` | `telos-semantic` `--test semantic` `capabilities::surfaces::interception_closed_surface_exhaustive_and_root_excluded` |
| `MC-SEL-02` | `#get(_)` reduces `Site::Sel`, `Arm::Arguments`, `Arm::Result` | `T12` | `telos-semantic` `--test semantic` `capabilities::surfaces::interception_single_arm_reduction` |
| `MC-SEL-03` | `#format(_)` multi-arm narrows route set; nested `invocation.arguments` reduces `Arm::Result` | `T12` | `telos-semantic` `--test semantic` `capabilities::surfaces::interception_multi_arm_arguments_reduction` |
| `MC-SEL-04` | `#_=(_) \| #[...]=(_)` + `#save...` (`Useful`) + `#_ \| #_(...) \| #[...]` exhaustive | `T11` | `telos-semantic` `--test semantic` `capabilities::surfaces::generic_interceptor_five_way_partition` |
| `MC-SEL-05` | `#name` on `Any` → `pattern.ambiguous-symbol-or-selector`; `Symbol` vs `Selector` disambiguated | `T10` | `telos-semantic` `--test semantic` `adts::matching::diagnostics::symbol_vs_selector_disambiguation` |
| `MC-SEL-06` | `#+(_)` binary method vs `#-` unary getter | `T10`, `T11` | `telos-semantic` `--test semantic` `adts::matching::patterns::operator_selector_patterns` |
| `MC-COL-03` | `Map {}` + `Map { ... }` exhausts `Map`; `Map { #a: 1 }` opaque on `NonEmpty` | `T6` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::map_empty_nonempty_coverage` |
| `MC-SITE-01` | `let (Ok(x) \| Error(x)) = res` irrefutable; `let Ok(x) = res` refutable | `T9` | `telos-semantic` `--test semantic` `adts::matching::exhaustiveness::declaration_irrefutable_or_pattern` |
| `MATCH-I16` | `Blocked` & `Unrepresentable` never collapse to `Impossible`/`Redundant`/`Exhaustive` | `T1`, `T2`, `T11` | `telos-semantic` `--lib` `checker::coverage::usefulness::tests` + `checker::coverage::domain::tests` |
| `MATCH-I17` | All emitted witnesses obey `DATA-DIAG-NO-LEAK` and parse/resolve round-trip cleanly | `T13`, `T14`, `T15` | `telos-semantic` `--lib` `tooling::witness_format::tests` + `telos-lsp` `--test ide_experience_regression` `code_action_fill_missing_match_arms` + `telos-lsp` `--test integration` `semantic_completion` |

---

### 3. Verification Commands (`BUILD` / `STABILIZE` / `CERTIFY`)

All commands below use verified Cargo targets (`telos-semantic/Cargo.toml`, `telos-lsp/Cargo.toml`) and clear `RUSTFLAGS` per `AGENTS.md`:

#### BUILD Mode (Sparse, Discriminating Feedback Per Slice)
- **S1–S3 (Coverage unit & focused matching tests):**
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::exhaustiveness
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::recursive_coverage
  ```
- **S4 (Selector & Interception proofs):**
  ```sh
  RUSTFLAGS='' cargo test -p telos-common selector
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::surfaces
  ```
- **S5 (Witness formatting & LSP):**
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --lib tooling::
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::vertical_gadt
  RUSTFLAGS='' cargo test -p telos-lsp --test ide_experience_regression code_action
  ```
- **`DO NOT RUN` during BUILD:** Do NOT run `cargo test --workspace`, `cargo clippy --workspace`, `telos-core` language corpus, or full `telos-lsp` integration tests on every edit.

#### STABILIZE Mode (Slice-Completion Acceptance Gate)
```sh
RUSTFLAGS='' cargo test -p telos-common
RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage
RUSTFLAGS='' cargo test -p telos-semantic --lib tooling::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::vertical_gadt
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::surfaces
RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::match_analysis
RUSTFLAGS='' cargo test -p telos-lsp --test ide_experience_regression
RUSTFLAGS='' cargo test -p telos-lsp --test integration semantic_completion
```
*(Verify explicitly that `canonical_result_name_self_match_proves_contextual_and_qualified_cases_equivalently` passes on the **default thread stack without `RUST_MIN_STACK` overrides**!)*

#### CERTIFY Mode (Checkpoint / Release Gate Only)
```sh
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
```

---

### 4. Open Decisions & Escalations for Coordinator

1. **Diagnostic Code & Severity Migration (All Tracks):** Live `diagnostic.rs:510-521` uses underscored codes (`match.non_exhaustive`, `match.analysis.blocked`) and emits three separate **Error** codes (`match.arm_redundant`, `match.pattern.or_redundant`, `match.pattern.impossible`), whereas `diagnostics-and-conformance.md` mandates hyphenated codes (`match.non-exhaustive`, `match.coverage-blocked`) and one unified **Warning** (`match.unreachable-arm`). **Decision needed:** Confirm whether we unify all three into `DiagnosticCode::MatchUnreachableArm` (`"match.unreachable-arm"`, `Warning`) and rename `MatchNonExhaustive` / `MatchAnalysisBlocked` wire strings in one coordinated cutover (updating existing tests in `adts/matching/diagnostics.rs` and `adts/matching/exhaustiveness.rs`).
2. **Wildcard-Base `SelectorPattern` Ownership (Tracks 1, 3, 4):** Confirm Track 1 owns adding `SelectorBasePattern` (`Exact(SelectorBase) | AnyNamed | Any`) + `SelectorKindPattern::Any` and fixing gapless `NamedAccessors` intersection in `telos-common/src/selector.rs`, with Track 3 consuming it in Slice S4 and Track 4 encoding it in `.telosc` / `telos-type-meta`.
3. **Coordinated Artifact Schema Bump (Tracks 2, 3, 4):** Expanding `CoverageWitness`, `PatternSpaceSummary`, and `BranchProofEnvironment::selector_refinements` updates `telos-compiler-artifact/src/semantic/world/proof.rs` (currently `SEMANTIC_WORLD_SCHEMA_V78`). **Decision needed:** Confirm a single unified schema bump (`V79`) shared across Tracks 2/3/4 rather than separate per-track bumps.
4. **Prior-Arm `Blocked` + Trailing `_` Wildcard Semantics (`usefulness.rs:513-520`):** Live `finalize_exhaustiveness` lets a trailing `_` override an earlier arm's `Blocked` proof to return `ExhaustivenessResult::Proven`. Under `MATCH-I16`, an arm whose proof is `Blocked` must never produce `Exhaustive` (must fail closed with `match.coverage-blocked` while still NOT emitting `match.non-exhaustive`). **Decision needed:** Confirm removing the `!has_wildcard` bypass at `usefulness.rs:513-520` (and confirm `match value { _ => 0 }` on `MissingType` in `match_diag_15` stays passing because it emits `Blocked`, not `MatchNonExhaustive`, while `patterns.rs:73` `n is MissingType => 1, _ => 0` should expect `Blocked` rather than `Proven`).
5. **`Bool` Unification & `Selector` Domain Precedence:** Confirm (a) `CoveragePattern::Bool(b)` and `CoveragePattern::Variant(Bool::True/False)` unify under one 2-value `Bool` domain (`packages/universe/src/bool.telos:8`), and (b) `Selector` scrutinees decompose via `SelectorDomain` (not `intrinsic data Selector`'s 3-component `DataInfo` in `packages/universe/src/selector.telos:35`).
