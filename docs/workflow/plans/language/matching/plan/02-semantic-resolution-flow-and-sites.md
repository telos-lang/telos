# Track 2 Plan — Semantic Resolution, Type-Test Kernel, OR Patterns, Guards, Flow, `matches`, Pattern Sites & Static Evaluation

- **Program:** Telos Pattern Matching Completion
- **Track:** Track 2 — Semantic Resolution, Type-Test Kernel, OR Patterns, Guards, Flow, `matches`, Pattern Sites & Static Evaluation
- **Status:** Patch-grade architectural & implementation plan (verified against live checkout)
- **Authoritative Specification:** `docs/workflow/plans/language/matching/spec/`

---

## 0. Scope Ownership

### 0.1 Owned Crates & Files

All owned implementation files live in `telos-semantic/src/`:

- **Semantic IR & Data Projection:** `match_semantics.rs`, `data_semantics.rs`
- **Pattern & Type-Test Checking:** `checker/pattern.rs`, `checker/type_test.rs`, `checker/contextual_variant.rs`, `checker/exhaustiveness.rs`
- **Sites & Control Flow:** `checker/expression.rs` (`match`, `if let`, `while let`, `matches`/`not matches`, short-circuit `and`/`or`), `checker/statement.rs` (`let`, `let mut`, `const`, `for`), `checker/control.rs`, `checker/flow/predicate.rs`, `checker/flow/transfer.rs`, `checker/flow/state.rs`
- **Proofs, Context & Provenance:** `checker/gadt_proof.rs`, `checker/proof_predicate.rs`, `checker/context.rs`, `checker/analysis.rs`, `checker/provenance.rs`, `checker/static_body.rs`
- **Diagnostics:** `diagnostic.rs`
- **Static Evaluation:** `static_eval/pattern.rs`, `static_eval/machine.rs`, `static_eval/error.rs`, `static_callable.rs`, `static_definition.rs`, `static_value/store.rs`

### 0.2 Owned Specification Chapters

| Chapter | Scope Owned by Track 2 |
|---|---|
| `README.md` | Core principle, 18-axis semantic contract, `MATCH-I*` compliance |
| `evaluation-and-sites.md` | Full ownership (`match`, `if let`, `while let`, `for`, `let`, `const`, staging semantics, static/runtime parity) |
| `literals-and-ranges.md` | Full ownership of resolution, canonical normalization (`BigInt`, UTF-8, `Char`, `Bool`, `Symbol`, `Unit`), `Float` exclusion, discrete `Int`/`Char` range well-formedness & static evaluation |
| `products-sums-and-collections.md` | Full ownership of semantic resolution, typing, projection authority, and static evaluation for `Tuple`, `Record`, nominal `data` products, closed sum variants, recognized sequences (`List`/`Array`/`Vector`), and `Map` |
| `type-tests-and-or-patterns.md` | Full ownership of recursive `P is T` / `is T` / `(P is T) is U` / `TestOf<B>` kernel integration and complete OR-pattern binding/type-join/proof-intersection rules |
| `guards-and-coverage.md` | §1 (match guards, guard-to-body flow/proof refinement, T1077 guard classification, mutation/yield invalidation) + resolution/coverage bridge to Track 3 (§2) |
| `match-predicate.md` | Full ownership of semantic resolution, strict no-binding enforcement, constant classification, positive/negative flow refinement, and static evaluation of `matches` / `not matches` |
| `diagnostics-and-conformance.md` | §1 diagnostic registry reconciliation + §2 semantic & static-eval conformance rows |

### 0.3 Owned Invariants, Diagnostic Codes & Conformance Rows

- **Owned `MATCH-I*` Invariants:** `MATCH-I01`, `MATCH-I02`, `MATCH-I03`, `MATCH-I04`, `MATCH-I05`, `MATCH-I06`, `MATCH-I07`, `MATCH-I08`, `MATCH-I09`, `MATCH-I10`, `MATCH-I11`, `MATCH-I12`, `MATCH-I14`, `MATCH-I15`, `MATCH-I16` (blocked-state discipline in resolution/sites/static-eval), `MATCH-I19`, `MATCH-I20`. Supports Track 1 (`MATCH-I13`), Track 3 (`MATCH-I17`, `MATCH-I18`), and Track 4 (`MATCH-I21`, `MATCH-I22`).
- **Owned Diagnostic Codes:** All 30 codes in `spec/diagnostics-and-conformance.md` §1 (shared at parse/coverage boundaries with Tracks 1 and 3; see Part III §1 for full reconciliation).
- **Owned `MC-*` Conformance Rows:** `MC-LIT-01`–`07`, `MC-PROD-01`–`03`, `MC-PROD-05`–`09`, `MC-TYPE-01`–`05`, `MC-OR-01`–`02`, `MC-GRD-01`–`06`, `MC-SEL-05`–`06`, `MC-PRED-01`–`05`, `MC-COL-01`–`03`, `MC-SITE-01`–`02` (semantic + static-eval halves; paired with Track 3 coverage and Track 4 runtime/artifact halves for `MC-PROD-04`, `MC-SEL-01`–`04`, `MC-ART-01`).

---

## Part I — Live-Codebase Exploration Report

### 1. Verified Live Inventory

Every file below was inspected directly in `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate`.

| File | Live Lines | Verified Live State |
|---|---|---|
| `telos-semantic/src/match_semantics.rs` | 1–317 | Defines `MatchResolutionIndex`, `PatternSiteKind` (`IfLet`, `WhileLet`, `ForLane`, `Declaration`), `PatternSiteResolution`, `MatchResolution`, `MatchArmResolution` (no guard), `PatternResolution` (`Wildcard`, `Char(char)`, `Binding`, `TypeTest(ResolvedTypeTestPattern)`, `Variant`, `Product`, `Or`, `Tuple(Box<[ResolvedTuplePatternEntry]>)`, `List(ResolvedListPattern)`, `Record(Box<[ResolvedRecordFieldPattern]>)`, `Map(Box<[ResolvedMapEntryPattern]>)`), `BranchProofEnvironment`, `PatternBindingResolution`, `PatternUsefulness`, `ExhaustivenessResult`, `CoverageWitness`, `PatternSpaceSummary`. Missing: general literals (`Bool`/`Int`/`String`/`Symbol`/`Unit`), discrete ranges, exact `Selector`/`SelectorPattern`, recursive `TypeTest` inner pattern, Tuple rest lanes, Record `rest` + `FieldKey` keys, Product `has_rest`, Sequence owner family, Map empty-vs-subset mode, `MatchGuardResolution`, `MatchTestResolution`. |
| `telos-semantic/src/checker/pattern.rs` | 1–1872 | Implements `resolve_pattern` (`:35`), `resolve_declaration_product` (`:45–104`), `resolve_pattern_for_knowledge` (`:115–143`), `sequence_pattern_types` (`:160–170`), `resolve_pattern_with_mode` (`:172–400`), `resolve_explicit_product` (`:440–539`), `resolve_named_product` (`:542–627`), `resolve_contextual_product` (`:630–695`), `resolve_record_pattern` (`:697–736`), `resolve_map_pattern` (`:738–761`), `bind_type_test_pattern` (`:779–872`), `bind_name_pattern` (`:874–914`), `commit_shared_bindings` (`:934–1007`), `remap_pattern_bindings` (`:1022–1077`), `try_resolve_contextual_singleton` (`:1079–1193`), `resolve_variant_pattern` (`:1329–1610`), `variant_projection_bindings` (`:1629–1689`), `blocked_reason_for_resolution` (`:1692–1720`), `coverage_pattern_for_resolution` (`:1723–1872`). |
| `telos-semantic/src/checker/type_test.rs` | 1–1270 | Single membership kernel already factored: `CheckedMembershipTarget` (`StaticType(TypeId)`, `RuntimeBinding { binding, carrier_type, upper_bound }`) (`:44–55`), `TypeTestAnalysis` (`:59–73`), `PatternTypeTestAnalysis` (`:78–83`), `TypeTestClassification` (`ProvenTrue`, `ProvenFalse`, `Runtime(TypeTestRuntimeEvidence)`) (`:118–125`), `TypeTestRuntimeEvidence` (`Reified`, `NominalAncestry`, `Surface`, `RuntimeCarrier`) (`:129–166`), `classify_pattern_type_test` (`:515–561`), `runtime_test_carrier_bound` (`:410–420`), `prove_membership` (`:574–593`), `runtime_evidence` (`:597–706`), `prove_disjoint` (`:853–872`), `trusted_type_test_predicate` (`:877–914`). |
| `telos-semantic/src/checker/expression.rs` | `:1420–1660`, `:2996–3042`, `:9785–10005`, `:11713–12046` | `Expr::IfLet` (`:1420–1505`) and `Expr::WhileLet` (`:1512–1660`) resolve patterns, record `PatternSiteResolution`, and refine `stable_scrutinee` via `pattern_exact_case_type` only. `synthesize_call_key_selector` (`:2996–3042`) handles `P::Sel` for `CallSite<S>`/`Call<S>`/`ArmOf<S>`/`Intercepted<S>`. `synthesize_short_circuit_binary_expr` (`:9827–9865`) splits LHS flow for RHS evaluation. `RelationOp::Matches | RelationOp::Understands` (`:9997`) returns `TypedExpression::unknown(UnknownReason::UncheckedExpression)`. `synthesize_match_expr` (`:11713–11970`), `pattern_exact_case_type` (`:11973–11997`), `pattern_common_proof` (`:12000–12046`). |
| `telos-semantic/src/checker/statement.rs` | `:350–650`, `:664–965`, `:1118–1456` | `for` lane resolution (`:350–640`) handles both exact static iteration rows and general runtime loops, emitting `PatternSiteKind::ForLane`. `check_let_binding` (`:1118–1456`) splits declarations into two unrelated lanes: `resolve_declaration_product` (`:1361–1411`, nominal products only, explicitly rejects `BindingPhase::Static` at `:1367–1375`) vs legacy `validate_declaration_pattern` (`:895–963`) + `bind_declaration_pattern` (`:664–884`). |
| `telos-semantic/src/checker/control.rs` | `:170–370`, `:418–560` | `condition_truth` (`:176–188`), `analyze_condition_split_with_typed` (`:214–253`), `diagnose_open_runtime_proof_conditions` (`:255–272`), `check_branch_proof_escape` (`:418–475`). |
| `telos-semantic/src/checker/flow/` | `predicate.rs:1–857`, `transfer.rs:1–520`, `state.rs:1–1298` | `extract_proof_facts` (`predicate.rs:13–31`) handles `Not`, `And` (true), `Or` (false, prune-only). `extract_flow_proof_facts` (`:37–79`) strips open runtime predicates. `open_proof_predicate_ranges` (`:85–111`) detects open `TDR-0106` goals. `extract_trusted_predicate` (`:527–573`) returns a single `Option<TrustedFlowPredicate>` and does **not** recurse into `BinaryOp::And`/`Or`. `apply_predicate_with_control` (`transfer.rs:58–107`) refines `IsInstance`/`IsNotInstance`/`IsNil`/`NotNil`/`Equal`/`NotEqual`. `FlowState::invalidate_opaque_calls` (`state.rs:1017`) drops mutable refinements and restores field contracts. |
| `telos-semantic/src/checker/gadt_proof.rs` & `proof_predicate.rs` | `gadt_proof.rs:1–1476`, `proof_predicate.rs:1–68` | `merge_branch_proofs` (`gadt_proof.rs:439`), `apply_branch_proof` (`:625`), `solve_gadt_branch_proof` (`:533`). `ProofPredicateKind` (`Equivalent`, `Subtype`, `Conforms`) and `ProofPredicateGoal` (`proof_predicate.rs:10–23`). |
| `telos-semantic/src/data_semantics.rs` | 1–780 | `DataComponentSemantic::is_projectable` (`:33`, `!local_name.starts_with('_')`; no per-component `visibility` field yet). `NominalProductProjection::form` (`:287–303`) takes `is_visible` predicate. `NominalProductProjection::select(&self, coordinates, complete)` (`:308–346`) already supports `complete: bool` (`false` for `...` discard) and returns `DataProjectionSelectionError::{Symbolic, Unavailable, Duplicate, Incomplete}` without leaking hidden components. |
| `telos-semantic/src/diagnostic.rs` | `:184–202`, `:510–522`, `:757–769` | Contains 11 legacy match/pattern codes with underscore/dotted naming (`match.non_exhaustive`, `match.arm_redundant`, `match.pattern.duplicate_binding`, `match.pattern.or_binding_mismatch`, `match.pattern.or_redundant`, `match.pattern.impossible`, `match.analysis.blocked`, `match.pattern_unresolved`, `match.pattern_arity_mismatch`, `match.pattern_field_mismatch`, `match.pattern_contradictory`), plus `declaration.pattern_refutable`, `type-test.*`, `proof.refinement.*`. Missing 22 new codes from `spec/diagnostics-and-conformance.md` §1. |
| `telos-semantic/src/static_eval/pattern.rs` | 1–462 | Evaluates `Wildcard`, `Binding`, `TypeTest` (returns `Symbolic` on `RuntimeCarrier`), `Char`, `Tuple` (fixed closed only), `Product` (compares `data_result_type != product.ty` without generic substitution), `Variant`, `Or`, `Record` (open-by-default bug, no `rest`, falls back symbol→string), `List` (rejects non-wildcard `rest` with `UnsupportedExpression`), `Map` (unconditionally returns `NoMatch` at `:355`). |
| `telos-semantic/src/static_eval/machine.rs`, `static_callable.rs`, `static_definition.rs`, `static_value/store.rs` | `machine.rs:4528–4815, 5046–5150, 6480–6685`; `static_callable.rs:645–675, 944–978, 1736–1785`; `static_definition.rs:92–245`; `store.rs:430–660` | Two static execution engines: source-backed (`machine.rs:4528+`, handles `Match` and `For` only; rejects `IfLet`, `WhileLet`, destructuring `Let`) and lowered `OperationalNode` (`static_callable.rs` + `machine.rs:6480+`, handles `OperationalNode::Match` without guards; rejects destructuring `Let`, `For`, `IfLet`, `WhileLet`). `StaticValueData` has `Unit`, `Bool`, `Char`, `Int(StaticInt)`, `Float`, `String`, `Symbol`, `SelectorPattern`, `Type`, `TestCarrier(TypeId)`, `Tuple(StaticTupleId)` (two-lane backed), `Sequence(StaticSequenceId)` (`Array`/`Vector` only — no `List`), `Record(StaticRecordId)` (sorted heterogeneous `FieldKey`), `Data` (incl. `Selector` as 3-component `Data`), `Variant`. **No `StaticValueData::Map` variant exists yet.** |
| `telos-semantic/src/checker/static_body.rs` & `types/proof.rs` | `static_body.rs:505–615`; `proof.rs:31, 405–520` | Freezes `MatchResolutionIndex` and `PatternSiteResolutionIndex` into `FrozenCallableProofs` via `freeze_callable_proofs`. Must be extended for new `PatternResolution` variants, `MatchGuardResolution`, and `MatchTestResolutionIndex`. |

### 2. Audit of `Pack` Pattern Remnants (`TDR-0111`)

- **Pattern layer is clean:** `rg "Pack|pack"` over `match_semantics.rs`, `checker/pattern.rs`, `checker/coverage/pattern.rs`, and `static_eval/pattern.rs` returned **0 matches**.
- **Non-pattern legacy `Pack` remains in type/static-value internals:** `TypeData::Pack`/`PackFromPacks` (`types/store.rs:395–399`), `StaticValueData::Pack` (`static_value/store.rs:652`), and `selector_slots_to_flatten` (`static_value/store.rs:2426–2456`, where static `Selector` values store their 3rd component `slots` as a `StaticPackId`). Pattern resolution and static pattern evaluation must **never** expose or match proper `Pack` values; when decoding a static `Selector` value (`StaticValueData::Data` with `owner == UniverseKey::Selector`), extract canonical `Selector` via a dedicated store helper without exposing `StaticPackId` to pattern semantics.

### 3. Live Bugs, Collisions & Spec Divergences Discovered

| # | Severity | Live Location | Concrete Defect vs Normative Spec |
|---|---|---|---|
| **B1** | High | `checker/pattern.rs:377–395`, `match_semantics.rs:120` | **Record `rest` silently dropped:** `let _ = resolve_pattern_with_mode(ctx, rest_pat, ...)` throws away the resolved rest pattern because `PatternResolution::Record` stores only `Box<[ResolvedRecordFieldPattern]>` with `label: Box<str>` (not `FieldKey`, no `rest`). |
| **B2** | High | `checker/pattern.rs:250–256`, `:1581–1587` | **OR-pattern binding-parity bypass:** `alternative_bindings.iter().filter(\|alt\| !alt.is_empty())` drops zero-binding alternatives before `commit_shared_bindings`, so `Some(x) \| None` silently passes without `pattern.or-binding-mismatch` (`MATCH-I14`, `MC-OR-02`). |
| **B3** | High | `checker/pattern.rs:160–170`, `checker/statement.rs:765–800` | **Sequence `*rest` violates owner-family preservation (`MATCH-I11`, `MC-COL-01`):** `sequence_pattern_types` always returns `List<T>` for `*rest`, even when matching `Array<T>` or `Vector<T>`, and ignores union subjects like `List<Int> \| Array<Int>`. |
| **B4** | High | `checker/pattern.rs:666–676` | **Nominal product restrictions & visibility bypass:** (a) `!complete` is rejected, blocking `Point(x, ...)` / `Account { id, ... }`; (b) `NominalProductProjection::form(..., \|_\| true)` passes a constant `true` visibility predicate instead of viewer-scoped synthesized-getter accessibility (`DATA-DECOMP-PROJECTED`); (c) `ctx.store.contains_any_type_parameter(subject.canonical)` rejects nominal product patterns inside generic functions (`fn f<T>(p: Pair<T>)`). |
| **B5** | High | `checker/expression.rs:11743` | **Match arms resolved against initial scrutinee instead of residual `R_i`:** `resolve_pattern_for_knowledge` receives `scrutinee_subject` on every arm instead of the residual space `R_i`, breaking residual narrowing in `P is T` (`type-tests-and-or-patterns.md` §1.3) and catch-all binding types after prior variant/type-test arms. |
| **B6** | High | `checker/expression.rs:12000–12046` | **`pattern_common_proof` drops nested GADT proofs and fails to skip unreachable OR branches:** Only recurses into `Variant` and `Or`; nested GADT variants inside `Tuple`/`Product`/`Record`/`Sequence`/`Map`/`TypeTest` lose their `BranchProofEnvironment`. On `Or`, intersects all alternatives instead of reachable alternatives only (`MATCH-I14`). |
| **B7** | High | `checker/expression.rs:1420–1660` | **`if let` / `while let` gaps:** (a) `if let ... else` resets to `before` with zero negative flow refinement (`CurrentType(expr) \ space(P)`); (b) neither site activates `BranchProofEnvironment` or checks `proof.refinement.escape`; (c) neither emits `pattern.irrefutable-if-let`; (d) `pattern_exact_case_type` only refines `TypeTest`/`Variant`/`Or`. |
| **B8** | High | `checker/flow/predicate.rs:527–573`, `checker/control.rs:214–253` | **Compound `and`/`or` value flow refinement broken:** `extract_trusted_predicate` returns a single `Option<TrustedFlowPredicate>` and never recurses into `BinaryOp::And`/`Or`. Thus `if x is Int and y is String { ... }` loses both value refinements inside `then` (and in match guards `MC-GRD-04`). |
| **B9** | High | `checker/statement.rs:895–963, 1361–1411`, `checker/pattern.rs:45–104` | **Split declaration-site lane & `const` rejection:** `resolve_declaration_product` only accepts nominal products with wildcard/binding leaves and explicitly rejects `BindingPhase::Static` (`const`); `validate_declaration_pattern` unconditionally rejects all `Or` and `Variant` patterns (breaking `let (Ok(x) \| Error(x)) = res` and single-variant sums, `MC-SITE-01`); `bind_declaration_pattern` does not verify closed-by-default irrefutability on `Tuple`/`Record`/`List` and drops non-symbol record keys. |
| **B10** | High | `checker/type_test.rs:515–593`, `:687, 756` | **Type-test kernel gaps for pattern reuse:** (a) `classify_pattern_type_test` takes `subject_type: TypeId` (no `Option<TypeId>` for `Dynamic`) and collapses `Blocked`/terminal proof failure to `None`; (b) `bare_non_static_binding_target` only accepts bare identifiers, not qualified paths of `TestOf<B>`; (c) `TypeData::Existential` (`any Display`) is rejected by `type_is_ground`/`:687` despite `type-tests-and-or-patterns.md` §1.2 admitting existential trait targets. |
| **B11** | High | `static_eval/pattern.rs:130, 198, 280–355` | **Static pattern evaluation parity failures (`MATCH-I05`):** (a) `Record` does not enforce closed exact key count, has no `rest`, and falls back from `FieldKey::Symbol` to `FieldKey::String`; (b) `List` rejects non-wildcard `*rest` with `UnsupportedExpression`; (c) `Map` unconditionally returns `NoMatch`; (d) `Product` compares `data_result_type != product.ty` without applying `membership.substitution`; (e) `TypeTest` `RuntimeCarrier` returns `Symbolic` instead of consulting static `TestCarrier(TypeId)`; (f) `Tuple` has no rest lanes. |
| **B12** | High | `static_eval/machine.rs:4528–5150, 6480–6685`, `static_callable.rs:645–675, 944–978` | **Static execution site & guard gaps:** Source-backed evaluator lacks guards, `MatchTest`, `IfLet`, `WhileLet`, destructuring `Let`/`Const`, and turns `for` `NoMatch` into `UnsupportedExpression` instead of `StaticRaise` (`MC-SITE-02`). Lowered `OperationalNode` lacks guards (and staged-binding rollback), `MatchTest`, `IfLet`, `WhileLet`, destructuring `Let`, and `For`. |
| **B13** | Medium | `checker/expression.rs:9997` | **Unchecked `RelationOp::Matches` & `RelationOp::Understands`:** Both return `TypedExpression::unknown(UnknownReason::UncheckedExpression)`. `RelationOp::Matches` must be retired in favor of `Expr::MatchTest`; `Understands` is required by `MC-GRD-04` (`target understands write(_)`). |
| **B14** | Medium | `diagnostic.rs:184–202, 510–522, 757–769` | **Diagnostic code spelling & severity mismatch:** All live match codes use underscores (`match.non_exhaustive`, `match.arm_redundant`, `match.pattern.duplicate_binding`, `match.pattern.or_binding_mismatch`) vs spec hyphens (`match.non-exhaustive`, `match.unreachable-arm`, `pattern.duplicate-binding`, `pattern.or-binding-mismatch`). Live emits `Error` for redundant/impossible arms & OR alternatives; spec requires `Warning` (`match.unreachable-arm`). |
| **B15** | Medium | `checker/pattern.rs:697–761, 331–351` | **Missing duplicate-key & non-symbol key validation:** Neither `Tuple`, `Record`, nor `Map` pattern resolution rejects duplicate keys (`pattern.duplicate-key`); `Record` patterns ignore non-symbol and computed `[constExpr]` `FieldKey`s; `Map` patterns cannot distinguish `Map {}` from `Map { ... }` or check `Bool`/normalized-`BigInt` keys. |

### 4. Reuse vs Refactor vs Delete/Retire Matrix

| Component | Disposition | Rationale |
|---|---|---|
| `checker/type_test.rs` (`prove_membership`, `runtime_evidence`, `prove_disjoint`, `runtime_test_carrier_bound`, `TypeTestClassification`, `TypeTestRuntimeEvidence`, `CheckedMembershipTarget`) | **REUSE + EXTEND** | Already implements `TT-ONE-MEMBERSHIP-KERNEL`. Extend `classify_pattern_type_test` to accept `Option<TypeId>`, return structured `PatternTypeTestOutcome` (preserving `BlockReason`), support path `TestOf<B>` targets, and share canonical type narrowing. |
| `data_semantics.rs` (`NominalProductProjection`, `materialize_data_projection_shape_for`, `DataProjectionSelectionError`) | **REUSE + WIRE** | Already implements `DATA-DECOMP-PROJECTED` and `complete: bool` (`...`). Wire real viewer-scoped synthesized-getter visibility predicate in `checker/pattern.rs` instead of `\|_\| true`. |
| `checker/contextual_variant.rs` (`expected_owners`, `discover`, `nominal_owner_types`) | **REUSE** | Already retains specialization-aware owner candidates and GADT refutation checks without spelling-based resolution. |
| `checker/gadt_proof.rs` & `checker/proof_predicate.rs` | **REUSE + EXTEND** | Already implements `merge_branch_proofs`, `apply_branch_proof`, and `TDR-0106` `Equivalent`/`Subtype`/`Conforms` proof goals and escape checks (`check_branch_proof_escape`). |
| `match_semantics.rs` (`PatternResolution`, `MatchArmResolution`, `PatternSiteResolution`) | **REFACTOR** | Upgrade in place to carry literals, discrete ranges, selectors, recursive `TypeTest`, two-lane `Tuple` rests, `Record` `FieldKey` + `rest`, `Product` `has_rest` + generic membership, `Sequence` owner-preserving rest, `Map` modes, `MatchGuardResolution`, and new `MatchTestResolution`. |
| `checker/pattern.rs` (`resolve_pattern_with_mode`, `resolve_record_pattern`, `resolve_contextual_product`, `commit_shared_bindings`, `sequence_pattern_types`) | **REFACTOR** | Fix bugs B1–B4, B15; thread `PatternBindingPolicy` (`AllowBindings` vs `ForbidBindings`), residual `CoverageSubject`, and per-alternative reachability. |
| `checker/flow/predicate.rs` & `checker/control.rs` (`extract_trusted_predicate`, `analyze_condition_split_with_typed`) | **REFACTOR** | Generalize from single `Option<TrustedFlowPredicate>` to composable `ConditionFlowFacts` / recursive `and`/`or`/`not` transfer supporting `is`, `matches`, `not matches`, and `understands`. |
| `checker/statement.rs` (`validate_declaration_pattern`, `bind_declaration_pattern`) & `checker/pattern.rs` (`resolve_declaration_product`) | **DELETE / RETIRE (REPLACE)** | Replace the split two-lane declaration machinery with one unified `resolve_declaration_pattern` using the canonical `CoverageEngine` irrefutability judgment + explicit `Dynamic` checked-boundary flag (`ADR-0046`), covering `let`, `let mut`, and `const`. |
| `checker/expression.rs:9997` (`RelationOp::Matches` arm) | **DELETE / RETIRE** | Retired per `match-predicate.md` §1; replaced by dedicated `Expr::MatchTest` synthesis. |
| `static_eval/pattern.rs`, `static_eval/machine.rs`, `static_callable.rs`, `static_definition.rs` | **REFACTOR + EXTEND** | Complete full pattern parity, guard staging/rollback, `MatchTest`, `IfLet`, `WhileLet`, destructuring `Let`/`Const`, and `For` `StaticRaise`. |

### 5. Blast-Radius Audit (Workspace Consumers of `PatternResolution` / `MatchResolution` / `PatternSiteResolution`)

Every exhaustive match on `PatternResolution` or structural construction of `MatchResolution` / `MatchArmResolution` / `PatternSiteResolution` verified in live code:

1. `telos-semantic/src/match_semantics.rs:106–260` (definitions)
2. `telos-semantic/src/checker/pattern.rs:172–1872` (producer, `remap_pattern_bindings`, `blocked_reason_for_resolution`, `coverage_pattern_for_resolution`)
3. `telos-semantic/src/checker/expression.rs:1420–1660, 11713–12046` (`match`, `if let`, `while let`, `pattern_exact_case_type`, `pattern_common_proof`)
4. `telos-semantic/src/checker/statement.rs:419, 587, 1361–1411` (`for`, `let`/`const`)
5. `telos-semantic/src/checker/context.rs:2125–2126, 8672–8870` & `checker/analysis.rs:1102–1103` (add `match_test_resolutions`)
6. `telos-semantic/src/checker/provenance.rs:222–267` (span relocation over `PatternResolution` + new `MatchTestResolution` & `MatchGuardResolution`)
7. `telos-semantic/src/checker/static_body.rs:505–615, 883–900` (static owner proof freezing + `match_test_resolutions`)
8. `telos-semantic/src/types/proof.rs:31, 405–520` (`freeze_callable_proofs` — **Track 4 handoff / shared**)
9. `telos-semantic/src/static_callable.rs:75–85, 944–978, 1736–1785` (`lower_match`, `collect_pattern_bindings`)
10. `telos-semantic/src/static_eval/pattern.rs:95–357` & `static_eval/machine.rs:4528–4815, 5046–5150, 6480–6685`
11. `telos-semantic/src/db/fingerprint.rs:4303–4575` & `db/fingerprint_case_tests.rs` (**Track 4**)
12. `telos-semantic/src/artifact/export/proof.rs:14–480`, `artifact/import/proof.rs:10–660`, `artifact/import.rs:7611`, `artifact/roots.rs:677–805` (**Track 4**)
13. `telos-semantic/src/tooling/patterns.rs` & `telos-lsp/src/code_actions.rs:66` (**Track 3**)
14. `telos-core/src/modules/semantic_lowering.rs:6803, 10307–10570` (**Track 4**)

---

## Part II — Architectural & Patch-Grade Implementation Plan

### 1. Plan Authority Contract (`FIXED` / `MECHANICALLY FLEXIBLE` / `VERIFY-FIRST`)

#### FIXED (Must Be Preserved Without Deviation)
1. **Single membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`, `MATCH-I12`):** `P is T`, `is T`, `(P is T) is U`, `P is runtimeTest`, and applied generic nominal products (`Pair<Int>(a, b)`) must resolve, prove, and certify runtime plans exclusively through `checker/type_test.rs`. Never duplicate class-ancestry, surface, or generic-witness logic in `checker/pattern.rs` or `static_eval/pattern.rs`.
2. **Three-state proof discipline (`MATCH-I16`):** Every `Blocked(BlockReason)` or `SelectorPatternIntersection::Unrepresentable` propagates untouched through `PatternResolution`, `MatchArmResolution`, `MatchTestResolution`, `PatternSiteResolution`, and `StaticPatternMatchOutcome`. Never coerce `Blocked` to `false`, `Impossible`, `Redundant`, or `Exhaustive`.
3. **Closed-by-default products, zero `Pack` (`TDR-0111`, `MATCH-I07`, `MATCH-I08`, `MATCH-I09`):** Rest-free `Tuple`, `Record`, and nominal `data` products are exact over their observable surface. `...` discards unmatched visible entries only. `*`/`**`/`***` on nominal products are hard errors (`pattern.nominal-binding-rest`). `Tuple` labeled lanes are ordered; `Record` keys are unordered `FieldKey`s.
4. **Viewer projection authority (`DATA-DECOMP-PROJECTED`, `DATA-DIAG-NO-LEAK`):** Nominal product resolution filters strictly through viewer-accessible synthesized getters and rejects slot-only (`_name`) components without exposing hidden shape metadata.
5. **Deterministic bare-identifier order & binding-free `matches` (`syntax-and-grammar.md` §3.7, `MATCH-I19`):** Exact 3-step bare-identifier order; strict binding prohibition in `matches`/`not matches` (including `{ a }` and `(_: a)` puns, `n is T`, and named rests).
6. **OR-pattern syntactic parity & reachable-only joining/proof intersection (`MATCH-I14`):** Parity holds over ALL syntactic alternatives; union type joins and `BranchProofEnvironment` intersections run over REACHABLE alternatives only.
7. **T1077 sound guard semantics (`MATCH-I15`):** Guards require static `Bool`; bindings in guards are immutable; `ProvenTrue` consumes `Space(P)`; `ProvenFalse` warns unreachable and excludes arm from result joins; runtime guards consume zero coverage space; guard mutations/yields invalidate outer mutable refinements for arm body and subsequent arms.
8. **Sequence owner-family preservation (`MATCH-I11`):** Admitted sequence owners are strictly canonical `List`, `Array`, `Vector`; `*rest` preserves the matched owner family (or union of admitted families).
9. **Static/runtime parity (`MATCH-I05`, `MATCH-I02`, `MATCH-I04`):** Scrutinee evaluates once even on constant `matches`; staged bindings roll back atomically on child/alternative/guard failure; static evaluation matches runtime outcomes across all static-eligible constructs.

#### MECHANICALLY FLEXIBLE (Local Implementer Discretion)
- Private helper decomposition inside `checker/pattern.rs`, `checker/flow/predicate.rs`, `static_eval/pattern.rs`, and `static_eval/machine.rs`.
- Exact internal field ordering/naming of helper structs (e.g., `PatternResolveContext`, `GuardAnalysisOutcome`, `ConditionFlowFacts`) as long as the published semantic IR contracts in §2 below are preserved.
- Allocation strategy (`Vec` vs `SmallVec` vs `Box<[_]>`) in transient checker buffers.

#### VERIFY-FIRST (Confirm Against Live Tree Before Coding Each Slice)
1. **Track 1 AST shapes (`telos-ast/src/ast.rs`):** Verify exact field names of Track 1's new `Pattern` variants (`Literal`, `Range`, `Selector`, `SelectorPattern`, updated `TypeTest { inner, target, ... }`, two-lane `Tuple`, `Record`, `Sequence`, `Map`), `MatchArm.guard`, and `Expr::MatchTest` before wiring `checker/pattern.rs` and `checker/expression.rs`.
2. **Track 3 Coverage API (`checker/coverage/usefulness.rs` & `pattern.rs`):** Verify exact signatures of Track 3's `CoverageEngine::residual_subject(...)`, `CoverageEngine::classify_guard_consumption(...)`, `CoverageEngine::complement_type(...)` (for negative flow refinement `CurrentType(x) \ space(P)`), and new `CoveragePattern` variants.
3. **Synthesized getter visibility storage for `data` products:** Verify whether `DataInfo` or `SurfaceDispatchResolver` holds the synthesized getter `Visibility` for each `DataComponentSemantic` before replacing `|_| true` at `checker/pattern.rs:676`.
4. **Coordinator rulings on Open Decisions (§3 of Part III):** Confirm diagnostic code strings/severities, `Understands` scope, `Existential` (`any Trait`) runtime test scope, and `StaticValueData::Map` before finalizing those slices.

---

### 2. Concrete Semantic IR Designs (`telos-semantic/src/match_semantics.rs`)

#### 2.1 Updated `PatternResolution<R, S, K>`

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PatternResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Wildcard,
    Literal(ResolvedLiteralPattern),
    Range(ResolvedRangePattern),
    Selector(Selector),
    SelectorPattern(SelectorPattern),
    Binding {
        binding: BindingId,
        name: Box<str>,
        knowledge: TypeKnowledge,
    },
    TypeTest(ResolvedTypeTestPattern<R, S, K>),
    Variant(ResolvedVariantPattern<R, S, K>),
    Product(ResolvedProductPattern<R, S, K>),
    Or(ResolvedOrPattern<R, S, K>),
    Tuple(ResolvedTuplePattern<R, S, K>),
    Sequence(ResolvedSequencePattern<R, S, K>),
    Record(ResolvedRecordPattern<R, S, K>),
    Map(ResolvedMapPattern<R, S, K>),
}
```

Supporting concrete types:

```rust
/// Normalized canonical scalar/unit literals (`MATCH-I06`).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedLiteralPattern {
    Bool(bool),
    Char(char),
    /// Normalized arbitrary-precision mathematical integer (`-0 == 0 == 0x0 == 0_0`).
    Int(crate::scalar::StaticInt),
    /// Normalized UTF-8 scalar sequence (no interpolation).
    String(Box<str>),
    /// Interned symbol spelling (disambiguated from getter `Selector`).
    Symbol(Box<str>),
    /// Singleton `()` (`Tuple<>`).
    Unit,
}

/// Validated non-empty discrete scalar interval (`Int` or `Char`).
/// `a..=a` is diagnosed with `pattern.singleton-range` and may normalize to
/// `ResolvedLiteralPattern` or retain `start == end, inclusive == true`
/// (prefer retaining `ResolvedRangePattern` with exact normalized bounds so
/// provenance and AST-to-IR correspondence remain crisp; coverage lowers
/// singleton ranges to point intervals).
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedRangePattern {
    Int {
        start: Option<crate::scalar::StaticInt>,
        end: Option<crate::scalar::StaticInt>,
        inclusive: bool,
    },
    Char {
        start: Option<char>,
        end: Option<char>,
        inclusive: bool,
    },
}

/// Recursive positive semantic membership pattern `P is T` / `is T` / `(P is T) is U` / `P is runtimeTest`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTypeTestPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Subject static type entering this test (`None` iff explicit `Dynamic`).
    pub subject_type: Option<TypeId>,
    /// Certified target: static proper `TypeId` or runtime `TestOf<B>` carrier binding/path.
    pub target: crate::checker::type_test::CheckedMembershipTarget,
    /// Certified membership decision on the single kernel (`TT-ONE-MEMBERSHIP-KERNEL`).
    pub classification: Result<crate::checker::type_test::TypeTestClassification, BlockReason>,
    /// Narrowed subject knowledge passed into `inner` when membership succeeds.
    pub narrowed_subject: TypeKnowledge,
    /// Inner recursive pattern (`Wildcard` for `is T`, `Binding` for `n is T`,
    /// nested `TypeTest` for `(P is T) is U`, structural pattern for `[h, *t] is List<Int>`).
    pub inner: Box<PatternResolution<R, S, K>>,
}

/// Nominal `data` product observation (`DATA-DECOMP-PROJECTED`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedProductPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub owner: DeclarationId,
    pub ty: TypeId,
    /// Present when subject is broader than `ty` (e.g., `Any`, union, or applied generic
    /// `Pair<Int>(a, b)` on `Any` / `Pair<Number>`), certified via `checker/type_test.rs`.
    pub membership: Option<Result<crate::checker::type_test::TypeTestClassification, BlockReason>>,
    pub fields: Box<[ResolvedProductField<R, S, K>]>,
    /// `true` iff `...` visible discard marker was written. Never a binding rest.
    pub has_rest: bool,
    pub blocked: Option<BlockReason>,
}

/// One alternative of an OR pattern, preserving reachability so type joining and
/// proof intersection strictly ignore unreachable alternatives while parity checks all.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedOrAlternative<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub pattern: PatternResolution<R, S, K>,
    pub usefulness: PatternUsefulness,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedOrPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub alternatives: Box<[ResolvedOrAlternative<R, S, K>]>,
}

/// Two-lane ordered anonymous `Tuple` pattern (`MATCH-I07`, `MATCH-I08`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTuplePattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub positional: Box<[ResolvedTuplePositionalEntry<R, S, K>]>,
    pub positional_rest: Option<TupleRestResolution<R, S, K>>,
    pub labeled: Box<[ResolvedTupleLabeledEntry<R, S, K>]>,
    pub labeled_rest: Option<TupleRestResolution<R, S, K>>,
    /// Mutually exclusive with `positional_rest` and `labeled_rest`.
    pub complete_rest: Option<TupleRestResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTuplePositionalEntry<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub index: usize,
    pub component_index: Option<usize>,
    pub child: PatternResolution<R, S, K>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedTupleLabeledEntry<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Zero-based position within the ordered labeled lane.
    pub labeled_index: usize,
    pub label: Box<str>,
    pub component_index: Option<usize>,
    pub child: PatternResolution<R, S, K>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TupleRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Unordered anonymous `Record` pattern (`MATCH-I07`, `MATCH-I08`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRecordPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub fields: Box<[ResolvedRecordFieldPattern<R, S, K>]>,
    pub rest: Option<RecordRestResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedRecordFieldPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    /// Canonical `FieldKey` (`Symbol | String | Int | Bool`, after static resolution of `[constExpr]`).
    pub key: K,
    pub field_type: TypeKnowledge,
    pub child: Box<PatternResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RecordRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        /// Preserves optionality and `T0714` captured tail variable `R` when exact.
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Bitmask of recognized canonical sequence owner families (`MATCH-I11`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SequenceOwnerMask(pub u8);
impl SequenceOwnerMask {
    pub const LIST: u8 = 0b001;
    pub const ARRAY: u8 = 0b010;
    pub const VECTOR: u8 = 0b100;
    pub const ALL: Self = Self(Self::LIST | Self::ARRAY | Self::VECTOR);
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedSequencePattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub admitted_owners: SequenceOwnerMask,
    pub prefix: Box<[PatternResolution<R, S, K>]>,
    pub rest: Option<SequenceRestResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SequenceRestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    Discard,
    Capture {
        /// Exact owner-preserving remainder type (`List<T>`, `Array<T>`, `Vector<T>`, or union).
        remainder_type: TypeKnowledge,
        pattern: Box<PatternResolution<R, S, K>>,
    },
}

/// Canonical `Map` pattern (`products-sums-and-collections.md` §5.2).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MapPatternMode {
    /// `Map {}` — exact empty map (`size == 0`).
    ExactEmpty,
    /// `Map { ... }` — any canonical `Map`.
    AnyMap,
    /// `Map { k1: p1, ... }` — required-key subset match.
    RequiredSubset,
}

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub enum ResolvedMapKey {
    Symbol(Box<str>),
    String(Box<str>),
    Int(crate::scalar::StaticInt),
    Bool(bool),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedMapEntryPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub key: ResolvedMapKey,
    pub child: Box<PatternResolution<R, S, K>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedMapPattern<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub mode: MapPatternMode,
    pub entries: Box<[ResolvedMapEntryPattern<R, S, K>]>,
}
```

#### 2.2 Guard, Site & `MatchTest` Products

```rust
/// T1077 sound constant/proof guard classification (`guards-and-coverage.md` §1.3).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum GuardClassification {
    ProvenTrue,
    ProvenFalse,
    RuntimeDependent,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchGuardResolution {
    pub expression: Option<ExpressionId>,
    pub range: SourceRange,
    pub condition_knowledge: TypeKnowledge,
    pub classification: GuardClassification,
    /// Outer mutable bindings directly mutated or invalidated by effectful calls/yields in the guard.
    pub invalidates_opaque_flow: bool,
    pub mutated_outer_bindings: Box<[BindingId]>,
}

/// Updated `MatchArmResolution<R, S, K>` — adds `guard` and optional selector refinement.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchArmResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub arm_index: u32,
    pub pattern: PatternResolution<R, S, K>,
    pub guard: Option<MatchGuardResolution>,
    pub reachable_space: PatternSpaceSummary,
    pub residual_after: PatternSpaceSummary,
    pub bindings: Box<[PatternBindingResolution<R, K>]>,
    pub proof: BranchProofEnvironment<R, K>,
    /// Populated when matching `Site::Sel` / `invocation.selector` (Track 3 contract).
    pub selector_refinement: Option<SelectorArmRefinement>,
    pub usefulness: PatternUsefulness,
    pub branch_result: TypeKnowledge,
}

/// Compiler-owned `x matches P` / `x not matches P` semantic product (`MATCH-I19`).
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum MatchTestClassification {
    /// Positive test `x matches P` is statically always true (negated => always false).
    AlwaysTrue,
    /// Positive test `x matches P` is statically always false (negated => always true).
    AlwaysFalse,
    RuntimeDependent,
    Blocked,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MatchTestResolution<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> {
    pub expression: ExpressionId,
    pub source_range: SourceRange,
    pub subject_expression: Option<ExpressionId>,
    pub subject: TypeKnowledge,
    pub negated: bool,
    pub pattern: PatternResolution<R, S, K>,
    pub classification: MatchTestClassification,
    pub blocked: Option<BlockReason>,
    /// Sound narrowed type of subject on positive match (`CurrentType & space(P)`).
    pub positive_refinement: Option<TypeId>,
    /// Sound narrowed type of subject on negative match (`CurrentType \ space(P)`),
    /// always `None` if `pattern` contains a runtime `TestOf<B>` or complement is unrepresentable.
    pub negative_refinement: Option<TypeId>,
}

pub type MatchTestResolutionIndex<R = RigidTypeVariableId, S = RigidScopeId, K = FieldKey> =
    AnalysisMap<ExpressionId, MatchTestResolution<R, S, K>>;
```

Updated `PatternSiteResolution<R, S, K>` gains:
- `pub proof: BranchProofEnvironment<R, K>` (for `if let` / `while let` GADT & selector proofs)
- `pub dynamic_checked_boundary: bool` (true iff `PatternSiteKind::Declaration` lowered over explicit `Dynamic` per `ADR-0046`)
- `pub negative_refinement: Option<TypeId>` (for `if let` `else` branch)

---

### 3. Detailed Algorithms & Edge-Case Specifications

#### 3.1 Deterministic Bare-Identifier Resolution & Binding-Free Mode (`syntax-and-grammar.md` §3.7, `match-predicate.md` §3)

Thread `BindingPolicy` (`AllowBindings` vs `ForbidBindings { site_range: SourceRange }`) through `resolve_pattern_with_mode`:

1. **Bare `Pattern::Name { name, range }`:**
   - **Step 1:** Run `try_resolve_contextual_singleton(ctx, name, range, subject)`.
     - If `owner_candidates.len() == 1` → return `PatternResolution::Variant(...)` (admitted in **both** `AllowBindings` and `ForbidBindings`).
     - If `owner_candidates.len() > 1` → emit `pattern.ambiguous-variant` (require `Owner::Variant`) and return blocked `ResolvedVariantPattern`.
   - **Step 2:** No contextual nullary variant applies:
     - If `AllowBindings` → declare fresh binding via `bind_name_pattern` (checking per-alternative duplicate binding).
     - If `ForbidBindings` → emit `matches.binding-not-allowed` at `range` with fix guidance (`use '_' or 'Owner::Variant' or 'if let'`) and return `PatternResolution::Wildcard` (no binding allocated).
2. **Always-binding shorthands in `ForbidBindings`:**
   - Record shorthand `{ b }` (where AST marks `is_shorthand: true` or key-pun) → **always** binds `b`, never attempts contextual variant lookup; in `ForbidBindings` immediately emit `matches.binding-not-allowed` suggesting `{ b: _ }`.
   - Tuple pun `(_: a)` (where AST marks `is_pun: true`) → **always** binds `a`; in `ForbidBindings` immediately emit `matches.binding-not-allowed` suggesting `a: _`.
   - `n is T` → inner pattern is `Pattern::Name("n")`. Resolving `inner` under `ForbidBindings` against narrowed subject `R_i & T` admits unambiguous contextual nullary variants (e.g., `None is Option<Int>`) while rejecting variable bindings like `n is Int` with `matches.binding-not-allowed` (hint: `is Int` or `x is Int`).
   - Named rests (`*tail`, `**rest`, `***all`) → recurse into inner rest pattern with `ForbidBindings`: `*_`, `**_`, `***_`, `*(1, _)` succeed with zero bindings; `*tail` / `**rest` / `***all` hit Step 2 and emit `matches.binding-not-allowed` suggesting `...`.
3. **Never compare outer variables or `const`s by bare name:** Step 2 never consults lexical value/const scopes; outer values require an arm guard (`x if x == limit`).

#### 3.2 Literals, Normalization, `Float` Rejection & Discrete Ranges (`literals-and-ranges.md`)

1. **Exact literals:**
   - `Bool(b)` → `ResolvedLiteralPattern::Bool(b)`.
   - `Char(c)` → `ResolvedLiteralPattern::Char(c)`.
   - `Int { digits, radix, negated }` → strip `_`, parse via `BigInt::parse_bytes`, negate if `negated`, construct `StaticInt::new(val)`. Because `BigInt::from(0) == -BigInt::from(0)`, `-0`, `0`, `0x0`, and `0_0` normalize to identical `StaticInt::Small(0)` (`MC-LIT-02`).
   - `String(s)` → already unescaped UTF-8 from lexer (`"a" == "\u{61}"`, `MC-LIT-03`). Interpolated string nodes emit `pattern.interpolated-string` (also guarded in Track 1 parser).
   - `Float` literal or `Float` range → emit `pattern.float-literal-unsupported` directing author to binding + guard (`MC-LIT-06`).
   - `Unit` (`()`) → `ResolvedLiteralPattern::Unit`.
2. **`#name` Symbol vs Getter-`Selector` disambiguation (`selectors-and-interception.md` §2):**
   - Check overlap of `subject.canonical` with canonical `Symbol` (`!prove_disjoint(subject, Symbol)`) and canonical `Selector` (`!prove_disjoint(subject, Selector)`), treating `Any` and `Dynamic` as overlapping both:
     - Overlaps `Selector` only → `PatternResolution::Selector(Selector::getter(name))`.
     - Overlaps `Symbol` only → `PatternResolution::Literal(ResolvedLiteralPattern::Symbol(name))`.
     - Overlaps both (`Any`, `Dynamic`, `Symbol | Selector`) → emit `pattern.ambiguous-symbol-or-selector` suggesting `#name is Symbol` or `#name is Selector`, return blocked placeholder (`MC-SEL-05`).
     - Overlaps neither → default to `Symbol` (or `Selector` if unambiguous spelling) so coverage cleanly classifies it `Impossible`.
3. **Discrete ranges (`a..b`, `a..=b`, `..b`, `..=b`, `a..`):**
   - Check endpoint domains: only `Int` and `Char` permitted. Float endpoints → `pattern.float-literal-unsupported`. Mixed (`'a'..10`) or other domains → `pattern.range-domain-mismatch`.
   - Normalize `Int` endpoints to `StaticInt` (`BigInt`).
   - Non-emptiness check:
     - `Int`: if both `start` and `end` exist, require `start < end` (exclusive) or `start <= end` (inclusive); otherwise emit `pattern.empty-range`.
     - `Char`: if exclusive `..'\u{0}'` (`start == None && end == Some('\u{0}') && !inclusive`), emit `pattern.empty-range`. If both bounds exist, require `start < end` (exclusive) or `start <= end` (inclusive); otherwise emit `pattern.empty-range`.
   - Singleton warning: if `inclusive && start == end` (e.g., `5..=5` or `'a'..='a'`), emit warning `pattern.singleton-range` suggesting exact literal `a`.
   - Note on `Char` surrogate gap (`U+D800..=U+DFFF`): Rust `char` already enforces Unicode scalar validity; `'\u{D7FF}'..='\u{E000}'` is valid and non-empty (`U+D7FF < U+E000`).

#### 3.3 Products, Sums, Tuples, Records & Collections (`products-sums-and-collections.md`)

1. **Two-lane `Tuple` resolution (`MATCH-I07`, `MATCH-I08`):**
   - First check contextual nominal ordered product: if the subject is a nominal `DataShape::Tuple`, route immediately to the nominal product resolver (admitting `...` discard and rejecting `*`/`**`/`***` with `pattern.nominal-binding-rest`; **never** fall through to anonymous `Tuple`).
   - Validate duplicate labels in `labeled` lane → `pattern.duplicate-key`.
   - Against `TypeData::Tuple(tuple)` (and `TypeData::Unit` as 0-pos, 0-lab):
     - Positional lane `0..p`: element `i` takes `tuple`'s `i`-th positional entry if present, else `tuple.positional_remainder` typed bound (`AnonymousTupleRemainder::Typed(ty)` → `ty`, `Unconstrained` → `Any`, `None` → impossible/conservative fallback).
     - Positional rest `*pos`: remaining positional elements `p..` plus `tuple.positional_remainder`, packaged as a closed or open `Tuple` type (`store.open_tuple(rem_pos, tuple.positional_remainder, AnonymousTupleRemainder::None)`).
     - Labeled lane `0..l` (**order-sensitive!**): match entry `j` against `tuple`'s `j`-th labeled entry; if label matches, bind its type; if out-of-order on a closed tuple, pattern is statically impossible (handled by Track 3 coverage, still type-check child conservatively with `Any` or the matching entry's type if known, without crashing).
     - Labeled rest `**lab`: remaining trailing labeled entries `l..` (in order!) plus `tuple.labeled_remainder`, packaged as `store.open_tuple(rem_lab, AnonymousTupleRemainder::None, tuple.labeled_remainder)`.
     - Complete rest `***all`: remaining positional entries `p..` + remaining labeled entries `l..` + both remainders, packaged as `store.open_tuple(rem_pos + rem_lab, tuple.positional_remainder, tuple.labeled_remainder)`.
   - Against `TypeData::TupleFromPacks` or `Union` of tuples: compute per-member component/remainder types and union them (or propagate `Blocked` if symbolic pack length prevents exact component typing).
   - Against non-tuple (`Any`/`Dynamic`): resolve children with conservative `Any` (or `Dynamic` knowledge propagation) and remainder type `(...)` (`store.open_tuple([], Unconstrained, Unconstrained)` for `***`, positional-open for `*`, labeled-open for `**`).

2. **Unordered `Record` resolution (`MATCH-I07`, `MATCH-I08`, fixes B1 & B15):**
   - First check contextual nominal unordered product: if subject is a nominal `DataShape::Record`, route to nominal product resolver (rejecting `**rest` with `pattern.nominal-binding-rest`, admitting `...` as `has_rest = true`).
   - Resolve every `RecordPatternEntry.key` to canonical `FieldKey`:
     - Bare `ident` / `#ident` / `#"quoted"` → `FieldKey::symbol(...)`.
     - Bracketed `[expr]` → evaluate static key via `checker/static_key_read.rs` / static literal resolver to `FieldKey::{Symbol, String, Int, Bool}`; non-static or invalid key emits `RecordKeyNotStatic` / `RecordInvalidFieldKey`.
   - Reject duplicate `FieldKey`s in one record pattern → `pattern.duplicate-key`.
   - For each field key `k` against `TypeData::Record(row_id)`:
     - Look up `row.find_field_entry(&k)`:
       - Found (whether `Required` or `Optional` — because matching `{ id, email }` proves `email` is present!) → child subject type is `entry.ty` (unwrapped presence).
       - Not found and `row.tail == Closed` → field cannot exist on this row member. For union subjects (e.g., `{ id: Int } | { id: Int, extra: String }`), filter to matching record union members first; when no member admits the field, let coverage classify the pattern `Impossible` (`match.unreachable-arm` in refutable sites, `declaration.pattern_refutable` in `let`/`const`).
       - Not found and `row.tail == Anonymous(Typed { value_type, .. })` → child subject type is `value_type`.
       - Not found and `row.tail == Anonymous(Unconstrained { .. }) | Parameter(_) | Projection(_)` → child subject type is `Any` (conservative).
   - **Exact `**rest` typing (`MC-PROD-03`, `T0714`):**
     - Remove all matched keys `K_matched` from `row.fields`, preserving `presence` (`Required` / `Optional`) of every remaining field!
     - Construct remainder row:
       - If `remainder_fields.is_empty()` and `row.tail == RecordRowTail::Parameter(r_param)` → remainder type is `TypeData::Record(row_with_empty_fields_and_param_r)` (which is canonically equivalent to `R` in Telos's row algebra; verify whether `TypeStore::record_type` normalizes `{ **R }` to `Record(RecordRowData { fields: [], tail: Parameter(R) })` — yes, per `types/row.rs` & `data_semantics.rs:456`!).
       - Otherwise `store.record_row_type_checked(remainder_fields, row.tail)`.
     - On a union of record types, compute per-matching-member remainder type and take `store.union(...)`.
     - **Store** `RecordRestResolution::Capture { remainder_type, pattern: Box::new(resolved_rest) }` inside `ResolvedRecordPattern.rest` (fixing B1!). For `...`, store `Some(RecordRestResolution::Discard)`.

3. **Nominal `data` products (`MATCH-I09`, `DATA-DECOMP-PROJECTED`, fixes B4):**
   - **Binding rest forbidden:** If `Point(x, *rest)` or `Account { id, **rest }` or `Point(***all)` targets a nominal `data` product, emit `pattern.nominal-binding-rest` suggesting `...` and return blocked `ResolvedProductPattern`.
   - **Discard rest admitted:** `Point(x, ...)` / `Account { id, ... }` sets `complete = false` in `NominalProductProjection::select(&coordinates, complete)` and stores `has_rest: true` on `ResolvedProductPattern`.
   - **Real viewer visibility (`DATA-DECOMP-PROJECTED`):** Replace `|_| true` at `checker/pattern.rs:676` with `|comp| ctx.data_component_is_visible(&info.owner, comp)` which checks `!comp.local_name.starts_with('_')` AND looks up the synthesized getter's `Visibility` on `info.owner` (checking `ctx.declaration_member_is_accessible(&info.owner, vis)`). Diagnostics on selection failure (`Unavailable`, `Incomplete`) emit generic viewer-safe messages without naming hidden components or counts (`DATA-DIAG-NO-LEAK`).
   - **Generic functions & applied generic targets (`Pair<Int>(a, b)`):**
     - Lift the `ctx.store.contains_any_type_parameter(subject.canonical)` rejection at `checker/pattern.rs:670`! `NominalProductProjection::form` calls `materialize_data_projection_shape_for` -> `data_specialization_instantiation`, which ALREADY binds type parameters cleanly (e.g., `Pair<T>` -> components of type `T`)! Only reject when `projection.materialized.state == DataProductShapeState::Symbolic` (open pack/row expansion in `data`).
     - When an explicit nominal product pattern (`Point(x, y)` or `Pair<Int>(a, b)`) is matched against a broader subject (`Any`, `Dynamic`, `Point | String`, or `Pair<Number>`): run `classify_pattern_type_test_for_type(ctx, subject_opt, target_ty, range)` on the single membership kernel and store `membership: Some(...)` on `ResolvedProductPattern`! If `Unsupported`, fail closed with the membership kernel's diagnostic (never erase `Pair<Int>` to raw `Pair`).

4. **Recognized sequences (`MATCH-I11`, fixes B3):**
   - Write `sequence_pattern_families_and_types(ctx, subject: TypeId) -> SequencePatternTyping`:
     - Decompose `subject` across unions (`TypeData::Union`):
     - Collect each member whose `applied_nominal_static_parts` has declaration in `{ core_ids.list, core_ids.array, core_ids.vector }`:
       - Record its `SequenceOwnerMask` bit (`LIST`, `ARRAY`, `VECTOR`).
       - Collect its element type `T_m` (first type argument — note `Vector<T, N>` also has element type at index 0!).
       - Collect its owner-preserving remainder type:
         - `List<T>` → `List<T>`
         - `Array<T>` → `Array<T>`
         - `Vector<T, N>` (verified live at `packages/universe/src/collection/vector.telos:13`: `export native class Vector<T, N: Int> is Value`) → when `N` is a known `ConstInt(n)` with `n >= prefix.len()`, remainder has exact type `Vector<T, n - prefix.len()>` (and `n < prefix.len()` is statically `Impossible`); when `N` is symbolic/generic, remainder typing requires Coordinator Decision #4 (`Vector<T, N - k>` vs `Array<T>` fallback).
     - Element type = `store.union(elem_types)`; `*rest` type = `store.union(rest_types)` (`List<Int> | Array<Int>` → `elem: Int`, `rest: List<Int> | Array<Int>`).
     - If `subject` is `Any` or `Dynamic` (or contains `Any`): `admitted_owners = SequenceOwnerMask::ALL`, `elem = Any`, `rest = List<Any> | Array<Any> | Vector<Any>` (or `Any` if `Dynamic` knowledge propagation applies).
     - If `subject` is disjoint from all three (e.g., `String`, `CustomSeq` with `size`/`at(_)`): `admitted_owners = SequenceOwnerMask::ALL` (no duck typing!), coverage marks `Impossible`.

5. **`Map` patterns (`products-sums-and-collections.md` §5.2, fixes B15):**
   - `Map {}` → `MapPatternMode::ExactEmpty`, `entries: []`.
   - `Map { ... }` → `MapPatternMode::AnyMap`, `entries: []`.
   - `Map { k1: p1, ... }` → `MapPatternMode::RequiredSubset`. Normalize each `MapPatternKey` into `ResolvedMapKey` (`Symbol`, `String`, normalized `StaticInt`, `Bool`). Reject duplicate `ResolvedMapKey`s with `pattern.duplicate-key`. Value type from canonical `Map<K, V>` (second type argument, or union across `Map` members of a union subject, or conservative `Any`).

#### 3.4 Recursive Type-Test Patterns on the Single Kernel (`type-tests-and-or-patterns.md` §1)

Refactor `checker/type_test.rs` to expose:

```rust
pub(crate) enum PatternTypeTestOutcome {
    Classified {
        target: CheckedMembershipTarget,
        classification: TypeTestClassification,
    },
    Blocked {
        target: Option<CheckedMembershipTarget>,
        reason: BlockReason,
    },
    Invalid,
}

pub(crate) fn classify_pattern_type_test(
    ctx: &mut CheckingContext<'_>,
    subject_type: Option<TypeId>, // None for Dynamic
    target_syntax: &TypeAnnotation,
    range: SourceRange,
) -> PatternTypeTestOutcome
```

Resolution algorithm for `Pattern::TypeTest { inner, target, range }`:
1. Resolve `target` through `classify_pattern_type_test(ctx, subject_opt, target, range)`:
   - Runtime carrier path targets: generalize `bare_non_static_binding_target` into `runtime_carrier_path_target` (supporting lexical binding or member/field path of static type `TestOf<B>` / `Meta<B>` per `type-tests.md` §4.4; verify with Track 1 whether AST represents paths as `TypeAnnotationExpr::Reference(StaticSymbolRef)` — yes! A `StaticSymbolRef` has `root` + `members`, so resolve `root` as a runtime binding and step field/getter projections on its type to verify `TestOf<B>`, rejecting method calls).
   - Static proper type target `T`: formed via `form_target_annotation`, proved via `prove_membership`, certified via `runtime_evidence`.
   - On `ProvenTrue`: if `inner` is not inside an explicit check that already narrows, emit warning `pattern.type-test-always-true` when `R_i <: T` adds no narrowing (`R_i` already subtype of `T`).
   - On `Blocked(reason)` (including `BudgetExceeded` / `Cancelled`): preserve exact `BlockReason` in `ResolvedTypeTestPattern.classification = Err(reason)` (fixing B10).
2. Compute narrowed subject for `inner`:
   - `ProvenTrue` → keep residual `subject` (`R_i`).
   - `ProvenFalse` → narrow to `target_ty` (or `Never`? Keep `target_ty` so inner bindings still get sensible types for error recovery without cascading noise, while coverage marks the node `Impossible`).
   - `Runtime(RuntimeCarrier { bound, .. })` → `narrow_subject_intersection(ctx, subject, bound)` (`R_i & B`).
   - `Runtime(_)` (static `T`) → `narrow_subject_intersection(ctx, subject, T)` (`R_i & T`).
   - `narrow_subject_intersection(ctx, R_i, T)`: use canonical intersection helper shared with `checker/flow/transfer.rs` (`positive_type_refinement` logic: if `R_i <: T` -> `R_i`; if `T <: R_i` -> `T`; if `R_i` is `Union(Ms)` -> union of `{ narrow(M, T) | !disjoint(M, T) }`; else `store.intersection(&[R_i, T])` so `(rw is Readable) is Writable` yields `Readable & Writable` cleanly!).
3. Recursively resolve `inner` against the narrowed subject with the same `binding_mode` and `binding_policy`!
   - `is T` has `inner = Pattern::Wildcard` → zero bindings, valid in `matches`!
   - `n is T` has `inner = Pattern::Name("n")` → binds `n` at `narrowed_subject` (or errors `matches.binding-not-allowed` in `matches`).
   - `(P is T) is U` has outer `target = U`, `inner = Pattern::TypeTest { inner: P, target: T }` → tests `U` first (narrows to `R_i & U`), then tests `T` (narrows to `R_i & U & T`), then attempts `P` (`MC-TYPE-04`)!
   - `[h is Int, *t] is List<Int>` → tests `List<Int>`, narrows to `List<Int>`, then resolves `[h is Int, *t]` binding `h: Int`, `t: List<Int>` (`MC-TYPE-01`)!
4. `coverage_pattern_for_resolution` lowers `PatternResolution::TypeTest` into:
   - `ProvenTrue` → `coverage_pattern_for_resolution(arena, &tt.inner)`
   - `ProvenFalse` → `CoveragePattern::Impossible`
   - `Runtime(RuntimeCarrier { bound, .. })` → `CoveragePattern::BoundedTypePredicate { bound, inner }` (zero space consumed, reachable iff `R_i & bound != Never`)
   - `Runtime(_)` (static `T`) → `CoveragePattern::TypePredicate { target: T, inner }` (Track 3 intersects `R_i` with `T` and decomposes `inner` within `R_i & T`!).

#### 3.5 Complete OR Patterns (`type-tests-and-or-patterns.md` §2, fixes B2 & B6)

For `Pattern::Or { alternatives, range }` under enclosing residual `R_i`:
1. Maintain running residual `R_cur` (starting from enclosing `R_i` — passed in via `OrResidualContext`, NOT a fresh `CoverageEngine::new(scrutinee)`!).
2. For each syntactic alternative `P_k`:
   - Resolve `P_k` in `BindingMode::Detached` against `R_cur` (producing `res_k` and `local_bindings_k`).
   - Classify `P_k` against `R_cur` (using enclosing prior matrix + `prior_alts[0..k]`):
     - `Redundant` or `Impossible` → emit **Warning** `match.unreachable-arm` on `P_k.range()` (subject to Coordinator diagnostic ruling; never suppress parity check!).
     - `Blocked(reason)` → retain `reason`; treat `usefulness_k = Useful` conservatively (`MATCH-I16`).
   - Record `ResolvedOrAlternative { pattern: res_k, usefulness: usefulness_k }` and `local_bindings_k`.
   - Advance `R_cur` by `P_k` when useful.
3. **Syntactic binding-name parity (ALL alternatives — fixes B2!):**
   - Compare `names(local_bindings_k)` across **every** `k in 0..alternatives.len()` — **never** filter out empty or unreachable alternatives!
   - If any `names(local_bindings_k) != names(local_bindings_0)`: emit `pattern.or-binding-mismatch` at `range` (with labels on the mismatched alternative) and skip committing mismatched bindings (`MC-OR-02`).
4. **Type joining (REACHABLE alternatives only):**
   - Let `reachable_bindings = [local_bindings_k for k where usefulness_k == Useful]`.
   - If `reachable_bindings` is non-empty, join each shared binding `x`'s type across `reachable_bindings` via `join_type_knowledge` (canonical union `T_1 | ... | T_m`). If ALL alternatives are unreachable, fall back to joining across all `local_bindings_k` so error-recovery bindings remain well-typed without panicking.
   - Check duplicate binding against outer `bindings` (`pattern.duplicate-binding`), declare one live `BindingId` per shared name, and remap `BindingId` across ALL `resolved_alternatives`.
5. **Recursive proof intersection (`pattern_common_proof`, fixes B6):**
   - Extend `pattern_common_proof` to handle ALL `PatternResolution` variants:
     - `Variant`: merge each candidate's `proof` with all its field children's `pattern_common_proof`, then intersect across all candidates.
     - `Or`: compute `pattern_common_proof` ONLY over alternatives with `usefulness == Useful`, then intersect `bindings`, `equalities`, `local_equalities`, and `selector_refinement`.
     - `Tuple`, `Product`, `Record`, `Sequence`, `Map`, `TypeTest`: merge (`merge_branch_proofs`) the proofs of all sub-patterns! (So `(LitInt(n), LitBool(b))` carries BOTH GADT equalities!)

#### 3.6 Match Guards (`guards-and-coverage.md` §1)

In `synthesize_match_expr` (`checker/expression.rs`), for arm `i` (`P_i [if G_i] => B_i`):
1. **Residual subject narrowing (fixes B5):** Query `let arm_subject = engine.residual_subject(ctx.store, ...)` (Track 3 API; falls back cleanly to `scrutinee_subject` if open/unrepresentable). Resolve `P_i` against `arm_subject`.
2. **Pattern reachability first (`guards-and-coverage.md` §1.3 #1):**
   - Classify `P_i` against `R_i`:
     - `Redundant` / `Impossible` → emit `match.unreachable-arm` warning; do not consume `R_i`. (Still type-check `G_i` under `P_i`'s bindings for user diagnostics, or check `G_i` and exclude arm from result joins.)
     - `Blocked` → retain `BlockReason`.
3. **Pattern bindings & proofs setup:**
   - Commit `P_i`'s staged bindings as **immutable** (`mutable = false`) in arm scope.
   - Apply `P_i`'s positive refinement on `stable_scrutinee` (if refinable) and install `P_i`'s `BranchProofEnvironment` + `active_case_witness` + `selector_refinement` (Track 3).
4. **Guard checking (if `G_i` present):**
   - Record pre-guard snapshot of outer mutable binding versions (`before_guard_flow = ctx.flow.clone()`).
   - Check `G_i` against `ExpectedType::proper(Bool)`.
     - If `G_i` has completed known type `T` where `check_subtype(T, Bool)` is `Refuted` → emit `match.guard-non-bool`.
     - Run `diagnose_open_runtime_proof_conditions(ctx, G_i)` (`proof.refinement.open_runtime_condition`, `MC-GRD-06`).
   - **Track mutation/yield invalidation (`MC-GRD-05`):**
     - Compare `ctx.flow` (after evaluating `G_i`) against `before_guard_flow`:
     - Any outer mutable binding whose `version` changed or whose flow facts were invalidated by `invalidate_opaque_calls()` (effectful calls or fiber yields inside `G_i`) is recorded in `guard_res.mutated_outer_bindings` / `guard_res.invalidates_opaque_flow`.
     - **CRITICAL (`MC-GRD-05`):** Propagate guard mutation/opaque invalidations into BOTH:
       1. the arm body's entry flow (`body_flow` starts from post-guard `when_true` flow, which already has the invalidations!), AND
       2. `arm_entry_flow` for **all subsequent arms `i+1..n`** (if arm `i` is reachable and `G_i` is not skipped by `P_i` being `Impossible` — specifically, join `before_flow` [path where `P_i` failed and `G_i` didn't run] with `post_guard_when_false` [path where `P_i` matched and `G_i` ran and returned `false`], discarding `P_i`'s bindings! That naturally invalidates any outer mutable variable mutated by `G_i` for all subsequent arms while preserving refinements on untouched variables!).
   - **T1077 Constant Guard Classifier (no SMT):**
     ```rust
     fn classify_guard(ctx: &CheckingContext<'_>, guard: &Expr, typed: &TypedExpression) -> GuardClassification
     ```
     Evaluates recursively over:
     - `Expr::Boolean { value }` → `ProvenTrue` / `ProvenFalse`
     - `Expr::Unary(Not, e)` → invert `ProvenTrue` ↔ `ProvenFalse`, keep `RuntimeDependent`
     - `Expr::Binary(And, l, r)` → `(ProvenFalse, _) | (_, ProvenFalse) => ProvenFalse`; `(ProvenTrue, ProvenTrue) => ProvenTrue`; else `RuntimeDependent`
     - `Expr::Binary(Or, l, r)` → `(ProvenTrue, _) | (_, ProvenTrue) => ProvenTrue`; `(ProvenFalse, ProvenFalse) => ProvenFalse`; else `RuntimeDependent`
     - `Expr::TypeTest(tt)` → read `TypeTestAnalysis::constant_result()` (`ProvenTrue` → `ProvenTrue`, `ProvenFalse` → `ProvenFalse`)
     - `Expr::MatchTest(mt)` → read `MatchTestResolution` (`AlwaysTrue`/`AlwaysFalse` adjusted by `negated`)
     - `Expr::TypeForm(_)` (proof predicate `Conforms`/`Equivalent`/`Subtype`) → if closed and statically decided by `ctx.evaluate_closed_proof_predicate(goal)` → `ProvenTrue` / `ProvenFalse`
     - Any other `Bool` expression → `RuntimeDependent`.
   - **Diagnostics & T1077 residual consumption:**
     - `GuardClassification::ProvenFalse`: warn `match.guard-always-false`; arm is unreachable, excluded from result joins; `R_{i+1} = R_i` (do NOT commit `coverage_pat` to `engine`).
     - `GuardClassification::ProvenTrue`: warn `match.guard-always-true`; arm behaves as unguarded — commit `coverage_pat` to `engine` (`R_{i+1} = R_i \ space(P_i)`).
     - `GuardClassification::RuntimeDependent`: arm is `Useful`; do NOT commit `coverage_pat` to `engine` (`R_{i+1} = R_i`, consumes zero coverage space, `MC-GRD-02`).
   - **Guard-to-body flow & proof refinement (`guards-and-coverage.md` §1.2, `MC-GRD-04`):**
     - Apply `analyze_condition_split_with_typed(ctx, G_i, guard_typed).when_true` as entry flow of `B_i`!
     - Because `analyze_condition_split_with_typed` applies BOTH compound value predicates (`is`, `is not`, `matches`, `not matches`, `understands`, `and`, `or`, `not`) AND `TDR-0106` proof facts (`extract_flow_proof_facts`), `B_i` automatically inherits all compiler-trusted guard refinements, and `check_branch_proof_escape` at match exit enforces `proof.refinement.escape`!

#### 3.7 Composable Flow Refinement (`checker/flow/predicate.rs`, `transfer.rs`, `control.rs`, fixes B8)

Replace the single-predicate bottleneck in `analyze_condition_split_with_typed` with recursive `apply_condition_refinements(ctx, condition, truth) -> FlowState`:

```rust
pub(crate) fn refine_flow_for_condition(
    ctx: &mut CheckingContext<'_>,
    base_flow: &FlowState,
    condition: &Expr,
    truth: bool,
) -> FlowState
```

Exact rules:
- `UnaryOp::Not(inner)` → `refine_flow_for_condition(ctx, base_flow, inner, !truth)`
- `BinaryOp::And(l, r)`:
  - `truth == true`: `f1 = refine_flow_for_condition(ctx, base_flow, l, true)`; `refine_flow_for_condition(ctx, &f1, r, true)` (union of true facts of both, `MC-GRD-04`, `MC-PRED-04`!)
  - `truth == false`: `f_l_false = refine_flow_for_condition(ctx, base_flow, l, false)`; `f_r_false = { let f_l_true = refine_flow_for_condition(ctx, base_flow, l, true); refine_flow_for_condition(ctx, &f_l_true, r, false) }`; join `f_l_false` and `f_r_false` (exact De Morgan join for `not (C1 and C2)`!).
- `BinaryOp::Or(l, r)`:
  - `truth == true`: `f_l_true = refine_flow_for_condition(ctx, base_flow, l, true)`; `f_r_true = { let f_l_false = refine_flow_for_condition(ctx, base_flow, l, false); refine_flow_for_condition(ctx, &f_l_false, r, true) }`; join `f_l_true` and `f_r_true` (value refinements join; positive `TDR-0106` proof facts dropped per D3!).
  - `truth == false`: `f1 = refine_flow_for_condition(ctx, base_flow, l, false)`; `refine_flow_for_condition(ctx, &f1, r, false)` (demoted to prune-only proof facts per `TDR-0106`).
- `Expr::TypeTest(tt)` → existing `trusted_type_test_predicate` (`IsInstance` / `IsNotInstance`; runtime `TestOf<B>` positive only).
- `Expr::MatchTest(mt)` → look up `MatchTestResolution` by `mt.range`:
  - Subject must be a refinable expression (e.g., `Expr::Var` binding `b` not mutated between test and branch).
  - Effective positive = `truth != mt.negated`.
  - If `positive` and `res.positive_refinement == Some(pos_ty)` → apply `FlowPredicate::IsInstance { binding: b, target: pos_ty }.authoritative()`.
  - If `!positive` and `res.negative_refinement == Some(neg_ty)` → apply `FlowPredicate::IsInstance { binding: b, target: neg_ty }.authoritative()` (note: `neg_ty` is ALREADY computed as `CurrentType(b) \ space(P)` by Track 3's complement query, so applying `IsInstance(neg_ty)` narrows `Option<Int>` to exact `Option::Some<Int>` when `opt not matches None` — even though `FlowPredicate::IsNotInstance` alone cannot subtract a single variant from a nominal sum!).
- `Expr::Understands(u)` (subject to Coordinator Decision #2) → apply `FlowPredicate::IsInstance { binding: b, target: understands_surface_ty }.authoritative()` on positive branch.
- Leaf `Expr::TypeForm(_)` (proof predicate) → existing `extract_flow_proof_facts`.
- Leaf canonical equality/comparison → existing `extract_trusted_predicate`.

**Bonus:** Using `positive_refinement` / `negative_refinement` computed by Track 3's pattern-space algebra also fixes **`if let` `else` negative refinement (B7)**! In `Expr::IfLet`:
- `then_branch` applies `positive_refinement` on `stable_scrutinee` + installs `pattern_common_proof(ctx, &pattern_res)` + checks `check_branch_proof_escape`.
- `else_branch` applies `negative_refinement` (`CurrentType(expr) \ space(P)`) on `stable_scrutinee`!
- Both `if let` and `while let` check `engine.finalize_exhaustiveness(...)` after committing `coverage_pat`: if `ExhaustivenessResult::Proven`, emit warning `pattern.irrefutable-if-let`!

#### 3.8 `matches` and `not matches` (`Expr::MatchTest`, `match-predicate.md`)

New `synthesize_match_test_expr(ctx, match_test: &MatchTestExpr) -> TypedExpression` in `checker/expression.rs`:
1. Evaluate `match_test.subject` once (`analyze_expression(ctx, &match_test.subject, &ExpectedType::None)`).
2. Validate completed subject typing (`validate_subject_type`: known `TypeId` or authorized `Dynamic`; unknown without prior causal error emits diagnostic).
3. Construct `CoverageSubject` and `CoverageEngine`.
4. Resolve `match_test.pattern` with `BindingPolicy::ForbidBindings { site_range: match_test.range }` (enforcing strict no-binding contract; zero bindings committed to scope).
5. Classify pattern via `CoverageEngine`:
   - `blocked = blocked_reason_for_resolution(&pattern_res)` or `engine.blocked_reason()`.
   - Run `usefulness = engine.classify_arm(...)`.
   - Commit `coverage_pat` and run `exhaustiveness = engine.finalize_exhaustiveness(...)`.
   - Classify:
     - If any `Blocked(reason)` → emit `match.coverage-blocked`, `classification = MatchTestClassification::Blocked`.
     - Else if `usefulness == Impossible` → `classification = AlwaysFalse`; emit warning `matches.always-false` (if `!negated`) or `matches.always-true` (if `negated`) (`MC-PRED-05`).
     - Else if `exhaustiveness == Proven` → `classification = AlwaysTrue`; emit warning `matches.always-true` (if `!negated`) or `matches.always-false` (if `negated`) (`MC-PRED-05`).
     - Else → `classification = RuntimeDependent`.
6. Compute `positive_refinement = engine.positive_refinement_type(...)` (`Subject & space(P)`) and `negative_refinement = if pattern_contains_runtime_carrier(&pattern_res) { None } else { engine.negative_refinement_type(...) }` (`Subject \ space(P)`).
7. Record `MatchTestResolution` in `ctx.match_test_resolutions`.
8. Return `Bool` `TypedExpression` propagating required dependencies from `subject` (guaranteeing single evaluation even when constant!).

#### 3.9 Unified Declaration-Site (`let`, `let mut`, `const`) & `for` Checking (fixes B9)

Replace the split `resolve_declaration_product` + `validate_declaration_pattern` + `bind_declaration_pattern` in `checker/statement.rs` with ONE unified path `check_declaration_pattern_site`:

1. Fast path for trivial `Pattern::Name` / `Pattern::Wildcard`: keep existing direct binding path (preserving `BindingContract`, `checked_pack_local_aliases`, `checked_case_result_binding`, `ExplanationId` provenance, and uninitialized `let mut x: T`).
2. For all compound patterns (`Tuple`, `Record`, `QualifiedProduct`, `Variant`, `Sequence`, `Or`, `Literal`, `Range`, `TypeTest`, `Map`, `Selector`):
   - **Initializer required:** already enforced at `statement.rs:1172`.
   - **Case A — Explicit `Dynamic` subject (`TypeKnowledge::Dynamic(_)`):**
     - If `binding.kind == BindingKind::Const` → emit `declaration.pattern_refutable` (`Dynamic` is never admitted in `const`, `evaluation-and-sites.md` §4.5 #3).
     - If `binding.kind` is `Let` / `LetMut`: check `is_dynamic_boundary_destructuring_shape(pattern)` (admits recursive `Tuple`, `Record`, `Sequence`, `Wildcard`, `Name` — per `evaluation-and-sites.md` §4.5 #2 & `ADR-0046`, rejecting refutable literals/ranges/variants/type-tests/maps/ORs). Resolve bindings with `Dynamic` knowledge, set `dynamic_checked_boundary = true`, and record `PatternSiteResolution { kind: Declaration, ... }`.
   - **Case B — Statically typed subject (`TypeKnowledge::Known(_)`):**
     - Resolve `pattern` via `resolve_pattern_with_mode(ctx, pattern, &subject, &mut bindings, BindingMode::Detached, BindingPolicy::AllowBindings)`.
     - Check irrefutability via `CoverageEngine`:
       - Commit `coverage_pattern_for_resolution(engine.arena_mut(), &resolution)` as a single arm.
       - Run `engine.finalize_exhaustiveness(...)`.
       - **Irrefutable iff `ExhaustivenessResult::Proven`** (and zero `Blocked`, and zero runtime `TestOf<B>` — note `BoundedTypePredicate` consumes zero space so `finalize_exhaustiveness` automatically rejects `TestOf<B>`!).
       - This automatically admits closed `Tuple`, closed `Record`, closed nominal `Product`, single-variant sums, and proven-total OR patterns (`let (Ok(x) | Error(x)) = res`, `MC-SITE-01`) while rejecting refutable or `Blocked` patterns with `declaration.pattern_refutable`!
     - Declare all bindings in `bindings` with `mutable = binding.kind.is_mutable()`, `phase = binding.kind.phase()`, `initialization = init_state`, remap `BindingId`s in `resolution`, and record `PatternSiteResolution { kind: Declaration, ... }`.
     - **Lift `const` product ban (`statement.rs:1367`):** `const P = e` now flows cleanly through the exact same `PatternSiteResolution` and executes via the static evaluator!
   - **Case C — `Unknown` subject:** If causal invalidity is clean, emit `declaration.pattern_refutable` (cannot prove irrefutability without static type); still bind leaves with `Unknown` knowledge to prevent secondary unresolved-name cascades.
3. **`for` lanes (`checker/statement.rs:350–640`):**
   - Full recursive patterns already flow through `resolve_pattern_for_knowledge` and `PatternSiteKind::ForLane`.
   - Update `MatchPatternImpossible` emission to warning `match.unreachable-arm` (per diagnostic reconciliation) and activate `pattern_common_proof` inside the `for` body scope (checking `check_branch_proof_escape`).

#### 3.10 Static Evaluation Parity (`MATCH-I05`, fixes B11 & B12)

1. **`static_eval/pattern.rs` (`match_pattern_against_value_with_membership`):**
   Extend signature to take optional local-binding lookup (`read_local: &dyn Fn(BindingId) -> Option<StaticValueRef>`) so runtime `TestOf<B>` carriers in static evaluation can read `StaticValueData::TestCarrier(ty)` from `self.locals`!
   Implement every `PatternResolution` variant with fuel charging & cancellation checks:
   - `Literal(lit)`:
     - `Bool(b)` ↔ `StaticValueData::Bool(v)`
     - `Char(c)` ↔ `StaticValueData::Char(v)`
     - `Int(n)` ↔ `StaticValueData::Int(v)` (mathematical `BigInt` equality, never matches `Float`! `MC-LIT-01`, `MC-LIT-02`)
     - `String(s)` ↔ `StaticValueData::String(id)` via `store.get_string(id) == s` (`MC-LIT-03`)
     - `Symbol(s)` ↔ `StaticValueData::Symbol(id)` via `store.get_symbol(id) == s`
     - `Unit` ↔ `StaticValueData::Unit`
   - `Range(range)`:
     - `Int { start, end, inclusive }` ↔ `StaticValueData::Int(v)`: `BigInt` mathematical comparisons (`start <= v` and `v < end` / `v <= end`) (`MC-LIT-04`). Never matches `Float`!
     - `Char { start, end, inclusive }` ↔ `StaticValueData::Char(c)`: Unicode scalar comparisons (`MC-LIT-05`).
   - `Selector(sel)` / `SelectorPattern(pat)`:
     - Decode `StaticValueData::Data(id)` where `owner == UniverseKey::Selector` into canonical `telos_common::selector::Selector` (via `store.decode_selector_value(id)` helper). Test `actual == *sel` or `pat.matches(&actual)`.
   - `TypeTest(tt)`:
     - Evaluate membership FIRST:
       - `Err(reason)` → `Blocked` / `BudgetExceeded`
       - `Ok(ProvenTrue)` → `true`
       - `Ok(ProvenFalse)` → `false`
       - `Ok(Runtime(RuntimeCarrier { binding, .. }))` → look up `read_local(binding)`: if `Some(val)` and `StaticValueData::TestCarrier(target_ty)`, test via `checked_static_membership(..., target_ty, ...)`; else `Symbolic`.
       - `Ok(Runtime(_))` (static `target_ty`) → test via `checked_static_membership(..., target_ty, ...)`.
     - Only if membership succeeds, recurse into `tt.inner` against `value`!
   - `Tuple(tuple_pat)`:
     - Match `StaticValueData::Tuple(tid)` (or `Unit` for empty 0-pos/0-lab closed tuple).
     - Read `pos = store.tuple_positionals(tid)` and `lab = store.tuple_labeled(tid)` (preserving exact labeled order!).
     - Enforce exact length unless matching rest lane (`positional_rest` or `complete_rest` for `pos`; `labeled_rest` or `complete_rest` for `lab`).
     - Match fixed positional entries `0..p` in source order, then positional rest `*pos` by interning fresh `StaticTupleId` (`store.intern_tuple(pos[p..], [])`) and recursing into rest pattern!
     - Match fixed labeled entries `0..l` strictly in order (`store.get_symbol(lab[j].0) == entry.label`! `MC-PROD-05`), then labeled rest `**lab` by interning fresh `StaticTupleId` (`store.intern_tuple([], lab[l..])`) and recursing!
     - If `complete_rest` is `Capture`, intern fresh `StaticTupleId` (`store.intern_tuple(pos[p..], lab[l..])`) and recurse (`MC-PROD-06`)!
     - Charge shallow-copy allocation/fuel budget for materialized rest tuples.
   - `Record(rec_pat)`:
     - Match `StaticValueData::Record(rid)`.
     - **Closed-by-default (`MC-PROD-01`, `MC-PROD-02`):** If `rec_pat.rest.is_none()` and `record_fields.len() != rec_pat.fields.len()`, immediately return `NoMatch`!
     - For each `field_pat`: binary-search `record_fields` using exact `field_pat.key` (NO symbol-to-string fallback!), charge `ceil(log2(n+1))` fuel, recurse into `field_pat.child`.
     - If `rec_pat.rest == Some(RecordRestResolution::Capture { pattern, .. })`: filter `record_fields` excluding matched keys, intern fresh `StaticRecordId`, charge allocation/fuel, recurse into `pattern` (`MC-PROD-03`).
   - `Product(product)`:
     - Apply `context.substitution.try_apply(context.types, product.ty)` when comparing `data_result_type` (fixing B11d for generic `const fn`!).
     - Check `product.membership` if present (for applied generic/union targets).
     - Match `product.fields` by canonical `DataComponentId` (`has_rest` already handled because `product.fields` lists only matched visible coordinates).
   - `Sequence(seq_pat)`:
     - Match `StaticValueData::Sequence(sid)`: verify `seq_data.family()` is permitted by `seq_pat.admitted_owners`.
     - Enforce `items.len() == prefix.len()` if `rest.is_none()`, else `items.len() >= prefix.len()`.
     - Match `prefix` in order.
     - If `rest == Some(SequenceRestResolution::Capture { pattern, .. })`: intern fresh `StaticSequenceId` with the **same `seq_data.family()`** (`Array` → `Array`, `Vector` → `Vector`, preserving owner family per `MATCH-I11` & `MC-COL-01`!) containing `items[prefix.len()..]`, charge fuel/bytes, and recurse into `pattern`!
   - `Map(map_pat)`:
     - Once `StaticValueData::Map` exists (see Coordinator Decision #4), match `ExactEmpty` (`len == 0`), `AnyMap` (any map), `RequiredSubset` (key presence + recursive value match). Until `StaticValueData::Map` lands, return `StaticPatternMatchOutcome::NoMatch` for non-Map values (never falsely matching!) and `Invalid(UnsupportedExpression)` only if a static Map value were somehow introduced.

2. **`static_eval/machine.rs`, `static_callable.rs` & `static_definition.rs`:**
   - **Guards with transactional staging & rollback (`MATCH-I04`, `MC-GRD-01`):**
     - Extend `OperationalMatchArm` (`static_definition.rs:234`):
       ```rust
       pub struct OperationalMatchArm {
           pub pattern: u32,
           pub guard: Option<OperationalNode>,
           pub body: OperationalNode,
       }
       ```
     - In BOTH source-backed `Work::TryMatchArm` (`machine.rs:4745`) and lowered `Work::AfterOperationalMatchScrutinee` (`machine.rs:6629`):
       - On `StaticPatternMatchOutcome::Matched(bindings)`: save prior local slots (`saved_locals`), stage `bindings` into `self.locals`, push `&arm_res.proof` onto `active_branch_proofs`.
       - If arm has a guard: push `Work::AfterMatchGuard { ..., scrutinee, arm_index, saved_locals }` and evaluate guard.
         - Guard yields `Bool(true)` → push `Work::FinishMatchArm(saved_locals)` and evaluate arm body!
         - Guard yields `Bool(false)` → **restore `saved_locals` immediately**, pop `active_branch_proofs`, and advance to `arm_index + 1` against the original `scrutinee`!
         - Guard throws / returns / breaks / continues → restore `saved_locals`, pop `active_branch_proofs`, and propagate abrupt control immediately without trying later arms (`evaluation-and-sites.md` §1.1 #5)!
   - **`Expr::MatchTest` (`OperationalNode::MatchTest`):**
     - Add `OperationalNode::MatchTest { subject: Box<OperationalNode>, pattern: u32, negated: bool }`.
     - Evaluate `subject` once (even on `AlwaysTrue`/`AlwaysFalse`! `MC-PRED-05`), run `match_static_pattern`, push `Bool(matched != negated)`.
   - **Destructuring `let`/`const`, `if let`, `while let`, and `for` mismatch parity:**
     - Add `OperationalNode::BindPattern { pattern: u32, value: Box<OperationalNode> }`, `OperationalNode::IfLet { pattern: u32, value: Box<OperationalNode>, then_branch: Box<OperationalNode>, else_branch: Option<Box<OperationalNode>> }`, and `OperationalNode::WhileLet { pattern: u32, value: Box<OperationalNode>, body: Box<OperationalNode> }`.
     - Lower `Statement::Let` with non-`Name` pattern in `static_callable.rs:646` via `PatternSiteKey::new(PatternSiteKind::Declaration, binding.pattern.range())` -> `OperationalNode::BindPattern` (and in source-backed `machine.rs:4586` via `Work::StorePatternLocal`).
     - In `Work::ForNext` (`machine.rs:5110`), change `StaticPatternMatchOutcome::NoMatch => Err(Stop::invalid(StaticEvalError::UnsupportedExpression))` to `StaticEvalError::StaticRaise { callable }` so `for` pattern mismatch matches runtime error behavior (`MC-SITE-02`)!

---

### 4. Ordered Implementation Tasks & Exact File Touch Map

Grouped into 6 coherent, independently buildable vertical slices (`T1`–`T14`):

#### Slice 1 — Semantic IR, Diagnostics & Type-Test Kernel Foundation
- **`T1` — Semantic IR Upgrade (`match_semantics.rs`, `checker/context.rs`, `checker/analysis.rs`, `checker/provenance.rs`, `checker/static_body.rs`):**
  - Refactor `PatternResolution` with `Literal`, `Range`, `Selector`, `SelectorPattern`, recursive `TypeTest`, `Product.has_rest`/`membership`, `Or` with `ResolvedOrAlternative`, two-lane `Tuple`, `Record` with `FieldKey` + `rest`, `Sequence` with `SequenceOwnerMask` + `rest`, `Map` with `MapPatternMode` + `ResolvedMapKey`.
  - Add `MatchGuardResolution`, `GuardClassification`, `MatchTestResolution`, `MatchTestResolutionIndex`, `PatternSiteResolution.{proof, dynamic_checked_boundary, negative_refinement}`.
  - Update `checker/provenance.rs:222` (`Relocator::pattern` + guard/match-test relocation), `context.rs`, `analysis.rs`, and `static_body.rs`.
  - Provide temporary exhaustive-match stubs/handoff sync with Track 4 (`types/proof.rs`, `db/fingerprint.rs`, `artifact/`, `telos-core`) per Coordinator slice order.
- **`T2` — Diagnostic Code Registry Reconciliation (`diagnostic.rs`):**
  - Add all 22 missing `DiagnosticCode` variants (`PatternFloatLiteralUnsupported`, `PatternInterpolatedString`, `PatternRangeDomainMismatch`, `PatternEmptyRange`, `PatternSingletonRange`, `PatternNominalBindingRest`, `PatternChainedTypeTest`, `PatternNegatedTypeTest`, `PatternTypeUnionParens`, `PatternDuplicateKey`, `PatternAmbiguousVariant`, `PatternAmbiguousSymbolOrSelector`, `PatternTypeTestAlwaysTrue`, `PatternIrrefutableIfLet`, `MatchGuardNonBool`, `MatchGuardAlwaysFalse`, `MatchGuardAlwaysTrue`, `MatchesBindingNotAllowed`, `MatchesChained`, `MatchesNegationOrder`, `MatchesAlwaysTrue`, `MatchesAlwaysFalse`).
  - Apply Coordinator ruling on existing underscore→hyphen codes and `from_stable_code` compatibility aliases.
- **`T3` — Single Membership Kernel Extensions (`checker/type_test.rs`):**
  - Refactor `classify_pattern_type_test` to take `subject_type: Option<TypeId>`, return `PatternTypeTestOutcome` (preserving `BlockReason`), and generalize `bare_non_static_binding_target` to runtime `TestOf<B>` paths.
  - Export `narrow_subject_intersection(ctx, subject, target) -> TypeId` shared between `checker/pattern.rs` and `checker/flow/transfer.rs`.
  - Address `TypeData::Existential` per Coordinator Decision #3.

#### Slice 2 — Complete Recursive Pattern Resolution
- **`T4` — Bare-Identifier Order, Binding-Free Policy, Literals, Ranges & `#name` Disambiguation (`checker/pattern.rs`):**
  - Thread `BindingPolicy` (`AllowBindings` / `ForbidBindings`) through `resolve_pattern_with_mode`.
  - Implement normalized `BigInt` (`StaticInt`), UTF-8 `String`, `Char`, `Bool`, `Symbol`, `Unit`, `Float` rejection, discrete `Int`/`Char` range validation (`empty-range`, `singleton-range`, `range-domain-mismatch`), and `#name` `Symbol` vs `Selector` disambiguation (`pattern.ambiguous-symbol-or-selector`).
- **`T5` — Two-Lane `Tuple`, Closed `Record` + `**rest` (`T0714`), Nominal `Product` (`...` + Viewer Visibility + Generics), `Sequence` Owner-Preserving `*rest`, `Map` (`checker/pattern.rs`, `data_semantics.rs`):**
  - Fix B1 (retain `Record` `rest` + heterogeneous/computed `FieldKey`s + optionality + `T0714` tail `**R`), B3 (owner-preserving `List`/`Array`/`Vector` `*rest` + unions), B4 (nominal `...` discard, `pattern.nominal-binding-rest`, viewer-scoped synthesized-getter visibility replacing `|_| true`, generic type parameters, applied generic membership check), B15 (duplicate keys across Tuple/Record/Map, `Map {}` vs `Map { ... }` vs subset).
- **`T6` — Recursive `P is T` / `is T` / `(P is T) is U` & Complete OR Patterns (`checker/pattern.rs`, `checker/expression.rs`):**
  - Replace `bind_type_test_pattern` with recursive `resolve_type_test_pattern` calling `T3`'s `classify_pattern_type_test` and `narrow_subject_intersection`, emitting `pattern.type-test-always-true`.
  - Fix B2 (`Pattern::Or` syntactic binding parity over ALL alternatives; type joining over REACHABLE alternatives; per-alternative usefulness against enclosing residual `R_i`).
  - Fix B6 (recursive `pattern_common_proof` across ALL pattern constructors and reachable-only OR alternatives).
  - Update `coverage_pattern_for_resolution` and `blocked_reason_for_resolution` for all new variants (binding to Track 3's new `CoveragePattern`).

#### Slice 3 — Composable Flow Refinement & `matches` / `not matches`
- **`T7` — Composable Flow Refinement Engine (`checker/flow/predicate.rs`, `checker/flow/transfer.rs`, `checker/control.rs`, `checker/expression.rs`):**
  - Fix B8: implement recursive `refine_flow_for_condition` handling `and`, `or`, `not`, `is`, `is not`, `matches`, `not matches`, `TDR-0106` proof predicates, and (per Coordinator Decision #2) `understands`.
  - Wire `analyze_condition_split_with_typed` to use `refine_flow_for_condition`.
- **`T8` — `Expr::MatchTest` (`matches` / `not matches`) & Legacy `RelationOp::Matches` Retirement (`checker/expression.rs`):**
  - Implement `synthesize_match_test_expr` with `BindingPolicy::ForbidBindings`, constant classification (`matches.always-true` / `matches.always-false`), single-evaluation dependency propagation, positive/negative flow refinement publication, and `MatchTestResolution` recording.
  - Delete legacy `RelationOp::Matches` arm at `checker/expression.rs:9997`.

#### Slice 4 — Match Guards, Residual Narrowing & Pattern Sites
- **`T9` — Match Guards & Residual Arm Narrowing (`checker/expression.rs`):**
  - Fix B5: pass Track 3's residual subject `R_i` into `resolve_pattern_for_knowledge` on each arm.
  - Implement full arm-guard pipeline: immutable staged bindings, `match.guard-non-bool`, `classify_guard` (`ProvenTrue`/`ProvenFalse`/`RuntimeDependent`), T1077 coverage commitment, guard-to-body flow & `TDR-0106` proof propagation, `proof.refinement.open_runtime_condition`, `proof.refinement.escape`, and mutation/yield invalidation into both arm body and subsequent arms (`MC-GRD-05`).
  - Wire Track 3's `SelectorArmRefinement` (`Site::Sel == #sel`, `S::Pick<P>`) into arm proof scope.
- **`T10` — `if let`, `while let`, `for` & Unified `let`/`const` Declaration Sites (`checker/expression.rs`, `checker/statement.rs`, `checker/pattern.rs`):**
  - Fix B7: add `if let` `else` negative refinement, `BranchProofEnvironment` activation + escape checking in `if let` / `while let` / `for`, and `pattern.irrefutable-if-let` warning.
  - Fix B9: retire `resolve_declaration_product`, `validate_declaration_pattern`, and `bind_declaration_pattern`; install unified `check_declaration_pattern_site` backed by `CoverageEngine` single-arm totality + explicit `Dynamic` checked-boundary destructuring (`let` only) + `const P = e` support.

#### Slice 5 — Static Evaluation Parity (`MATCH-I05`)
- **`T11` — Static Pattern Matching Engine Parity (`static_eval/pattern.rs`, `static_value/store.rs`):**
  - Fix B11: implement `Literal`, `Range` (`BigInt`/`Char`), `Selector`/`SelectorPattern` (via `store.decode_selector_value`), recursive `TypeTest` (with `StaticValueData::TestCarrier` lookup), two-lane `Tuple` with rest tuple materialization, closed-by-default `Record` with exact `FieldKey` + `**rest` materialization, owner-preserving `Sequence` `*rest` materialization, generic-substituted `Product`, and `Map` (per Coordinator Decision #4), all with fuel/allocation/cancellation checks.
- **`T12` — Static Guards, `MatchTest`, `IfLet`, `WhileLet`, Destructuring `Let`/`Const` & `For` Parity (`static_eval/machine.rs`, `static_callable.rs`, `static_definition.rs`):**
  - Fix B12: add `OperationalMatchArm.guard`, `OperationalNode::{MatchTest, BindPattern, IfLet, WhileLet}`, transactional local-slot save/restore on guard failure and abrupt control in both source-backed and lowered evaluators, `for` `NoMatch` → `StaticRaise`, and `collect_pattern_bindings` update.

#### Slice 6 — Semantic & Static-Eval Conformance Tests
- **`T13` — Semantic Test Suite Expansion (`telos-semantic/tests/semantic/`):**
  - Add discriminating tests covering all owned `MC-*` rows across `adts/matching/`, `capabilities/patterns.rs`, `capabilities/type_tests.rs`, `capabilities/flow_branches.rs`, `integration/proof_refinement.rs`, and `integration/static_callable_execution.rs`.
- **`T14` — Cross-Track Integration & Regression Lock:**
  - Verify end-to-end semantic + static-eval agreement with Track 1 AST, Track 3 coverage/selectors, and Track 4 frozen proofs/artifacts.

#### Exact File Touch Map

| Action | File | Tasks |
|---|---|---|
| `MODIFY` | `telos-semantic/src/match_semantics.rs` | T1 |
| `MODIFY` | `telos-semantic/src/diagnostic.rs` | T2 |
| `MODIFY` | `telos-semantic/src/checker/type_test.rs` | T3 |
| `MODIFY` | `telos-semantic/src/data_semantics.rs` | T5 |
| `MODIFY` | `telos-semantic/src/checker/pattern.rs` | T4, T5, T6, T10 |
| `MODIFY` | `telos-semantic/src/checker/flow/predicate.rs` | T7 |
| `MODIFY` | `telos-semantic/src/checker/flow/transfer.rs` | T3, T7 |
| `MODIFY` | `telos-semantic/src/checker/control.rs` | T7, T9 |
| `MODIFY` | `telos-semantic/src/checker/expression.rs` | T6, T7, T8, T9, T10 |
| `MODIFY` | `telos-semantic/src/checker/statement.rs` | T10 |
| `MODIFY` | `telos-semantic/src/checker/context.rs` | T1, T5, T8 |
| `MODIFY` | `telos-semantic/src/checker/analysis.rs` | T1, T8 |
| `MODIFY` | `telos-semantic/src/checker/provenance.rs` | T1, T8 |
| `MODIFY` | `telos-semantic/src/checker/static_body.rs` | T1, T8 |
| `MODIFY` | `telos-semantic/src/static_value/store.rs` | T11 |
| `MODIFY` | `telos-semantic/src/static_eval/pattern.rs` | T11 |
| `MODIFY` | `telos-semantic/src/static_definition.rs` | T12 |
| `MODIFY` | `telos-semantic/src/static_callable.rs` | T12 |
| `MODIFY` | `telos-semantic/src/static_eval/machine.rs` | T12 |
| `NEW` | `telos-semantic/tests/semantic/adts/matching/guards_and_predicates.rs` | T13 |
| `MODIFY` | `telos-semantic/tests/semantic/adts/matching/{mod,patterns,flow,diagnostics,bindings}.rs` | T13 |
| `MODIFY` | `telos-semantic/tests/semantic/capabilities/{patterns,type_tests}.rs` | T13 |
| `MODIFY` | `telos-semantic/tests/semantic/integration/{proof_refinement,static_callable_execution}.rs` | T13 |

---

### 5. Cross-Boundary Interface Contracts

#### Provides To Other Tracks

| Target Track | Provided Interface / Product | Exact Contract & Guarantees |
|---|---|---|
| **Track 1 (Surface / AST / Selector Algebra)** | Diagnostic codes & binding-free syntax expectations | Track 2 consumes Track 1's AST neutrally (zero capitalization heuristics); Track 2 owns semantic disambiguation of `Name(...)` (nominal product vs variant), bare `Name` (nullary variant vs binding), `#name` (`Symbol` vs getter `Selector`), and `matches` no-binding validation. |
| **Track 3 (Coverage / Selectors-Interception / Witnesses)** | Resolved `PatternResolution`, `coverage_pattern_for_resolution`, `GuardClassification`, `MatchArmResolution.selector_refinement` slot | Track 2 guarantees every `PatternResolution` node carries canonical IDs (`VariantId`, `DataComponentId`, `FieldKey`, `StaticInt`, `Selector`, `SelectorPattern`, `CheckedMembershipTarget`), preserves `Blocked(BlockReason)` without collapsing it, and respects T1077 guard commitment (only commits unguarded or `ProvenTrue`-guarded arms to `CoverageEngine`). |
| **Track 4 (Lowering / VM / Artifacts / Incremental / Opt)** | Frozen `MatchResolutionIndex`, `PatternSiteResolutionIndex`, `MatchTestResolutionIndex`, `MatchGuardResolution`, updated `OperationalNode` / `OperationalMatchArm` | Every pattern node in `MatchResolution`, `PatternSiteResolution`, and `MatchTestResolution` is fully resolved (`MATCH-I01`), carries certified `TypeTestClassification` / `CheckedMembershipTarget` (`MATCH-I12`), retains `Record` `rest`, `Tuple` two-lane rests, `Sequence` `SequenceOwnerMask`, `Map` `MapPatternMode`, `Product.has_rest` + `membership`, `dynamic_checked_boundary`, and `MatchGuardResolution`. Lowering never re-resolves from syntax or class names. |

#### Expects From Other Tracks

| Source Track | Expected Interface / Product | Exact Contract Required by Track 2 |
|---|---|---|
| **Track 1 (Surface / AST / Selector Algebra)** | Updated `telos-ast` `Pattern`, `MatchArm`, `Expr::MatchTest`, `telos-common::selector` wildcard-base `SelectorPattern` | (1) `Pattern::Literal` (Bool, Char, Int with sign+digits+radix, plain String, Float [or parse error], Unit), `Pattern::Range` (half-open/closed/open bounds), `Pattern::SelectorOrSymbol` (distinguishing `#name` ambiguous spelling from unambiguous selector/pattern), recursive `Pattern::TypeTest { inner: Box<Pattern>, target: TypeAnnotation, ... }` (`is T` desugared or explicit `Wildcard` inner), two-lane `Pattern::Tuple` with positional/labeled/complete rest + `is_pun: bool` on `(_: a)`, `Pattern::Record` with `RecordKeySyntax` + `is_shorthand: bool` + `RecordRestSyntax` (`Discard` vs `Capture`), `Pattern::Sequence` with `Discard` vs `Capture`, `Pattern::Map` with `has_rest: bool` + `Bool`/signed-`Int` keys, `Pattern::QualifiedProduct` with `...` discard & `*`/`**`/`***` preserved so Track 2 can emit `pattern.nominal-binding-rest`. (2) `MatchArm { pattern, guard: Option<Expr>, branch, range }`. (3) `Expr::MatchTest { subject, pattern, negated, range }` + retirement of `RelationOp::Matches`. |
| **Track 3 (Coverage / Selectors-Interception / Witnesses)** | Extended `CoverageEngine` & `CoveragePattern` + selector refinement query | (1) `CoveragePattern` variants for `Bool`, `Int(StaticInt)`, `String`, `Symbol`, `Unit`, `IntRange`, `CharRange`, `Selector`, `SelectorPattern`, `TypePredicate { target, inner }`, `BoundedTypePredicate { bound, inner }`, `Tuple` (two-lane + rests), `Record` (closed + optional keys + rest), `Sequence` (length + rest), `Map(MapPatternMode)`. (2) `CoverageEngine::residual_subject(&self, store, ...)` returning narrowed `CoverageSubject` for arm `i` (fixes B5). (3) `CoverageEngine::positive_refinement_type(...)` (`Subject & space(P)`) and `CoverageEngine::negative_refinement_type(...)` (`Subject \ space(P)`, returning `None` if unrepresentable/`Blocked`) for `matches`/`not matches` and `if let` `else`. (4) `resolve_selector_arm_refinement(ctx, subject, pattern) -> Option<SelectorArmRefinement>` producing `Site::Sel == #sel` / `S::Pick<P>` proof facts + `ROOT-PROXY-LOCAL` exclusion. |
| **Track 4 (Lowering / VM / Artifacts / Incremental / Opt)** | Proof freezing, fingerprinting, `.telosc` serialization & lowering consumption | (1) Extend `types/proof.rs` (`freeze_callable_proofs`) to freeze new `PatternResolution` variants + `MatchTestResolutionIndex` + `MatchGuardResolution`. (2) Extend `db/fingerprint.rs`, `artifact/roots.rs`, `artifact/export/proof.rs`, `artifact/import/proof.rs` (including `OperationalMatchArm.guard` and new `OperationalNode` variants). (3) Consume `MatchTestResolutionIndex`, `MatchGuardResolution`, and updated `PatternResolution` in `telos-core/src/modules/semantic_lowering.rs`. |

---

## Part III — Diagnostics, Conformance & Verification Plan

### 1. Diagnostic Code Reconciliation Table (Live `diagnostic.rs` vs `spec/diagnostics-and-conformance.md` §1)

**CRITICAL:** Every existing matching code in live `telos-semantic/src/diagnostic.rs` diverges in spelling (and several diverge in severity!) from `spec/diagnostics-and-conformance.md` §1. Coordinator ruling required (Decision #1).

| Spec Code (`diagnostics-and-conformance.md` §1) | Spec Severity | Live `DiagnosticCode` & `as_str()` (`diagnostic.rs`) | Live Severity | Discrepancy & Action |
|---|---|---|---|---|
| `pattern.float-literal-unsupported` | Error | *(missing)* | — | **ADD** `PatternFloatLiteralUnsupported` |
| `pattern.interpolated-string` | Error | *(missing)* | — | **ADD** `PatternInterpolatedString` |
| `pattern.range-domain-mismatch` | Error | *(missing)* | — | **ADD** `PatternRangeDomainMismatch` |
| `pattern.empty-range` | Error | *(missing)* | — | **ADD** `PatternEmptyRange` |
| `pattern.singleton-range` | Warning | *(missing)* | — | **ADD** `PatternSingletonRange` |
| `pattern.nominal-binding-rest` | Error | *(missing)* | — | **ADD** `PatternNominalBindingRest` |
| `pattern.chained-type-test` | Error | *(missing)* | — | **ADD** `PatternChainedTypeTest` (Track 1/2) |
| `pattern.negated-type-test` | Error | *(missing)* | — | **ADD** `PatternNegatedTypeTest` (Track 1/2) |
| `pattern.type-union-parens` | Error | *(missing)* | — | **ADD** `PatternTypeUnionParens` (Track 1/2) |
| `pattern.or-binding-mismatch` | Error | `MatchPatternOrBindingMismatch` (`"match.pattern.or_binding_mismatch"`) | Error | **SPELLING DRIFT** (`match.pattern.*` + `_` vs `pattern.*` + `-`) |
| `pattern.duplicate-binding` | Error | `MatchPatternDuplicateBinding` (`"match.pattern.duplicate_binding"`) | Error | **SPELLING DRIFT** (`match.pattern.*` + `_` vs `pattern.*` + `-`) |
| `pattern.duplicate-key` | Error | *(missing)* | — | **ADD** `PatternDuplicateKey` |
| `pattern.ambiguous-variant` | Error | Uses `MatchPatternUnresolved` (`"match.pattern_unresolved"`) | Error | **ADD** `PatternAmbiguousVariant` (split from `MatchPatternUnresolved` at `pattern.rs:1164, 1384`) |
| `pattern.ambiguous-symbol-or-selector` | Error | *(missing)* | — | **ADD** `PatternAmbiguousSymbolOrSelector` |
| `pattern.type-test-always-true` | Warning | *(missing; expr has `TypeTestAlwaysTrue` `"type-test.always-true"`)* | — | **ADD** `PatternTypeTestAlwaysTrue` |
| `pattern.irrefutable-if-let` | Warning | *(missing)* | — | **ADD** `PatternIrrefutableIfLet` |
| `declaration.pattern_refutable` | Error | `DeclarationPatternRefutable` (`"declaration.pattern_refutable"`) | Error | **EXACT MATCH** |
| `match.guard-non-bool` | Error | *(missing)* | — | **ADD** `MatchGuardNonBool` |
| `match.guard-always-false` | Warning | *(missing)* | — | **ADD** `MatchGuardAlwaysFalse` |
| `match.guard-always-true` | Warning | *(missing)* | — | **ADD** `MatchGuardAlwaysTrue` |
| `match.non-exhaustive` | Error | `MatchNonExhaustive` (`"match.non_exhaustive"`) | Error | **SPELLING DRIFT** (`_` vs `-`) |
| `match.unreachable-arm` | **Warning** | `MatchArmRedundant` (`"match.arm_redundant"`), `MatchPatternOrRedundant` (`"match.pattern.or_redundant"`), `MatchPatternImpossible` (`"match.pattern.impossible"`) | **Error** (all 3!) | **MAJOR SPELLING + SEVERITY + MERGE DRIFT** — 3 live Error codes vs 1 spec Warning code! |
| `match.coverage-blocked` | Error | `MatchAnalysisBlocked` (`"match.analysis.blocked"`) | Error | **SPELLING DRIFT** |
| `matches.binding-not-allowed` | Error | *(missing)* | — | **ADD** `MatchesBindingNotAllowed` |
| `matches.chained` | Error | *(missing)* | — | **ADD** `MatchesChained` (Track 1/2) |
| `matches.negation-order` | Error | *(missing)* | — | **ADD** `MatchesNegationOrder` (Track 1/2) |
| `matches.always-true` | Warning | *(missing)* | — | **ADD** `MatchesAlwaysTrue` |
| `matches.always-false` | Warning | *(missing)* | — | **ADD** `MatchesAlwaysFalse` |
| `proof.refinement.escape` | Error | `ProofRefinementEscape` (`"proof.refinement.escape"`) | Error | **EXACT MATCH** |
| `proof.refinement.open_runtime_condition` | Error | `ProofRefinementOpenRuntimeCondition` (`"proof.refinement.open_runtime_condition"`) | Error | **EXACT MATCH** |
| *(extra live codes not in spec table)* | — | `MatchPatternUnresolved`, `MatchPatternArityMismatch`, `MatchPatternFieldMismatch`, `MatchPatternContradictory` | Error | Keep for invalid/unresolved variant & product syntax errors (`adts/matching/diagnostics.rs` asserts all 4); note prose in `type-tests-and-or-patterns.md` §1.2 says `type-test.invalid-target` while live is `type-test.invalid-target-kind` (`diagnostic.rs:444`). |

---

### 2. Conformance & Invariant Traceability Matrix

| Conformance Row / Invariant | Owning Task(s) | Semantic / Static-Eval Test Target |
|---|---|---|
| `MC-LIT-01`, `MC-LIT-02`, `MC-LIT-03`, `MC-LIT-07`, `MATCH-I06` | T4, T11, T13 | `adts::matching::patterns`, `static_eval::pattern::tests` |
| `MC-LIT-04`, `MC-LIT-05`, `MC-LIT-06` | T4, T11, T13 (+ Track 3 coverage) | `adts::matching::exhaustiveness`, `adts::matching::diagnostics`, `static_eval::pattern::tests` |
| `MC-PROD-01`, `MC-PROD-02`, `MC-PROD-03`, `MATCH-I07`, `MATCH-I08` | T1, T5, T11, T13 (+ Track 3) | `adts::matching::patterns`, `capabilities::patterns`, `static_eval::pattern::tests` |
| `MC-PROD-05`, `MC-PROD-06` | T1, T5, T11, T13 | `adts::matching::patterns`, `static_eval::pattern::tests` |
| `MC-PROD-07`, `MATCH-I09` | T5, T11, T13 | `adts::matching::patterns`, `adts::matching::diagnostics`, `capabilities::patterns` |
| `MC-PROD-08`, `MC-PROD-09`, `MATCH-I04`, `MATCH-I10` | T6, T11, T12, T13 | `adts::matching::gadt_refinement`, `adts::matching::bindings`, `integration::static_callable_execution` |
| `MC-TYPE-01`–`05`, `MATCH-I12` | T3, T6, T11, T13 | `capabilities::type_tests`, `adts::matching::patterns`, `static_eval::pattern::tests` |
| `MC-OR-01`, `MC-OR-02`, `MATCH-I14` | T6, T11, T13 | `adts::matching::bindings`, `adts::matching::diagnostics`, `adts::matching::gadt_refinement` |
| `MC-GRD-01`–`06`, `MATCH-I15` | T7, T9, T12, T13 | `adts::matching::guards_and_predicates`, `integration::proof_refinement`, `integration::static_callable_execution` |
| `MC-SEL-05`, `MC-SEL-06` | T4, T11, T13 (+ Track 3) | `adts::matching::resolution`, `adts::matching::diagnostics` |
| `MC-PRED-01`–`05`, `MATCH-I19` | T4, T7, T8, T12, T13 | `adts::matching::guards_and_predicates`, `adts::matching::flow`, `integration::static_callable_execution` |
| `MC-COL-01`, `MC-COL-02`, `MC-COL-03`, `MATCH-I11` | T5, T11, T13 | `adts::matching::patterns`, `capabilities::patterns`, `static_eval::pattern::tests` |
| `MC-SITE-01`, `MC-SITE-02`, `MATCH-I20` | T10, T12, T13 | `capabilities::patterns`, `adts::matching::flow`, `integration::static_callable_execution` |
| `MATCH-I01`, `MATCH-I02`, `MATCH-I03`, `MATCH-I05`, `MATCH-I16` | T1–T14 | All suites above + `static_eval::pattern::tests` |

---

### 3. Verification Commands (`BUILD` / `STABILIZE` / `CERTIFY`)

All module filters below were verified against live `telos-semantic/tests/semantic/` and `telos-semantic/src/`.

#### BUILD Mode (Sparse, Discriminating — Per Slice)
- Slice 1 (`T1–T3`):
  ```sh
  RUSTFLAGS='' cargo check -p telos-semantic
  RUSTFLAGS='' cargo test -p telos-semantic --lib checker::type_test::tests
  ```
- Slice 2 (`T4–T6`):
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::patterns
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::bindings
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::diagnostics
  ```
- Slice 3 (`T7–T8`):
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::flow
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::type_tests
  ```
- Slice 4 (`T9–T10`):
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::guards_and_predicates
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::patterns
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::proof_refinement
  ```
- Slice 5 (`T11–T12`):
  ```sh
  RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::pattern::tests
  RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_callable_execution
  ```
- **DO NOT RUN during BUILD:** Do not run `cargo test --workspace`, `cargo clippy --workspace`, `telos-core` full suites, or `telos-semantic --test semantic` unfiltered after each mechanical edit.

#### STABILIZE Mode (Slice Gate Completion)
```sh
RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::patterns
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::type_tests
RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::flow_branches
RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::proof_refinement
RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_callable_execution
RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_definition_bodies
RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::pattern::tests
```

#### CERTIFY Mode (Checkpoint / Cross-Track Integration Gate Only)
```sh
cargo fmt --all -- --check
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test -p telos-semantic
RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy -p telos-semantic --all-targets -- -D warnings
```

---

### 4. Open Decisions & Escalations for Coordinator

1. **Diagnostic Code Spelling, Severity & Artifact Compatibility (`diagnostic.rs` vs `spec/diagnostics-and-conformance.md` §1):**
   - Live code uses `match.non_exhaustive`, `match.arm_redundant` (Error), `match.pattern.or_redundant` (Error), `match.pattern.impossible` (Error), `match.pattern.duplicate_binding`, `match.pattern.or_binding_mismatch`, `match.analysis.blocked`.
   - Spec requires `match.non-exhaustive`, `match.unreachable-arm` (**Warning**, unifying redundant arm, redundant OR alternative, and impossible arm), `pattern.duplicate-binding`, `pattern.or-binding-mismatch`, `match.coverage-blocked`.
   - **Decision requested:** Should we (a) switch `DiagnosticCode::as_str()` to the exact hyphenated spec strings and downgrade unreachable/redundant arms to `DiagnosticSeverity::Warning` (while keeping `from_stable_code` accept-aliases for old `.telosc` strings AND updating existing tests in `adts/matching/{diagnostics,exhaustiveness}.rs` that assert the old Error codes), OR (b) keep legacy `Error` variants distinct alongside the new strings? *(Recommendation: **(a)** — adopt exact spec strings and Warning severity cleanly, retain `from_stable_code` read aliases for legacy artifact compatibility, and update the ~15 assertions in `adts/matching/`.)*
2. **`understands` Operator (`RelationOp::Understands`) Dependency for `MC-GRD-04`:**
   - Live `checker/expression.rs:9997` leaves `RelationOp::Understands` completely unimplemented (`UnknownReason::UncheckedExpression`), and `checker/flow/predicate.rs` has zero `Understands` flow-predicate support. Yet `MC-GRD-04` (`target understands write(_)`) explicitly tests guard flow refinement through `understands`.
   - **Decision requested:** Is implementing compiler-owned `Expr::Understands` (AST + checker + `Understands<Sel>` flow refinement + lowering) in scope for this program (coordinated across Tracks 1, 2, 4), or should `MC-GRD-04`'s `understands` clause be gated behind a dedicated prerequisite slice while the `is`/`matches`/`and` guard refinement part lands immediately?
3. **Existential Trait Types (`any Display`, `TypeData::Existential`) in `P is T` (`checker/type_test.rs:687, 756`):**
   - `spec/type-tests-and-or-patterns.md` §1.2 explicitly lists `any Display` as an admitted static proper type target for `P is T`, but live `checker/type_test.rs` rejects `TypeData::Existential` in `type_is_ground` (`:756`) and `runtime_evidence` (`:687`) with `RuntimeUnavailable::Other`.
   - **Decision requested:** Should Track 2 + Track 4 add certified runtime conformance-table testing (`TypeTestRuntimeEvidence::Reified` / `ExistentialConformance`) for ground `TypeData::Existential`, or treat `any Trait` runtime tests as a follow-up gate outside v1 lowering?
4. **Static Evaluation Value-Domain & `Vector<T, N: Int>` Gaps (`MATCH-I05`, `MATCH-I11`):**
   - `StaticValueData` (`static_value/store.rs:618`) has **no `Map` variant** (`Expr::MapLiteral` is rejected as `"a collection literal"` in `static_callable.rs:1824`), and `StaticSequenceFamily` (`:430`) has only `Array` and `Vector` (no `List`).
   - Live `packages/universe/src/collection/vector.telos:13` declares `export native class Vector<T, N: Int> is Value` (2 generic parameters, with static extent `N: Int`), whereas `spec/products-sums-and-collections.md` §5.1 writes `Vector<T>` → `Vector<T>` for `*rest`.
   - **Decision requested:** Confirm (a) whether `StaticValueData::Map` should be added in Track 2/4 or `Map` stays runtime-only (`NoMatch` on non-Map static values), (b) whether `List` stays runtime-only (static sequences are strictly `Array`/`Vector`), and (c) exact `*rest` typing on `Vector<T, N>`: exact `Vector<T, n - k>` when `N = ConstInt(n)` and what type applies when `N` is a symbolic generic parameter (`N: Int`).
5. **Nominal `data` Component Visibility Metadata (`DATA-DECOMP-PROJECTED`):**
   - `DataComponentSyntax` (`telos-ast/src/ast.rs:1244`) and `DataComponentSemantic` (`data_semantics.rs:22`) currently have no per-component visibility modifier (only `_name` slot-only exclusion).
   - **Decision requested:** Confirm that wiring `NominalProductProjection::form`'s `is_visible` closure to query the synthesized getter's visibility on `info.owner` (defaulting to inaccessible if no accessible synthesized getter exists) satisfies `DATA-DECOMP-PROJECTED` without requiring a `DataComponentSemantic` schema change right now.
6. **Blast-Radius Coordination Order with Track 4 (`PatternResolution` & `OperationalMatchArm` Evolution):**
   - Modifying `PatternResolution` and `MatchArmResolution` immediately touches `types/proof.rs`, `db/fingerprint.rs`, `artifact/{roots,export/proof,import/proof}.rs`, and `telos-core/src/modules/semantic_lowering.rs`.
   - **Decision requested:** Lock the Track 2 → Track 4 handoff sequence (whether Slice 1 lands together with Track 4's `proof.rs`/`fingerprint.rs`/artifact/lowering stubs in a single compiling PR, or via staged additive variants).
