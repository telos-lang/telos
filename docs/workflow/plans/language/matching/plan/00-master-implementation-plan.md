# Master Phased Implementation Plan — Telos Pattern Matching Completion (`MATCH001`)

- **Program ID:** `MATCH001` (linked to open ticket [T0231](../../../../tasks/open/lang.pattern-matching-closure.md))
- **Status:** Planning complete; ready for review and phased execution (no code or `docs/spec/` edits performed in this pass)
- **Worktree Baseline Audited:** `/Users/altunhasanli/telos-lang/.worktrees/consolidation-candidate`
- **Authoritative Working Specification:** [docs/workflow/plans/language/matching/spec/README.md](../spec/README.md) (`syntax-and-grammar.md`, `evaluation-and-sites.md`, `literals-and-ranges.md`, `products-sums-and-collections.md`, `type-tests-and-or-patterns.md`, `guards-and-coverage.md`, `selectors-and-interception.md`, `match-predicate.md`, `diagnostics-and-conformance.md`)
- **Durable Checkpoint Ledger:** [CHECKPOINT.md](../CHECKPOINT.md)

---

## 1. Planning Artifact Map & How to Use This Suite

This master plan sequences, reconciles, and governs four track-specific exploration reports and patch-grade implementation plans. **When any detail in Tracks 1–4 conflicts with §3 (Coordinator Rulings & Cross-Track Errata), this Master Plan takes precedence.**

| Track | Artifact | Owned Crates & Subsystems | Primary Role |
|---|---|---|---|
| **Master (Coordinator)** | [00-master-implementation-plan.md](00-master-implementation-plan.md) | Cross-crate architecture, phase ordering (`C0`–`C8`), rulings, errata, traceability | Execution authority, conflict resolution, and checkpoint gatekeeper |
| **Track 1** | [01-surface-ast-and-selector-algebra.md](01-surface-ast-and-selector-algebra.md) | `telos-common/src/selector.rs`, `telos-ast/src/{lexer,error,ast,parser,selector,structural_hash}.rs` | Surface syntax, AST, `CallableTypeNoUnion`, `Expr::MatchTest`, `SelectorPattern` algebra |
| **Track 2** | [02-semantic-resolution-flow-and-sites.md](02-semantic-resolution-flow-and-sites.md) | `telos-semantic/src/{match_semantics,data_semantics,diagnostic}.rs`, `checker/{pattern,type_test,expression,statement,control,flow/*,gadt_proof,proof_predicate,provenance,static_body}.rs`, `static_eval/*`, `static_callable.rs` | Canonical semantic IR, `TT-ONE-MEMBERSHIP-KERNEL`, OR/guards/flow/`matches`, unified sites, static eval parity |
| **Track 3** | [03-coverage-selectors-and-tooling.md](03-coverage-selectors-and-tooling.md) | `telos-semantic/src/checker/coverage/*`, `checker/selector_interception.rs`, `tooling/{patterns,witness_format}.rs`, `telos-lsp/src/{code_actions,completion,diagnostics}.rs` | Three-state coverage lattice, `BigInt`/Unicode intervals, bounded Record splitting, `CallSite<S>`/`ROOT-PROXY-LOCAL`, authority-filtered witnesses & LSP |
| **Track 4** | [04-lowering-runtime-artifacts-and-opt.md](04-lowering-runtime-artifacts-and-opt.md) | `telos-core/src/{modules/semantic_lowering,compiler/lib/*,bytecode,vm/*,heap/selector_pattern,artifact/*}.rs`, `telos-compiler-artifact/src/{executable/*,semantic/*,container,header}.rs`, `telos-semantic/src/{types/proof,artifact/*,db/fingerprint,phase_evidence}.rs` | Executable lowering, 14 pure VM opcodes (`ABI V22`/`V50`), `.telosc` `V79`/`V7` persistence, incremental DB, GC roots, `product_opt` soundness |

---

## 2. Verified Live-Codebase Baseline (Consolidated Audit)

All four tracks verified the live checkout directly and superseded stale December 2026 notes in `matching-old/STATUS.md`.

### 2.1 Verified Live Schema, ABI & Runtime Versions

| Surface | Verified Live Value | Exact Source Anchor |
|---|---|---|
| `SEMANTIC_WORLD_SCHEMA_CURRENT` | **`V78`** (`78`) | `telos-compiler-artifact/src/semantic/world.rs:6885-6886` |
| `EXECUTABLE_SCHEMA` (latest) | **`V49`** (`49`) | `telos-compiler-artifact/src/executable/mod.rs:124` |
| `PORTABLE_BYTECODE_ABI` (latest) | **`V21`** (`21`, 170 opcodes `tags 1..=170`) | `telos-compiler-artifact/src/executable/mod.rs:167`, `instruction.rs:582-607` |
| `QUERY_FINGERPRINT_ABI_CURRENT` | **`V6`** (`6`) | `telos-compiler-artifact/src/header.rs:35` |
| `SEMANTIC_ARTIFACT_ABI_CURRENT` | **`V5`** (`5`) | `telos-compiler-artifact/src/header.rs:45` |
| `TYPE_GRAPH_SCHEMA_CURRENT` | `V13` (`13`) | `telos-compiler-artifact/src/semantic/type_store.rs:34` |
| `TYPE_METADATA_SCHEMA_VERSION` | `29` | `telos-type-meta/src/header.rs:42` |
| `Pack` Retirement (`TDR-0111`) | `Object::Pack` deleted (V69); **zero** `Pattern::Pack` remnants across AST, semantic, coverage, lowering, or runtime | `telos-ast/src/ast.rs`, `telos-core/src/product/view.rs:289-294` |

### 2.2 Critical Live Bugs & Hazards Discovered Across Tracks

These live defects must be repaired by the program (not merely layered over):

1. **CRITICAL wire-tag collision (`telos-compiler-artifact/src/executable/semantic.rs:545-580`):** `PortableSurfaceRestDomainV1::read` peeks byte `2` to detect `Declared` vs `LegacyPattern(SelectorPatternV1)` (whose first byte is `SelectorBaseV1`: `0 = Named`, `1 = Subscript`). Assigning tag `2` to wildcard `Any` would silently corrupt decoding. Resolved by Ruling `R2`.
2. **CRITICAL VM bug in `TryGetTupleLabel` (`telos-core/src/vm/dispatch.rs:6339-6349`):** Passes labeled-lane-relative `slot_idx` directly into `tuple.load_slot_checked(slot_idx)` (root positional offset `0`) instead of `tuple.get_labeled_value(slot_idx)`, reading wrong slots on mixed tuples like `(10, a: 20)` and `TupleSlice`s. Fixed in `C0`.
3. **Lexer missing `\u{HEX}` in strings & quoted symbols (`telos-ast/src/lexer.rs:1030-1068, 1145-1190, 1340-1370`):** Blocks `MC-LIT-03` (`"\u{61}"` == `"a"`). Fixed in `C0`.
4. **Pervasive zero-dispatch violations in `patterns.rs` (`MATCH-I06`, `MATCH-I12`):** `patterns.rs` sends `.class`, `.size`, `.at(_)`, `.get(_)`, `.isSome`, `.unwrapOr(_)`, `==`, `>=`, `<`, `+`, `List()`, `.append(_)`. Replaced in `C1`/`C3` by 14 compiler-owned opcodes (`tags 171..=184`).
5. **Active LSP privacy leak (`telos-lsp/src/completion.rs:460-474`):** `Owner::` completion emits raw `variant_id.selector` and `info.constructor.parameters`, leaking private variants and slot-only fields (`DATA-DIAG-NO-LEAK` violation). Fixed in `C8`.
6. **Dropped Record `rest`, open-by-default Record & `Map {}` bugs:** `checker/pattern.rs:377-395` discards Record `rest`; `patterns.rs:442, 452` omits exact Record field count and `Map {}` emptiness checks; `parser.rs:5055` misclassifies `Map` `#"quoted"` keys as `String`; `parser.rs:5015, 5190` loses `{ name }` shorthand and `(_: name)` pun bits.
7. **OR parity bypass & isolated OR coverage (`checker/pattern.rs:210, 250-256`):** Filtering out empty-binding alternatives lets `Some(x) | None` bypass `pattern.or-binding-mismatch`; creating an empty `CoverageEngine` hides cross-arm OR redundancy; `pattern_common_proof` (`expression.rs:12000-12046`) drops nested GADT proofs and intersects unreachable OR branches.
8. **Sequence `List`-only mismatch & `Vector<T, N: Int>` 2-param signature:** `domain.rs:344` checks `origin_decl.name == "List"`, `checker/pattern.rs:160-170` types `*rest` as `List<T>` on `Array`/`Vector`, `patterns.rs:424` tests `class === List` only, and `packages/universe/src/collection/vector.telos:13` declares `Vector<T, N: Int>` (2 params with static extent `N: Int`). Resolved by Ruling `R6`.
9. **Coverage witness truncation, stack depth & `Blocked` bypass (`usefulness.rs:24, 486-520, 703, 1572, 1632`):** Single-witness return drops multi-column witnesses; `useful_internal` lacks `max_type_depth` cap and domain memoization; trailing `_` overrides prior `Blocked` to `Proven`; `List { prefix: [], rest: Some(r) }` mismatches non-wildcard `r`.
10. **Non-recursive `And`/`Or` flow & unchecked `RelationOp::Understands` (`flow/predicate.rs:527-573`, `expression.rs:9997`):** `extract_trusted_predicate` returns one predicate and never recurses into `And`/`Or` (breaking `MC-GRD-04` and compound `matches` flow); `RelationOp::Understands` is an unchecked stub.
11. **`CallableTypeNoUnion` leak in `parse_paren_type` (`parser.rs:2833, 2989`), `#...` / `#name=...` collisions (`parser.rs:13380, 13506`), and `telos-common::selector` algebra bugs (`selector.rs:217, 865, 1106, 1169`):** Fixed in `C0`.
12. **Virtual-variant optimization & `for`-lane AST checks (`product_opt.rs:1064`, `match_expr.rs:319`, `loops.rs:107`):** `product_opt` misses `arm.guard`, `TypeTest`, and nested bindings; `emit_virtual_variant_pattern` grows locals inside OR branches; `loops.rs:107` checks raw `Pattern::Name` instead of resolved `ExecutablePattern::Binding`.
13. **Nominal product visibility bypass, `...` rejection & split `let`/`const` lane (`checker/pattern.rs:666-676`, `statement.rs:895-963, 1361-1411`, `semantic_lowering.rs:10469`):** Passes `|_| true` instead of synthesized-getter visibility, blocks `...`, blocks generic functions, rejects `const` nominal products and `let (Ok(x) | Error(x)) = res`, and `patterns.rs:861` falls back to string-spelling `"Some"`/`"None"` AST destructuring.
14. **Diagnostic code & severity drift (`diagnostic.rs:510-521`, `parser.rs:4754, 4759`, `telos-lsp/src/diagnostics.rs:22-30`):** Live uses underscores and 3 Error codes instead of spec hyphens and 1 Warning (`match.unreachable-arm`); LSP omits `SyntaxError::code()`. Resolved by Ruling `R3`.

### 2.3 Reuse vs Refactor vs Delete Summary

- **REUSE directly:** `VM::semantic_same` (`exactness.rs`), `TypeTestClasses`/`Reified`/`Surface`/`Runtime` (`typing/membership.rs`, `checker/type_test.rs`), `TupleSliceObject` + `retained_tuple_descriptor_type` (`reify.rs:59-130`), `RecordView::get_by_value` + `finish_record`, `VM::decode_selector_value`, `ConstantRecipeV1::{Unit, EmptyRecord, Boolean, Integer, Character, Symbol, String, BigInteger, SelectorPattern}`, `NominalProductProjection` (`data_semantics.rs`), `PlainEnumResidual` (`usefulness.rs:56-130`), `open_variant_case` + `gadt_proof.rs`, `types/row.rs::pick_surface_fragment`, `checker/control.rs::{ConditionTruth, analyze_condition_split_with_typed, check_branch_proof_escape}`.
- **REFACTOR in place:** `telos-common::selector::{SelectorPattern, SelectorDomain}`, `telos-ast` `Pattern` / `MatchArm` / `parser.rs` / `lexer.rs`, `match_semantics.rs`, `checker/{pattern,type_test,expression,statement,flow/*,coverage/*}.rs`, `static_eval/{pattern,machine}.rs`, `semantic_lowering.rs`, `compiler/lib/{patterns,match_expr,loops,product_opt}.rs`, `tooling/patterns.rs`, `telos-lsp/src/{code_actions,completion,diagnostics}.rs`, `telos-compiler-artifact` (`V79` / `V50` / `ABI V22`).
- **DELETE / RETIRE:** `RelationOp::Matches`, `pipe_starts_type_pattern_alternative` (`parser.rs:2792`), `Token::DotDotDot => "..."` standalone symbol (`parser.rs:13506`), `#name=...` syntax (`parser.rs:13380`, `selector.rs:893`), split `validate_declaration_pattern` / `bind_declaration_pattern` / `resolve_declaration_product` (`statement.rs`, `pattern.rs`), isolated `Pattern::Or` `CoverageEngine` (`pattern.rs:210`), `RESERVED_ROOT_SELECTORS` local duplicate in `telos-core` (`semantic_lowering.rs:2467`), hardcoded `"  _ => todo()\n"` quick fix (`code_actions.rs:124`), and ALL legacy AST destructuring & user-dispatch helpers in `telos-core/src/compiler/lib/patterns.rs` (`compile_pattern_bind_from_slot`, `emit_class_test`, `emit_size_test`, `emit_option_test`, `emit_lookup_temp*`, `emit_element_read`, `emit_list_rest_temp*`, `emit_record_rest_temp`).

---

## 3. Coordinator Rulings & Cross-Track Errata (Authoritative Overrides)

All 16 cross-track tensions, conflicts, and escalations raised by Tracks 1–4 are resolved below. Every ruling is **FIXED** for implementation.

| ID | Issue & Origin | Authoritative Ruling | Required Erratum / Addendum to Track Plans |
|---|---|---|---|
| **R1** | `SelectorBasePattern` enum mismatch (Track 1 vs Track 3) | Adopt **Track 1's** `SelectorBasePattern { Named(String), Subscript, Any }` paired with `SelectorKindPattern { Any, AnyNamed, NamedAccessors, AnySubscript, Exact(SelectorKind) }`. Zero redundant states (`(Any, AnyNamed)` = `#_...`, `(Any, Any)` = `#...`). Keep `SelectorBase` unchanged on exact `Selector`. Also place `RESERVED_ROOT_SELECTOR_ENCODINGS` & `is_reserved_any_root_selector(&Selector)` in `telos-common/src/selector.rs`. | **Track 3 erratum:** Replace `SelectorBasePattern { Exact \| AnyNamed \| Any }` in `03` with Track 1's `Named \| Subscript \| Any`, using `as_exact_selector()`, `universal_kind_mask()`, `covers_all_selectors()`, `witness_for_kind_bit()`. **Track 1 addendum:** Add `RESERVED_ROOT_SELECTOR_ENCODINGS` + `is_reserved_any_root_selector` in `T1`. |
| **R2** | `PortableSurfaceRestDomainV1` wire-tag `2` collision (Track 1 #1 vs Track 4) | Keep `SelectorBaseV1` (`0 = Named`, `1 = Subscript`) unchanged for exact `Selector`. Introduce `SelectorBasePatternV1` with **`0 => Named`, `1 => Subscript`, `3 => Any`** (explicitly reserving tag `2` forever for `PortableSurfaceRestDomainV1::Declared` byte compatibility, with unit test rejecting tag `2` in `SelectorBasePatternV1::read`). Gate tag `3 => Any` and `SelectorKindPatternV1::Any` (tag `4`) behind `EXECUTABLE_SCHEMA_V50` and `SEMANTIC_WORLD_SCHEMA_V79`. | **Track 4 erratum:** Update `04` §2.6.2 & `T3`/`T4` so `SelectorBasePatternV1::Any` encodes as tag **`3`** (never `2`). |
| **R3** | Diagnostic code spelling & severity drift (Tracks 1–4) | Adopt the **exact 30 code strings and severities** in `spec/diagnostics-and-conformance.md` §1 in `C0`: rename `as_str()` on `MatchNonExhaustive` (`"match.non-exhaustive"`), `MatchAnalysisBlocked` (`"match.coverage-blocked"`), `MatchPatternDuplicateBinding` (`"pattern.duplicate-binding"`), `MatchPatternOrBindingMismatch` (`"pattern.or-binding-mismatch"`); unify `MatchArmRedundant` + `MatchPatternOrRedundant` + `MatchPatternImpossible` into `MatchUnreachableArm` (`"match.unreachable-arm"`, **Warning**); keep `declaration.pattern_refutable`, `proof.refinement.escape`, `proof.refinement.open_runtime_condition` unchanged; keep `from_stable_code` read aliases for pre-V79 `.telosc` compatibility; update ~15–20 legacy assertions in `adts/matching/` and `diagnostic_transport.rs`; wire `error.code()` into `telos-lsp/src/diagnostics.rs:22-30`. | **Tracks 1–4 locked:** Single cutover in `C0`; keep live `type-test.invalid-target-kind` (`diagnostic.rs:444`) for runtime target-kind errors (note wording sync on spec promotion). |
| **R4** | Spec tension: `a matches P is Bool` vs `x matches P is T` (Track 1 #2) | `x matches P is T` parses as `MatchTest(x, TypeTest(P, T))` (required by `syntax-and-grammar.md` §2, `match-predicate.md` §3, `MC-TYPE-01`). `a is T matches P`, `a matches P matches Q`, `a < b matches P`, `a matches P == true` emit `matches.chained`; `x matches P is T is U` emits `pattern.chained-type-test`. | **Spec promotion erratum:** Amend `a matches P is Bool` → `a is T matches P` in `syntax-and-grammar.md` §1.2 and `match-predicate.md` §2 when promoting to `docs/spec/lang/matching/`. |
| **R5** | Canonical Track 1 → Track 2 AST naming & `pattern.type-union-parens` semantic split | Lock Track 1's exact AST names (`Pattern::{Bool,Char,Int,String,Symbol,Selector,Range,List,Tuple,Record,Map,TypeTest,Variant,QualifiedProduct,Or,Name,Wildcard}`, `RecordPatternEntry.shorthand`, `TupleLabeledPatternEntry.punned`, `VariantPatternArgument.punned`, `Pattern::Map.rest_range`, `MatchArm.guard: Option<MatchGuard>`, `Expr::MatchTest(Box<MatchTestExpr>)`). | **Track 2 addendum (`T4`/`T6`):** In `Pattern::Or` resolution, when an alternative following a `TypeTest` is a bare `Pattern::Name` that does NOT resolve to a contextual nullary variant and DOES resolve to a type in scope, emit `pattern.type-union-parens` and suppress cascading `pattern.or-binding-mismatch`/`matches.binding-not-allowed`. |
| **R6** | `Vector<T, N: Int>` 2-param signature, coverage & `*rest` typing (Track 2 #4c + Track 4 E3) | On `Vector<T, ConstInt(n)>` with prefix length `k`: exact `[p_0..p_{k-1}]` matches iff `n == k` (else `Impossible`); rest `[p_0..p_{k-1}, *rest]` requires `n >= k` (else `Impossible`) and types `*rest` as **`Vector<T, ConstInt(n - k)>`**. On symbolic `Vector<T, N>`: `k == 0` yields `Vector<T, N>`; `k > 0` checks whether `StaticArgument` supports symbolic extent or fails closed with `Blocked(BlockReason::Symbolic)` (never degrades to `Array<T>` or wrong `Vector<T, N>`). Coverage knows exact length `n` for `ConstInt(n)`. Runtime `SliceSequenceRest` re-derives `Vector<T, N - start>` in `runtime_typing_context.overlay` (`Heap::retained_runtime_types`). | **Track 2 & Track 3 addendum:** Implement exact `ConstInt(n)` length specialization in `C3`. **Spec promotion erratum:** Document `Vector<T, N>` → `Vector<T, N - k>` in `products-sums-and-collections.md` §5.1. |
| **R7** | `Array` `*rest` mutability on frozen source (Track 4 E5) | `SliceSequenceRest` on `Object::Array` always allocates a fresh owned `ArrayObject::from_vec(tail)` (`frozen: false`), matching ordinary `Array` value construction and preventing aliasing of `const`-frozen backing storage. | **Track 4 confirmed (`T2`).** |
| **R8** | `Map` static `Int` key vs `Float` key (Track 4 E1) & static `Map`/`List` domain (Track 2 #4a–b) | (a) `TryGetMapStaticKey` (and static `Map` matching if ever added) uses **pure-Rust `SameValueZero`** for numeric keys (matching `Map.get(k)` with zero user `hash`/`==` dispatch, per `SPEC_PLAN.md` §4.8); scalar literal/range patterns (`1`, `1..10`) strictly reject `Float` via `semantic_same` / mathematical `Int` equality (`MC-LIT-01`). (b) `Map` and `List` stay runtime-only in `StaticValueData` (no `StaticValueData::Map` added in `MATCH001`; `static_eval/pattern.rs` returns `NoMatch` for `PatternResolution::Map` on any non-Map static value, satisfying `MATCH-I05` over all static-admissible values). | **Track 2 & Track 4 locked.** |
| **R9** | Unified `GuardClassification` + pure-subject effect soundness in guards (Coordinator audit of Tracks 2, 3, 4) | Unify on ONE enum `GuardClassification { ProvenTrue, ProvenFalse, RuntimeDependent }` in `match_semantics.rs` (`Option<GuardClassification>` replaces Track 3's `GuardCoverageEffect` and Track 4's `ExecutableGuardDisposition`), and include `pub proof: BranchProofEnvironment<R, K>` on `MatchGuardResolution`. **CRITICAL EFFECT RULE:** `classify_guard` classifies `Expr::TypeTest` / `Expr::MatchTest` as `ProvenTrue`/`ProvenFalse` **only when the test subject is effect-free** (e.g. `Expr::Var`, literals, pure field paths); an effectful guard like `sideEffect() matches _` stays `RuntimeDependent` in the guard (while still warning `matches.always-true` on the `MatchTest`), AND runtime `match_expr.rs` executes every non-trivial `ProvenTrue` guard expression (only eliding literal `if true`) so side effects never vanish. | **Track 2, 3, 4 erratum:** Apply exact unified `GuardClassification`, `MatchGuardResolution.proof`, and pure-subject guard classification rule in `C1` & `C7`. |
| **R10** | `MatchTestResolution` wire placement & constant-bool bridge (Track 4 E2 vs Track 2) | Store `MatchTestResolutionIndex` (`AnalysisMap<ExpressionId, MatchTestResolution>`) in a dedicated V79 trailing table `match_test_resolutions: Vec<CallableMatchTestResolutionV1>` on `CallableAnalysisRecordV1/V2` (Option A). Expose `MatchTestResolution::observed_constant_bool(&self) -> Option<bool>` (incorporating `negated`) for Track 4 projection into `MatchTestLoweringSpec.constant_result`. | **Track 2 & Track 4 locked (`C1` & `C6`).** |
| **R11** | `understands` operator prerequisite for `MC-GRD-04` (Track 2 #2) | Include compiler-owned `understands` (`x understands sel` / `Understands<Sel>` flow refinement + zero-dispatch runtime check) as an explicit sub-slice **`C7.P2`** right after core guards (`C7.P1`), so `MC-GRD-04` passes 100% end-to-end without weakening the conformance test or blocking `C7.P1`. (`VERIFY-FIRST`: confirm exact `understands` RHS syntax in `docs/spec/lang/dispatch/surfaces.md` & `telos-ast/src/parser.rs` before editing `C7.P2`.) | **Tracks 1, 2, 4 addendum (`C7.P2`).** |
| **R12** | Existential trait types (`any Display`, `TypeData::Existential`) in `P is T` (Track 2 #3) | Static `ProvenTrue`/`ProvenFalse` on `any Trait` works immediately via `prove_membership`/`prove_disjoint`. For runtime-dependent `x is any Trait`, include a bounded **`VERIFY-FIRST` sub-slice `C4.P2`** inspecting `telos-core/src/typing/conformance_environment.rs`: wire ground `TypeData::Existential` into `type_test.rs` + `membership.rs` if runtime conformance tables support it; otherwise fail closed with `RuntimeUnavailable` (`Unsupported` error — never `false`) and log as follow-up (does not block `MC-TYPE-01..05`). | **Track 2 & Track 4 addendum (`C4.P2`).** |
| **R13** | Runtime `TestOf<B>` path carriers (`P is mod.shapeTest`) (Track 4 E6 + Track 2 B10) | Generalize `CheckedMembershipTarget` & `TypeTestRuntimeEvidence::RuntimeCarrier` in `checker/type_test.rs` to represent both bare lexical bindings and field/module paths (`ExecutableCarrierTarget::Binding \| Path`), shared uniformly by `Expr::TypeTest` and `PatternResolution::TypeTest`. | **Track 2 & Track 4 locked (`C4`).** |
| **R14** | Prior-arm `Blocked` + trailing `_` wildcard (`MATCH-I16`, Track 3 #4) | Remove the `!has_wildcard` bypass at `usefulness.rs:513-520`. Any arm with `Blocked` forces `ExhaustivenessResult::Blocked(reason)` (`match.coverage-blocked`, never `Proven` and never `match.non-exhaustive`), even with a trailing `_`. Update `patterns.rs:73` test expectation accordingly. | **Track 3 locked (`C1`).** |
| **R15** | `Bool` unification, `Selector` domain precedence, nominal component visibility & `SelectorPattern#base` (Track 3 #5, Track 2 #5, Track 1 #3) | (a) Unify `Bool(true/false)` with `Bool::True/False` under one 2-value `Bool` coverage domain. (b) Give `SelectorDomain` strict precedence over `intrinsic data Selector` `DataInfo` decomposition. (c) Wire `NominalProductProjection::form`'s `is_visible` predicate to `!comp.local_name.starts_with('_')` AND viewer accessibility of the synthesized getter on `info.owner` (no `DataComponentSemantic` schema change). (d) Preserve `SelectorPattern#base -> Symbol` in Universe: return `#...` for universal `(Any, Any)` and `#_` for all named-wildcard patterns (`#_*`). | **Tracks 1, 2, 3, 4 locked.** |
| **R16** | Phased DAG inversion, compile-green bridge, `packages/telos-parser` & batched schema budget (Track 1 #4–#5, Track 2 #6, Track 3 #3, Track 4 §2.6) | (a) **Acyclic phase order:** Place **Selectors (`C5`) → `matches` (`C6`) → Guards (`C7`)** so `matches` supports 100% of patterns (including selectors) immediately and Guards immediately inherit `is`, `matches`, `not matches`, `TDR-0106`, and `understands` with zero circular dependencies! (b) **Compile-green boundaries:** Every checkpoint ends with `cargo check --workspace --all-targets` green. (c) **`packages/telos-parser`:** Update `verification/normalize-reference.rs:44` and `tests/differential_test.telos:179` in `C0`; defer full self-hosted `MatchTest` grammar mirroring to a follow-up ticket. (d) **Schema bump budget:** Exactly **1** `SEMANTIC_WORLD_SCHEMA` (`V78 -> V79` + `QUERY_FINGERPRINT_ABI_V6 -> V7`) and **1** `EXECUTABLE_SCHEMA`/`PORTABLE_BYTECODE_ABI` (`V49 -> V50` / `V21 -> V22`), both cut in `C1`, with `artifacts/universe.telosc` regenerated **at most once** at `C8` `CERTIFY`! | **All tracks locked.** |

---

## 4. Program Architecture & Acyclic Dependency Graph

```mermaid
flowchart TD
    C0["C0: Surface AST, Selector Algebra,\nDiagnostics & Compile-Green Bridge"]
    C1["C1: Canonical IR Lock, Stack-Safe Coverage\n& Batched Schema/ISA Cut (V79 / V50 / ABI22)"]
    C2["C2: Literals, Discrete Ranges\n& Complete OR Patterns"]
    C3["C3: Products, Sums, Tuple/Record\n& Collections + Unified Sites"]
    C4["C4: General Type-Test Patterns\n(P is T, is T, TestOf<B>)"]
    C5["C5: Selectors & Interception Routing\n(Site::Sel, S::Pick, ROOT-PROXY-LOCAL)"]
    C6["C6: Compiler-Owned matches / not matches\n& if let / while let Flow Closure"]
    C7["C7: Match Guards, Composable Flow\n& understands Refinement (T1077)"]
    C8["C8: Witness/LSP Tooling, MC-ART-01,\nPhase-4 Opt, Universe & CERTIFY"]

    C0 --> C1
    C1 --> C2
    C2 --> C3
    C3 --> C4
    C4 --> C5
    C5 --> C6
    C6 --> C7
    C7 --> C8
```

### Why This Sequence Works (Zero Rework, Parity Per Checkpoint)

1. **`C0` isolates breaking syntax/AST/diagnostic churn:** Updating `Pattern`, `MatchArm`, `RelationOp`, `SelectorPattern.base`, and diagnostic codes once up front lets `C1`–`C8` proceed with clean Rust exhaustiveness checking across the entire workspace.
2. **`C1` builds the V79/V50/ABI22 and coverage rails ONCE:** Because all 14 pure VM opcodes, the `V79`/`V50` wire codecs, proof freezing, fingerprinting, and the stack-safe coverage core land in `C1`, every vertical feature checkpoint `C2`–`C7` immediately gets **semantic + coverage + static-eval + runtime + `.telosc` persistence parity** in its own `STABILIZE` gate (never deferring static eval or `.telosc` round-tripping to the end!).
3. **`C5` (Selectors) → `C6` (`matches`) → `C7` (Guards) eliminates circular dependencies:** `C6` immediately tests `x matches P` across every single pattern form (including selector patterns like `invocation.selector matches #_=(_) | #[...]=(_)`), and `C7` immediately has `is`, `matches`, `not matches`, `TDR-0106`, and `understands` working inside guard expressions.
4. **Zero premature `artifacts/universe.telosc` churn:** Existing `V78`/`V49`/`ABI21` Universe artifacts remain 100% readable throughout `C0`–`C7`. `artifacts/universe.telosc` is regenerated at most once in `C8` `CERTIFY`.

---

## 5. Phased Checkpoint Execution Sequence (`MATCH001.C0`–`C8`)

Each checkpoint below specifies its **numbered plans (`P1..Pn`)**, **exact cross-references to Track 1–4 tasks**, **implementer instructions**, **file touch summary**, **acceptance invariants & `MC-*` rows**, and **`BUILD` / `STABILIZE` / `CERTIFY` verification gates**.

---

### Checkpoint `MATCH001.C0` — Foundation: Surface AST, Selector Algebra, Diagnostics & Compile-Green Bridge

**Objective:** Establish the complete normative syntax, `telos-common::selector` wildcard algebra, `ROOT-PROXY-LOCAL` shared table, unified 30-code diagnostic catalog, live `TryGetTupleLabel` bugfix, and compile-green workspace bridge.

- **Numbered Plans:**
  - **`MATCH001.C0.P1` — `telos-common` Wildcard Selector Algebra & `ROOT-PROXY-LOCAL` Table**
    - *Follow:* [01 §2.1 & T1–T2](01-surface-ast-and-selector-algebra.md) + [03 §2.2 B.1 & T10](03-coverage-selectors-and-tooling.md) (applying **R1**).
    - *Details:* Introduce `SelectorBasePattern { Named, Subscript, Any }`, `SelectorKindPattern::Any`, `everything()`, `wildcard_named()`, `as_exact_selector()`, `is_subset_of()`, `universal_kind_mask()`, `covers_all_selectors()`, `witness_for_kind_bit()`; fix `intersection()` (`NamedAccessors` + crossing `Unrepresentable`), `try_decode_pattern()` (all 23 forms + `looks_like_named_base`), and `SelectorDomain::intersects()`. Move `RESERVED_ROOT_SELECTOR_ENCODINGS` & `is_reserved_any_root_selector` from `telos-core/src/modules/semantic_lowering.rs:2467` into `telos-common/src/selector.rs`.
  - **`MATCH001.C0.P2` — `telos-ast` Lexer, Errors, Complete Pattern/Guard/`MatchTest` AST & Parser**
    - *Follow:* [01 §2.2–§2.3 & T3–T9](01-surface-ast-and-selector-algebra.md) (applying **R4**, **R5**).
    - *Details:* Fix `\u{HEX}` in string/quoted-symbol lexing (`T3`); add 8 `SyntaxErrorKind` spec codes (`T4`); update `Pattern`, `MatchArm.guard`, `Expr::MatchTest`, `SelectorPatternSyntax`, `StructuralHash`, and delete `RelationOp::Matches` (`T5`); replace `pipe_starts_type_pattern_alternative` with `CallableTypeNoUnion` (`allow_union_return` threaded into `parse_paren_type_impl`), upgrade `#...`/`#name=`/`#[...]=`/wildcard-base `#_*` selector parsing (`T6`); parse literals, discrete ranges, two-lane `Tuple`, `Record` `...`/`**rest`/`shorthand`, `List` `...`/`*rest`, `Map` `{}`/`{...}`/fixed `QuotedSymbol`/`Bool`/negative `Int`, `Option<Int>::Some(x)`, guards (`T7`); parse non-chaining `matches`/`not matches` and control-header `{`/`then` disambiguation (`T8`); update/expand `telos-ast` tests (`T9`).
  - **`MATCH001.C0.P3` — Diagnostic Catalog Reconciliation, `TryGetTupleLabel` Bugfix & Compile-Green Workspace Bridge**
    - *Follow:* [02 Part III §1 & T2](02-semantic-resolution-flow-and-sites.md), [01 §1.3 & T10](01-surface-ast-and-selector-algebra.md), [04 T1](04-lowering-runtime-artifacts-and-opt.md) (applying **R3**, **R15d**, **R16c**).
    - *Details:* Add all 22 missing `DiagnosticCode` variants in `telos-semantic/src/diagnostic.rs`, migrate the 5 underscored/3-error codes to exact spec codes + Warning `match.unreachable-arm` with `from_stable_code` legacy aliases, and update legacy test assertions. Fix `TryGetTupleLabel` (`vm/dispatch.rs:6339-6349`) to call `tuple.get_labeled_value(slot_idx)`. Extend `RuntimeSelectorPattern` (`heap/selector_pattern.rs`) & `SelectorPattern#base` (`primitive/selector_pattern.rs:216`, `#...` / `#_`). Add compile-green bridge arms across the ~41 affected AST/selector consumers (using `as_exact_selector()` in `row.rs:842` & `projection.rs:311`), remove `RelationOp::Matches` in `checker/expression.rs:9997` & `compiler/lib/expr.rs:4230`, migrate `relations_sameness_matches_understands.telos:34`, `symbol_selector.rs:25`, `packages/telos-parser/verification/normalize-reference.rs:44`, and `differential_test.telos:179`.
- **Invariants / `MC-*` Covered (Syntax/Algebra Layer):** `MATCH-I08`, `MATCH-I13`, `MATCH-I18` (algebra), `MATCH-I19` (syntax), `MATCH-I20` (syntax); `MC-LIT-03` (lexer), `MC-LIT-06` (syntax), `MC-TYPE-02`, `MC-TYPE-03`, `MC-TYPE-04`, `MC-SEL-04` (algebra), `MC-SEL-06` (syntax), `MC-PRED-03`, `MC-COL-02` (syntax).
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-common --lib selector && RUSTFLAGS='' cargo test -p telos-common --test family_selector_patterns && RUSTFLAGS='' cargo test -p telos-ast --lib && RUSTFLAGS='' cargo test -p telos-ast --test integration match_syntax`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-common && RUSTFLAGS='' cargo test -p telos-ast && RUSTFLAGS='' cargo check --workspace --all-targets && RUSTFLAGS='' cargo test -p telos-core --test core collections::symbol_selector && RUSTFLAGS='' cargo test -p telos-core --test language-corpus relations_sameness_matches_understands`
  - `DO NOT RUN` during `BUILD`: workspace tests, clippy, or Universe rebuild.

---

### Checkpoint `MATCH001.C1` — Canonical IR Lock, Stack-Safe Coverage Core & Batched Schema/ISA Cut (`V79` / `V50` / `ABI V22`)

**Objective:** Lock all canonical semantic, coverage, witness, and lowering IRs, refactor the coverage engine for stack/budget safety and multi-column witnesses, add the 14 pure VM pattern opcodes, and execute the program's **single** Semantic World (`V79` / Fingerprint `V7`) and Executable (`V50` / `ABI V22`) schema cuts.

- **Numbered Plans:**
  - **`MATCH001.C1.P1` — Canonical Semantic & Witness IR Lock (`match_semantics.rs` & Consumers)**
    - *Follow:* [02 §2.1–§2.2 & T1](02-semantic-resolution-flow-and-sites.md) + [03 §2.3 C.1](03-coverage-selectors-and-tooling.md) (applying **R9**, **R10**).
    - *Details:* Upgrade `PatternResolution`, `MatchArmResolution` (with unified `GuardClassification` + `MatchGuardResolution.proof` + `selector_refinement`), `MatchTestResolutionIndex`, `PatternSiteResolution.{proof, dynamic_checked_boundary, negative_refinement}`, `BranchProofEnvironment::selector_refinements`, `CoverageWitness`, and `PatternSpaceSummary`. Update `context.rs`, `analysis.rs`, `provenance.rs`, `static_body.rs`.
  - **`MATCH001.C1.P2` — Stack-Safe Coverage Core, Multi-Witness Reconstruction & Live-Matrix ORs**
    - *Follow:* [03 §2.1 & S1 (T1–T3)](03-coverage-selectors-and-tooling.md) (applying **R14**).
    - *Details:* Pack `useful_internal`'s 13 params into `&mut CoverageEvalCtx`; change `UsefulnessSearch::Useful` to `Vec<CoverageWitness>` fixing `construct_case_witness` multi-column truncation; cap recursion at `max_type_depth` (`BlockReason::BudgetExceeded`); add query-local domain-decomposition memoization (preserving `PlainEnumResidual`); fix `finalize_exhaustiveness` multi-witness collection (up to `MAX_COVERAGE_WITNESSES = 8`) and remove the `!has_wildcard` `Blocked` bypass (**R14**); retire the isolated `Pattern::Or` `CoverageEngine` (`checker/pattern.rs:210`) in favor of `CoverageEngine::check_arm_or_alternatives`.
  - **`MATCH001.C1.P3` — 14 Pure Pattern VM Opcodes (`tags 171..=184`) & Executable Schema `V50` / `ABI V22`**
    - *Follow:* [04 §2.3 & T2–T3](04-lowering-runtime-artifacts-and-opt.md) (applying **R2**, **R6**, **R7**, **R8**).
    - *Details:* Implement opcodes `171..=184` (`MatchIntRange`, `MatchCharRange`, `MatchSelectorPattern`, `MatchTupleShape`, `CheckTupleLabelAt`, `SliceTupleRest`, `MatchRecordShape`, `TryGetRecordField`, `SliceRecordRest`, `MatchSequenceShape`, `GetSequenceElement`, `SliceSequenceRest`, `MatchMapShape`, `TryGetMapStaticKey`) in `bytecode.rs`, `disasm.rs`, `opcode_stats.rs`, `vm/dispatch.rs` (or `vm/pattern_ops.rs`) with strict `vm.temp_roots` GC rooting, `Vector<T, N-start>` overlay typing (**R6**), fresh mutable `ArrayObject::from_vec` (**R7**), and pure-Rust `SameValueZero` in `TryGetMapStaticKey` (**R8**). Cut `EXECUTABLE_SCHEMA_V50` / `PORTABLE_BYTECODE_ABI_V22` with `SelectorBasePatternV1::Any = tag 3` (**R2**). Update `OPCODE_MANIFEST_V1` (`170 -> 184`) and `validate.rs`.
  - **`MATCH001.C1.P4` — Semantic World `V79` / Fingerprint `V7` Persistence & Lowering IR Lock**
    - *Follow:* [04 §2.2, §2.6 & T4–T6](04-lowering-runtime-artifacts-and-opt.md) (applying **R2**, **R9**, **R10**).
    - *Details:* Cut `SEMANTIC_WORLD_SCHEMA_V78 -> V79` and `QUERY_FINGERPRINT_ABI_V6 -> V7` (`world.rs`, `world/proof.rs`, `header.rs`) for `CallablePatternV1` (`12..=25`), `CallableMatchGuardV1`, `CallableMatchTestResolutionV1` (**R10**), `CallablePatternSiteResolutionV1::checked_dynamic_boundary`, `CallablePatternSpaceV1`, `CallableCoverageWitnessV1`, `CallableBranchProofV1::selector_refinements`, and `SelectorPatternSpecV1` (`tag 3 => Any`). Wire `types/proof.rs`, `artifact/{export/proof,import/proof,roots}.rs`, `db/fingerprint.rs`, `phase_evidence.rs`, `static_callable.rs`, and `semantic_lowering.rs` (`ExecutablePattern`, `MatchTestLoweringSpec`, `collect_product_pattern_type_roots`, nominal `...` projection fix at `10469`).
- **Invariants Covered:** `MATCH-I01`, `MATCH-I16`, `MATCH-I21` (schema/fingerprint/roots rails).
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-compiler-artifact --lib executable::instruction::tests && RUSTFLAGS='' cargo test -p telos-compiler-artifact --test executable_image_codec_test && RUSTFLAGS='' cargo test -p telos-compiler-artifact --test semantic_world_callable_analysis_test && RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-semantic --lib types::proof && RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::exhaustiveness && RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental::match_analysis && RUSTFLAGS='' cargo check --workspace --all-targets` *(confirm canonical `Result` self-match passes on default thread stack without `RUST_MIN_STACK`!)*.

---

### Checkpoint `MATCH001.C2` — Literals, Discrete Ranges & Complete OR Patterns (Full Vertical Parity)

**Objective:** Deliver end-to-end semantic resolution, exact interval coverage, static evaluation, pure VM execution, and V79/V50 persistence for all discrete literals, `Int`/`Char` discrete ranges, and complete nested OR patterns.

- **Numbered Plans:**
  - **`MATCH001.C2.P1` — Semantic Resolution & Static Eval for Literals, Ranges & Complete ORs**
    - *Follow:* [02 §3.2, §3.5, §3.10 & T4, T6 (OR half), T11 (literals/ranges/OR)](02-semantic-resolution-flow-and-sites.md) (applying **R5**, **R15a**).
    - *Details:* Normalize `Int` (`StaticInt` `BigInt`: `-0 == 0 == 0x0 == 0_0`), UTF-8 `String`, `Char`, `Bool`, `Symbol`, `Unit`; reject `Float` (`pattern.float-literal-unsupported`); validate non-empty discrete `Int`/`Char` ranges (`pattern.empty-range`, `pattern.singleton-range`, `pattern.range-domain-mismatch`); fix OR binding-parity bypass (`B2`: check ALL syntactic alternatives including zero-binding and unreachable branches), union binding type joins over REACHABLE alternatives, and recursive reachable-only `pattern_common_proof` (`B6`). Implement static evaluation parity in `static_eval/pattern.rs`.
  - **`MATCH001.C2.P2` — `Bool`, `BigInt` Interval, Surrogate-Free `Char` Interval & `String`/`Symbol` Coverage**
    - *Follow:* [03 §2.1 A.2–A.4 & S2 (T4–T5)](03-coverage-selectors-and-tooling.md) (applying **R15a**).
    - *Details:* Implement `intervals.rs` (`IntInterval` `BigInt` elementary-interval partition; `CharInterval` dense ordinal bijection `0..=0x10F7FF` excluding `U+D800..=U+DFFF`), unified 2-case `Bool` (`true`/`false` ⇔ `Bool::True`/`Bool::False`), and open-discrete normalized `String`/`Symbol` redundancy.
  - **`MATCH001.C2.P3` — Pure Runtime Lowering for Literals, Ranges & OR Rollback**
    - *Follow:* [04 §2.3–§2.4 & T7 (literals/ranges/OR), T11 (slice)](04-lowering-runtime-artifacts-and-opt.md).
    - *Details:* Emit `Same`, `MatchIntRange`, `MatchCharRange`, and staged left-to-right OR rollback in `patterns.rs`. Add semantic, static-eval, runtime (including user `==`/`<` override hostility), and V79/V50 codec tests for `MC-LIT-01..07` and `MC-OR-01..02`.
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I03`, `MATCH-I06`, `MATCH-I14`; **`MC-LIT-01`–`07`**, **`MC-OR-01`–`02`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::coverage::intervals && RUSTFLAGS='' cargo test -p telos-semantic --lib static_eval::pattern::tests && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::literals_and_ranges`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching:: && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::or_patterns`

---

### Checkpoint `MATCH001.C3` — Products, Sums, Anonymous `Tuple`/`Record`, Collections & Unified Sites

**Objective:** Deliver end-to-end closed-by-default `Tuple` (two-lane), `Record` (`**rest` + bounded optional splitting), nominal `data` products (`...` visible discard + viewer visibility), recognized sequences (`List`/`Array`/`Vector<T, N-k>`), `Map` (`Map {}` vs subset), unified `let`/`let mut`/`const`/`for` sites, and complete retirement of legacy user-dispatch helpers in `patterns.rs`.

- **Numbered Plans:**
  - **`MATCH001.C3.P1` — Semantic Resolution & Static Eval for `Tuple`, `Record`, Nominal `Product`, `Sequence` & `Map`**
    - *Follow:* [02 §3.3, §3.10 & T5, T11 (products/collections)](02-semantic-resolution-flow-and-sites.md) (applying **R6**, **R8**, **R15c**).
    - *Details:* Implement two-lane `Tuple` (`*`/`**`/`***`/`...`, ordered labels, duplicate-label errors); fix `B1`/`B15` (`Record` `FieldKey` + computed `[constExpr]` keys + retained `**rest` preserving optionality and `T0714` captured row tails + duplicate-key errors); fix `B4` (nominal `...` discard, `pattern.nominal-binding-rest`, viewer-scoped synthesized-getter visibility replacing `|_| true`, generic functions); fix `B3` (owner-preserving `List`/`Array`/`Vector<T, n-k>` `*rest` + unions); implement `Map` `ExactEmpty`/`AnyMap`/`RequiredSubset` + duplicate static keys. Close static evaluation parity in `static_eval/pattern.rs` (`B11`: closed `Record` + `**rest`, two-lane `Tuple` rest, owner-preserving `Sequence` `*rest`, generic-substituted `Product`, `Map` `NoMatch`).
  - **`MATCH001.C3.P2` — Two-Lane `Tuple`, Bounded Polynomial `Record`, Canonical `Sequence` & `Map` Coverage**
    - *Follow:* [03 §2.1 A.5–A.7 & S2 (T6–T7)](03-coverage-selectors-and-tooling.md) (applying **R6**).
    - *Details:* Implement ordered two-lane `Tuple` coverage (closed & open lanes); implement `record_domain.rs` demand-driven optional-key splitting over $O_{\text{active}}$ + binary `ExtraState` (proving polynomial time for 30 optional fields `MC-PROD-04`); retire spelling-based `List` check (`domain.rs:344`) in favor of canonical `CoreDeclarationIds::{list, array, vector}` (exact length for `Vector<T, ConstInt(n)>`), fix `[*r]` normalization bug (`usefulness.rs:1572`), implement `Map` `Empty`/`NonEmpty`, and update `inhabitation.rs`.
  - **`MATCH001.C3.P3` — Unified `let`/`let mut`/`const`/`for` Sites & Pure Runtime Lowering**
    - *Follow:* [02 §3.9, §3.10 & T10 (decl/for), T12 (BindPattern/ForRaise)](02-semantic-resolution-flow-and-sites.md) + [04 §2.4.4 & T7 (products/collections/let), T10](04-lowering-runtime-artifacts-and-opt.md) (applying **R6**, **R7**, **R8**).
    - *Details:* Retire split `validate_declaration_pattern`/`bind_declaration_pattern`/`resolve_declaration_product` in favor of unified `check_declaration_pattern_site` (`CoverageEngine` irrefutability + `let` `Dynamic` checked boundary + `const P = e`). Lower `Tuple`, `Record`, `Product` (`...`), `Sequence` (`List`/`Array`/`Vector`), and `Map` exclusively via pure opcodes `174..=184` + `GetTupleSlot`/`GetDataComponent`/`IsVariant`; delete legacy AST `compile_pattern_bind_from_slot` and all user-dispatch helpers in `patterns.rs`; fix `loops.rs:107` (use `ForLanePattern` spec) and static `for` `NoMatch -> StaticRaise` (`MC-SITE-02`); register destructured `const` leaves in `mod.rs`.
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I04`, `MATCH-I07`, `MATCH-I08`, `MATCH-I09`, `MATCH-I10`, `MATCH-I11`, `MATCH-I20` (decl/for); **`MC-PROD-01`–`09`**, **`MC-COL-01`–`03`**, **`MC-SITE-01`–`02`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::patterns && RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::patterns && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::products_tuples_records_sums && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::sequences_and_maps`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching:: && RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_callable_execution && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::pattern_sites && RUSTFLAGS='' cargo test -p telos-core --test core language::data_e2e && RUSTFLAGS='' cargo test -p telos-core --test core language::algebraic_data`

---

### Checkpoint `MATCH001.C4` — General Type-Test Patterns (`P is T`, `is T`, `(P is T) is U`, Runtime `TestOf<B>`)

**Objective:** Generalize `name is T` to recursive `P is T`, `is T`, `(P is T) is U`, runtime `TestOf<B>` local and path carriers, and applied generic nominal product membership on the single certified membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`).

- **Numbered Plans:**
  - **`MATCH001.C4.P1` — Recursive `P is T` & Runtime `TestOf<B>` Path Carriers (Semantic, Coverage, Static & Runtime)**
    - *Follow:* [02 §3.4 & T3, T6 (TypeTest), T11 (TestCarrier)](02-semantic-resolution-flow-and-sites.md) + [03 §2.1 A.8 & S3 (T8)](03-coverage-selectors-and-tooling.md) + [04 T7 (TypeTest)](04-lowering-runtime-artifacts-and-opt.md) (applying **R5**, **R13**).
    - *Details:* Extend `checker/type_test.rs` (`classify_pattern_type_test` taking `Option<TypeId>`, preserving `BlockReason`, supporting `RuntimeCarrier` local & path targets, exporting `narrow_subject_intersection`); implement recursive `resolve_type_test_pattern`, `pattern.type-test-always-true`, semantic `pattern.type-union-parens` (**R5**), and applied generic `ResolvedProductPattern.membership`; upgrade coverage `TypeTest { target, inner }` & zero-space `RuntimeTypeTest { bound, inner }` (fixing constructor↔type-test interactions); support `StaticValueData::TestCarrier` in `static_eval/pattern.rs`; lower `ExecutablePattern::TypeTest` + `ExecutableCarrierTarget::{Binding, Path}` on `TypeTest{Classes,Reified,Surface,Runtime}` in `patterns.rs`.
  - **`MATCH001.C4.P2` (`VERIFY-FIRST`) — Ground Existential (`any Trait`) Runtime Membership Audit**
    - *Follow:* Ruling **R12**; inspect `telos-core/src/typing/conformance_environment.rs` & `membership.rs` and `checker/type_test.rs:687, 756`. Wire ground `TypeData::Existential` if runtime conformance tables already support direct trait-conformance checks; otherwise preserve fail-closed `RuntimeUnavailable` (`Unsupported` diagnostic) and record status in [CHECKPOINT.md](../CHECKPOINT.md).
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I12`; **`MC-TYPE-01`–`05`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --lib checker::type_test::tests && RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::type_tests && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::type_tests`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching:: && RUSTFLAGS='' cargo test -p telos-core --test core modules_executable_serialization`

---

### Checkpoint `MATCH001.C5` — Selector & Selector-Pattern Matching and Interception Routing

**Objective:** Deliver `#name` `Symbol`-vs-`Selector` disambiguation, open 5-way `SelectorKind` partition coverage, `CallSite<S>`/`Intercept<S>` closed-surface exhaustiveness with `ROOT-PROXY-LOCAL` exclusion, single-arm & multi-arm `Site::Sel`/`Arm` refinement, `S::Pick<P>` narrowing, and zero-dispatch static & runtime selector matching.

- **Numbered Plans:**
  - **`MATCH001.C5.P1` — `#name` Disambiguation, Open 5-Way `Selector` Coverage & Static/Runtime Execution**
    - *Follow:* [03 §2.2 B.2–B.3 & S4 (T10–T11 open part)](03-coverage-selectors-and-tooling.md) + [02 §3.2 #2, §3.10 & T4, T11](02-semantic-resolution-flow-and-sites.md) + [04 T7 (MatchSelectorPattern)](04-lowering-runtime-artifacts-and-opt.md) (applying **R1**, **R15b**).
    - *Details:* Add `CoreDeclarationIds::selector` & `DispatchUniverseIds::invocation`; resolve `#name` (`Symbol` vs getter `Selector` vs `pattern.ambiguous-symbol-or-selector`); ensure `SelectorDomain` takes precedence over `intrinsic data Selector` (**R15b**); implement `selector_domain.rs` 5-way `SelectorKind` bucket coverage (`MC-SEL-04`) and `Unrepresentable -> Blocked` discipline; wire `store.decode_selector_value` in `static_eval/pattern.rs` and `MatchSelectorPattern` (`tag 173`) in `patterns.rs`.
  - **`MATCH001.C5.P2` — `CallSite<S>` / `Intercept<S>` Closed-Surface Coverage, `ROOT-PROXY-LOCAL` & Branch Proof Reduction**
    - *Follow:* [03 §2.2 B.4 & S4 (T11 closed part, T12)](03-coverage-selectors-and-tooling.md).
    - *Details:* Implement `selector_interception.rs` (`SelectorSubjectProvenance`, `ArmArgumentsProvenance`), closed-surface coverage filtering `is_reserved_any_root_selector` (`MC-SEL-01`), `BranchProofEnvironment::selector_refinements`, single-arm `Site::Sel == #sel` / `Arm::Arguments` / `Arm::Result` reduction without conflating `Site::Arguments` (`MC-SEL-02`), multi-arm `#format(_)` route narrowing + nested `invocation.arguments` reduction (`MC-SEL-03`), `S::Pick<P>` narrowing + single-exact collapse, OR proof intersection, and `proof.refinement.escape`.
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I18`; **`MC-SEL-01`–`06`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::surfaces && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::selectors_and_interception`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-core --test core language::typed_interception && RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::`

---

### Checkpoint `MATCH001.C6` — Compiler-Owned `matches` / `not matches` Predicate & `if let`/`while let` Flow Closure

**Objective:** Deliver `x matches P` / `x not matches P` across ALL pattern forms (`C2`–`C5`), composable `and`/`or`/`not` positive/negative flow refinement, static/runtime lowering with guaranteed single scrutinee evaluation, and `if let` `else` negative refinement + `pattern.irrefutable-if-let`.

- **Numbered Plans:**
  - **`MATCH001.C6.P1` — Composable Flow Engine, `MatchTestResolution` & `if let`/`while let` Refinement Closure**
    - *Follow:* [02 §3.1, §3.7–§3.8 & T7, T8, T10 (`if let`/`while let`)](02-semantic-resolution-flow-and-sites.md) (applying **R10**).
    - *Details:* Implement recursive `refine_flow_for_condition` (`checker/flow/predicate.rs`, `transfer.rs`, `control.rs`) for `and`, `or`, `not`, `is`, `is not`, `matches`, `not matches`, and `TDR-0106` predicates (fixing `B8`). Implement `synthesize_match_test_expr` with `BindingPolicy::ForbidBindings` (rejecting bindings, `{ a }` / `(_: a)` puns, `n is T`, named rests via `matches.binding-not-allowed`, admitting contextual nullary variants & binding-free rests), `matches.always-true`/`false`, single-eval dependency propagation, and `positive_refinement`/`negative_refinement` (suppressing negative refinement when `P` contains `TestOf<B>`). Wire Track 3's `positive_refinement_type` / `negative_refinement_type` into `if let` `else`, install `BranchProofEnvironment` + escape check in `if let`/`while let`/`for`, and emit `pattern.irrefutable-if-let` (`B7`).
  - **`MATCH001.C6.P2` — Static Eval & Runtime Lowering for `Expr::MatchTest`, `IfLet` & `WhileLet`**
    - *Follow:* [02 §3.10 & T12 (`MatchTest`/`IfLet`/`WhileLet`)](02-semantic-resolution-flow-and-sites.md) + [04 §2.4.3 & T9](04-lowering-runtime-artifacts-and-opt.md).
    - *Details:* Implement `OperationalNode::{MatchTest, IfLet, WhileLet}` and source-backed execution in `static_eval/machine.rs` & `static_callable.rs`. Lower `Expr::MatchTest` in `compiler/lib/expr.rs` via `MatchTestLoweringSpec` (evaluating subject once even on `constant_result: Some(b)`!), update `product_opt.rs::visit_expression`, and verify `.matches(_)` dot-send remains ordinary routed dispatch (`MC-PRED-01`).
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I02`, `MATCH-I19`, `MATCH-I20` (`if let`/`while let`/`matches`); **`MC-PRED-01`–`05`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::flow && RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::guards_and_predicates && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::match_predicate`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic capabilities::flow_branches && RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_callable_execution && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::`

---

### Checkpoint `MATCH001.C7` — Match Guards, T1077 Exhaustiveness, `understands` Refinement & `product_opt` Soundness

**Objective:** Deliver arm-level `P if cond => body` with T1077 sound exhaustiveness, full guard-to-body refinement (`is`, `matches`, `not matches`, `understands`, `TDR-0106`), mutation/yield invalidation, transactional rollback in static & VM execution, and virtual-variant optimization soundness.

- **Numbered Plans:**
  - **`MATCH001.C7.P1` — Arm Guards, T1077 Coverage, Residual Arm Narrowing, Static/VM Rollback & `product_opt` Soundness**
    - *Follow:* [02 §3.6, §3.10 & T9, T12 (guards)](02-semantic-resolution-flow-and-sites.md) + [03 §2.1 A.8 & S3 (T9)](03-coverage-selectors-and-tooling.md) + [04 §2.4.2, §2.5.1 & T8](04-lowering-runtime-artifacts-and-opt.md) (applying **R9**).
    - *Details:* Pass Track 3's residual subject `R_i` into `resolve_pattern_for_knowledge` (`B5`); check arm guard under immutable staged bindings (`match.guard-non-bool`); classify via `classify_guard` (`ProvenTrue`/`ProvenFalse`/`RuntimeDependent`, strictly requiring pure subjects on `TypeTest`/`MatchTest` per **R9**); commit `R_i` ONLY on unguarded or `ProvenTrue` arms (`match.guard-always-true`/`false`, `MC-GRD-02, 03`); apply guard-to-body flow & `TDR-0106` proofs (`proof.refinement.open_runtime_condition`, `proof.refinement.escape`, `MC-GRD-06`); propagate guard mutation/opaque/yield invalidation into BOTH arm body and all subsequent arms (`MC-GRD-05`); implement transactional save/restore in `static_eval/machine.rs` + `OperationalMatchArm.guard`; implement guard execution, captured-upvalue closure on guard-false rollback, non-trivial `ProvenTrue` guard evaluation (**R9**), dead-arm skip, and empty `Never` match in `match_expr.rs`; fix `product_opt.rs::visit_match_expr` and `emit_virtual_variant_pattern` (`MATCH-I22`).
  - **`MATCH001.C7.P2` — Compiler-Owned `understands` Predicate & `Understands<Sel>` Flow Refinement (`MC-GRD-04`)**
    - *Follow:* Ruling **R11** (`VERIFY-FIRST` `docs/spec/lang/dispatch/surfaces.md` & `parser.rs` for `x understands write(_)` syntax).
    - *Details:* Replace `RelationOp::Understands` unchecked stub (`expression.rs:9997`) and operator send (`compiler/lib/expr.rs:4237`) with compiler-owned selector-target resolution, `Understands<Sel>` positive flow predicate in `checker/flow/predicate.rs` + `transfer.rs`, and zero-dispatch runtime surface check so `MC-GRD-04` (`if body is String and target understands write(_) => target.write(body)`) compiles, refines, and executes cleanly!
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I05`, `MATCH-I15`, `MATCH-I22` (soundness); **`MC-GRD-01`–`06`**.
- **Gates:**
  - `BUILD`: `RUSTFLAGS='' cargo test -p telos-semantic --test semantic adts::matching::guards_and_predicates && RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::proof_refinement && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::guards`
  - `STABILIZE`: `RUSTFLAGS='' cargo test -p telos-core --test core compiler_product_optimization && RUSTFLAGS='' cargo test -p telos-semantic --test semantic integration::static_callable_execution && RUSTFLAGS='' cargo test -p telos-core --test core language::matching::`

---

### Checkpoint `MATCH001.C8` — Authority-Filtered Witnesses, LSP Tooling, `MC-ART-01` Source-Denied Closure, Phase-4 Opt & Certification

**Objective:** Close viewer-safe round-trippable witnesses & LSP code actions/completion (fixing the active `completion.rs` privacy leak), certify full `MC-ART-01` source-denied `.telosc` and incremental parity across all pattern forms, execute Phase-4 behavior-preserving optimizations, regenerate `artifacts/universe.telosc` once, and pass full workspace `CERTIFY` gates.

- **Numbered Plans:**
  - **`MATCH001.C8.P1` — Centralized Viewer-Filtered Witness Formatter & LSP Code Actions / Completion**
    - *Follow:* [03 §2.3 & S5 (T13–T15)](03-coverage-selectors-and-tooling.md) (applying **R3**, **R15c**).
    - *Details:* Implement `telos-semantic/src/tooling/witness_format.rs` (`DATA-WITNESS-PROJECTED`, `DATA-DIAG-NO-LEAK`, strict parse/resolve round-trip for every `CoverageWitness` variant); wire into `match.non-exhaustive` (`expression.rs:11907`) & `DiagnosticPresenter`; upgrade `tooling/patterns.rs` (`MissingCaseEditPlan::from_match_resolution`, `GeneratedMatchPlan::from_subject`, `PatternCompletionContext`) & `editor.rs`; replace hardcoded `"  _ => todo()\n"` in `telos-lsp/src/code_actions.rs:124` + add `Generate Match`; fix active privacy leak in `telos-lsp/src/completion.rs:460-474` + add contextual pattern completion; forward `SyntaxError::code()` in `telos-lsp/src/diagnostics.rs:22-30`; add parse/resolve round-trip test harness.
  - **`MATCH001.C8.P2` — `MC-ART-01` Source-Denied `.telosc` Provider/Consumer Suite, Incremental Parity & Phase-4 Optimizations**
    - *Follow:* [04 §2.5.2 & T11–T13](04-lowering-runtime-artifacts-and-opt.md) + [02 T13–T14](02-semantic-resolution-flow-and-sites.md).
    - *Details:* Build a comprehensive `MC-ART-01` provider package exercising ALL new pattern forms (literals, `BigInt`/`Char` ranges, closed `Tuple`/`Record` + rests, nominal `data` `...`, sequences `List`/`Array`/`Vector`, `Map {}`/subset, recursive `P is T`/`TestOf<B>`, ORs, guards, selectors/interception, `matches`/`not matches`, unified `let`/`const`/`for`), export to V79/V50 `.telosc`, and compile + execute consumer **source-denied** asserting exact behavioral, refinement, and diagnostic parity. Add incremental invalidation tests (`incremental::match_analysis`) for guard edits, range-bound edits, `...` edits, selector edits, and `matches` edits. Verify Phase-4 optimizations (zero-alloc discard rest, direct slot staging, optional consecutive unguarded discriminant factoring preserving `CaseProvenanceAnchor`) with optimizer-on vs optimizer-off equivalence tests.
  - **`MATCH001.C8.P3` — Single Universe Rebuild, Full Release `CERTIFY` & Spec Promotion Checklist**
    - *Follow:* [04 T14](04-lowering-runtime-artifacts-and-opt.md) + [spec/README.md §6](../spec/README.md).
    - *Details:* Regenerate `artifacts/universe.telosc` once via `RUSTFLAGS='' cargo run -p telos-cli -- universe build --fresh` (only if default artifact emission advances to V79/V50); run full workspace `CERTIFY` commands; close ticket [T0231](../../../../tasks/open/lang.pattern-matching-closure.md); prepare the separate spec-promotion pass to `docs/spec/lang/matching/` applying the 8 cross-spec amendments in `spec/README.md §6` plus errata **R4**, **R6**, and **R3** (`type-test.invalid-target-kind`).
- **Invariants & `MC-*` Closed End-to-End:** `MATCH-I17`, `MATCH-I21`, `MATCH-I22`; **`MC-ART-01`** + **38/38 full matrix sign-off**.
- **Gates:**
  - `BUILD` (`C8.P1`): `RUSTFLAGS='' cargo test -p telos-semantic --lib tooling:: && RUSTFLAGS='' cargo test -p telos-lsp --test ide_experience_regression && RUSTFLAGS='' cargo test -p telos-lsp --test integration semantic_completion`
  - `STABILIZE` (`C8.P2`): `RUSTFLAGS='' cargo test -p telos-compiler-artifact --test round_trip_test && RUSTFLAGS='' cargo test -p telos-compiler-artifact --test hostile_matrix_test && RUSTFLAGS='' cargo test -p telos-semantic --test semantic incremental:: && RUSTFLAGS='' cargo test -p telos-core --test core modules_package_acceptance && RUSTFLAGS='' cargo test -p telos-core --test core modules_executable_serialization && RUSTFLAGS='' cargo test -p telos-core --test core compiler_product_optimization`
  - `CERTIFY` (`C8.P3` — Final Program Gate):
    ```sh
    cargo fmt --all -- --check
    RUSTFLAGS='' RUSTC_WRAPPER='' cargo build --workspace --all-targets
    RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
    RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
    ```

---

## 6. Consolidated Program Contracts (`AGENTS.md`)

- **FIXED (Program-Wide Non-Negotiables):**
  1. All 16 Coordinator Rulings (`R1`–`R16`) in §3.
  2. Zero `Pack` patterns (`TDR-0111`).
  3. One membership kernel (`TT-ONE-MEMBERSHIP-KERNEL`, `MATCH-I12`).
  4. Zero user-overridable dispatch during pattern execution (`MATCH-I06`, `MATCH-I12`, pure opcodes `171..=184`).
  5. Three-state proofs (`Proven` / `Refuted` / `Blocked`); `Blocked` and `SelectorPatternIntersection::Unrepresentable` never collapse to `false`, `Impossible`, `Redundant`, or `Exhaustive` (`MATCH-I16`).
  6. Bounded polynomial Record splitting over $O_{\text{active}}$ + binary `ExtraState` (`MC-PROD-04`).
  7. T1077 sound guard exhaustiveness (runtime guards consume 0 space; no SMT) (`MATCH-I15`).
  8. Viewer-scoped projection & authority-filtered round-trippable witnesses (`DATA-DECOMP-PROJECTED`, `DATA-DIAG-NO-LEAK`, `DATA-WITNESS-PROJECTED`, `MATCH-I17`).
  9. Batched minimal schema budget: **1** `SEMANTIC_WORLD_SCHEMA` (`V78 -> V79` + Fingerprint `V6 -> V7`), **1** `EXECUTABLE_SCHEMA`/`PORTABLE_BYTECODE_ABI` (`V49 -> V50` / `V21 -> V22`), `SelectorBasePatternV1::Any = tag 3`, **≤ 1** `artifacts/universe.telosc` rebuild.
- **MECHANICALLY FLEXIBLE:** Private helper names, local file decomposition (`vm/pattern_ops.rs`, `coverage/{intervals,record_domain,selector_domain}.rs`), transient buffer types (`Vec` vs `SmallVec`), exact diagnostic prose wording (preserving exact code strings and required fix hints), and contiguous opcode tag numbers if another branch claims `171` before merge.
- **VERIFY-FIRST (Check Before Editing):**
  1. Check `git status --short` and preserve all unrelated modified/staged/untracked work (`Archon`, `iteration`, `LSP`, `Universe`).
  2. Verify no concurrent commit bumped `SEMANTIC_WORLD_SCHEMA_V78`, `EXECUTABLE_SCHEMA_V49`, or `PORTABLE_BYTECODE_ABI_V21` before `C1`.
  3. Verify `telos-ast/src/lexer.rs` accepted char escapes before implementing `tooling/witness_format.rs` (`C8.P1`).
  4. Verify `docs/spec/lang/dispatch/surfaces.md` and `parser.rs` `understands` RHS syntax before `C7.P2`.
  5. Verify `telos-core/src/typing/conformance_environment.rs` existential trait conformance capabilities before `C4.P2`.

---

## 7. Complete Traceability Matrices

### 7.1 Invariant Registry (`MATCH-I01`–`MATCH-I22`)

| Invariant | Owning Checkpoint(s) | Primary Track Plan(s) |
|---|---|---|
| `MATCH-I01` (Canonical IDs, no re-resolution) | `C1`, `C2`–`C7` | Tracks 2, 4 |
| `MATCH-I02` (Scrutinee evaluates once) | `C1`, `C6`, `C7` | Tracks 2, 4 |
| `MATCH-I03` (Source-order evaluation, first match wins) | `C2`, `C7` | Tracks 2, 4 |
| `MATCH-I04` (Transactional staging & rollback) | `C2`, `C3`, `C7` | Tracks 2, 4 |
| `MATCH-I05` (Static/runtime parity) | `C2`–`C7` | Tracks 2, 4 |
| `MATCH-I06` (Pure compiler scalar/range identity, no `Float` coercion) | `C0`, `C1`, `C2` | Tracks 1, 2, 3, 4 |
| `MATCH-I07` (Closed-by-default `Tuple`/`Record`/nominal; `...` discard) | `C0`, `C3` | Tracks 1, 2, 3, 4 |
| `MATCH-I08` (Ordered `Tuple` labels vs unordered `Record`; zero `Pack`) | `C0`, `C3` | Tracks 1, 2, 3, 4 |
| `MATCH-I09` (Viewer-projectable nominal products; no binding rest) | `C0`, `C3`, `C8` | Tracks 1, 2, 3, 4 |
| `MATCH-I10` (Closed sum variants & GADT filtering; sum != product) | `C1`, `C3` | Tracks 2, 3, 4 |
| `MATCH-I11` (`List`/`Array`/`Vector<T, N>` only; owner-preserving `*rest`) | `C1`, `C3` | Tracks 2, 3, 4 |
| `MATCH-I12` (`P is T`/`is T` on `TT-ONE-MEMBERSHIP-KERNEL`, zero dispatch) | `C4` | Tracks 2, 3, 4 |
| `MATCH-I13` (Top-level `|` OR-pattern; `CallableTypeNoUnion`) | `C0`, `C4` | Tracks 1, 2 |
| `MATCH-I14` (OR syntactic parity, union binding join, reachable proof intersection) | `C1`, `C2` | Tracks 2, 3, 4 |
| `MATCH-I15` (Guards: `Bool`, immutable bindings, T1077 zero space, refinement) | `C0`, `C1`, `C7` | Tracks 1, 2, 3, 4 |
| `MATCH-I16` (Three-state proofs; `Blocked`/`Unrepresentable` fail closed) | `C0`, `C1`, `C5`, `C7` | Tracks 1, 2, 3, 4 |
| `MATCH-I17` (Authority-filtered round-trippable witnesses & LSP) | `C1`, `C8` | Tracks 1, 3 |
| `MATCH-I18` (Canonical selector patterns, 5-way partition, `ROOT-PROXY-LOCAL`) | `C0`, `C5` | Tracks 1, 3, 4 |
| `MATCH-I19` (Compiler-owned non-chaining `matches`/`not matches`, no bindings) | `C0`, `C6` | Tracks 1, 2, 4 |
| `MATCH-I20` (Shared pattern language across all 7 sites with distinct policies) | `C0`, `C3`, `C6`, `C7` | Tracks 1, 2, 4 |
| `MATCH-I21` (`.telosc` V79/V50, GC roots, source-denied & incremental parity) | `C1`, `C2`–`C7`, `C8` | Tracks 1, 2, 3, 4 |
| `MATCH-I22` (Representation independence & `product_opt` / Phase-4 opt soundness) | `C7`, `C8` | Track 4 |

### 7.2 Complete 30-Code Diagnostic Master Registry

| Diagnostic Code | Severity | Owner Layer | Implemented In |
|---|---|---|---|
| `pattern.float-literal-unsupported` | Error | `telos-ast` (parser) + `telos-semantic` (defensive) | `C0`, `C2` |
| `pattern.interpolated-string` | Error | `telos-ast` (parser) + `telos-semantic` (defensive) | `C0`, `C2` |
| `pattern.range-domain-mismatch` | Error | `telos-ast` (parser) + `telos-semantic` (defensive) | `C0`, `C2` |
| `pattern.empty-range` | Error | `telos-semantic` (`checker/pattern.rs`) | `C2` |
| `pattern.singleton-range` | Warning | `telos-semantic` (`checker/pattern.rs`) | `C2` |
| `pattern.nominal-binding-rest` | Error | `telos-semantic` (`checker/pattern.rs`) | `C3` |
| `pattern.chained-type-test` | Error | `telos-ast` (`parser.rs`, replacing `"type-test.chained"`) | `C0` |
| `pattern.negated-type-test` | Error | `telos-ast` (`parser.rs`, replacing `"syntax.message"`) | `C0` |
| `pattern.type-union-parens` | Error | `telos-ast` (type-only RHS) + `telos-semantic` (bare type `Name` per **R5**) | `C0`, `C4` |
| `pattern.or-binding-mismatch` | Error | `telos-semantic` (`checker/pattern.rs`, renamed from `match.pattern.or_binding_mismatch` per **R3**) | `C0`, `C2` |
| `pattern.duplicate-binding` | Error | `telos-semantic` (`checker/pattern.rs`, renamed from `match.pattern.duplicate_binding` per **R3**) | `C0`, `C2` |
| `pattern.duplicate-key` | Error | `telos-semantic` (`checker/pattern.rs`) | `C3` |
| `pattern.ambiguous-variant` | Error | `telos-semantic` (`checker/pattern.rs`, split from `MatchPatternUnresolved`) | `C0`, `C3` |
| `pattern.ambiguous-symbol-or-selector` | Error | `telos-semantic` (`checker/pattern.rs`) | `C5` |
| `pattern.type-test-always-true` | Warning | `telos-semantic` (`checker/pattern.rs`) | `C4` |
| `pattern.irrefutable-if-let` | Warning | `telos-semantic` (`checker/expression.rs`) | `C6` |
| `declaration.pattern_refutable` | Error | `telos-semantic` (`checker/statement.rs`, already exact match) | `C3` |
| `match.guard-non-bool` | Error | `telos-semantic` (`checker/expression.rs`) | `C7` |
| `match.guard-always-false` | Warning | `telos-semantic` (`checker/expression.rs`) | `C7` |
| `match.guard-always-true` | Warning | `telos-semantic` (`checker/expression.rs`) | `C7` |
| `match.non-exhaustive` | Error | `telos-semantic` (`checker/expression.rs` + `witness_format.rs`, renamed from `match.non_exhaustive` per **R3**) | `C0`, `C8` |
| `match.unreachable-arm` | **Warning** | `telos-semantic` (`checker/{expression,pattern,statement}.rs`, unified from 3 legacy Errors per **R3**) | `C0`, `C1`–`C7` |
| `match.coverage-blocked` | Error | `telos-semantic` (`checker/expression.rs`, renamed from `match.analysis.blocked` per **R3**) | `C0`, `C1` |
| `matches.binding-not-allowed` | Error | `telos-semantic` (`checker/pattern.rs` under `ForbidBindings`) | `C6` |
| `matches.chained` | Error | `telos-ast` (`parser.rs`, applying **R4**) | `C0` |
| `matches.negation-order` | Error | `telos-ast` (`parser.rs`) | `C0` |
| `matches.always-true` | Warning | `telos-semantic` (`checker/expression.rs`) | `C6` |
| `matches.always-false` | Warning | `telos-semantic` (`checker/expression.rs`) | `C6` |
| `proof.refinement.escape` | Error | `telos-semantic` (`checker/control.rs`, already exact match) | `C5`, `C6`, `C7` |
| `proof.refinement.open_runtime_condition` | Error | `telos-semantic` (`checker/control.rs`, already exact match) | `C7` |

### 7.3 Complete 38-Row Conformance Matrix (`MC-*`)

| `MC-*` Row | Closing Checkpoint | Layers Certified (Parse / Sem / Cov / Static / VM / `.telosc` / LSP) |
|---|---|---|
| `MC-LIT-01` (`1.0 as Number` vs `1`) | `C2` (+ `C8` `MC-ART-01`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-LIT-02` (`0` vs `-0` normalized Int) | `C2` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-LIT-03` (`"a"` vs `"\u{61}"` normalized String) | `C0` (lex) → `C2` | Lex, Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-LIT-04` (`..0`, `0`, `1..` `BigInt` partition) | `C2` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-LIT-05` (`Char` surrogate-gap exclusion) | `C2` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-LIT-06` (`Float` literal/range rejected) | `C0` → `C2` | Parse, Sem, LSP (`code`) |
| `MC-LIT-07` (User `==` override ignored) | `C2` (+ `C8`) | Static, VM, `.telosc` |
| `MC-PROD-01` (Closed `{id}` + `{id, tag}` on optional Record) | `C3` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-PROD-02` (`{a}` rejects `{a: 1, b: 2}`, `{a, ...}` matches) | `C3` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-PROD-03` (`{a, **rest}` optionality & `T0714` tail) | `C3` (+ `C8`) | Parse, Sem, Static, VM, `.telosc` |
| `MC-PROD-04` (30 optional Record fields polynomial coverage) | `C3` | Cov (regression benchmark/assertion) |
| `MC-PROD-05` (Ordered `Tuple` labeled lane rejects swapped order) | `C3` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-PROD-06` (`(a, *pos, k: kv, **lab)` two-lane rests) | `C3` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-PROD-07` (Nominal `Account` hides `_passwordHash`, rejects `**rest`, no leak) | `C3` (sem/VM) → `C8` (witness/LSP) | Parse, Sem, Cov, Static, VM, `.telosc`, LSP |
| `MC-PROD-08` (Nested `Ok([1, (a, 2)])` failure rollback) | `C3` (+ `C8`) | Static, VM, `.telosc` |
| `MC-PROD-09` (GADT `Expr<Int>` omits impossible cases) | `C1`/`C3` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-TYPE-01` (`[h is Int, *t] is List<Int>` reified `Any`) | `C4` (+ `C8`) | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-TYPE-02` (`n is Int \| String` vs `n is (Int \| String)` vs `is Int \| is String`) | `C0` → `C4` | Parse, Sem, Cov, VM |
| `MC-TYPE-03` (`f is (Int) -> Int \| g is (String) -> String` vs union return) | `C0` → `C4` | Parse, Sem, Cov, VM |
| `MC-TYPE-04` (`(x is A) is B` valid; `x is A is B` errors) | `C0` → `C4` | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-TYPE-05` (`s is runtimeTest` `TestOf<Any>` non-exhaustive) | `C4` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-OR-01` (`Ok(x) \| Error(x)` union `Int \| String`, no proof leak) | `C2` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-OR-02` (`ImpossibleCase(a) \| ValidCase(b)` parity error) | `C2` | Sem |
| `MC-GRD-01` (Guard `false` rollback, scrutinee once, effect order) | `C7` (+ `C8`) | Static, VM, `.telosc` |
| `MC-GRD-02` (Runtime guards non-exhaustive `T1077`) | `C7` | Sem, Cov |
| `MC-GRD-03` (`if false` unreachable; `if true` exhaustive) | `C7` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-GRD-04` (Guard `body is String and target understands write(_)` refines body) | `C7.P1` (`is`/`and`) → `C7.P2` (`understands`) | Parse, Sem, Flow, VM, `.telosc` |
| `MC-GRD-05` (Guard mutating outer `mut y` invalidates refinements in body + later arms) | `C7` | Sem, Flow |
| `MC-GRD-06` (Open `TDR-0106` predicate in runtime guard errors) | `C7` | Sem, Proof |
| `MC-SEL-01` (Closed `Store` interception exhaustive; `#toString` unreachable) | `C5` (+ `C8`) | Parse, Sem, Cov, VM, `.telosc` |
| `MC-SEL-02` (Single-arm `#get(_)` reduces `Arm::Arguments` & `Arm::Result`) | `C5` (+ `C8`) | Sem, Proof, VM, `.telosc` |
| `MC-SEL-03` (Multi-arm `#format(_)` + nested `invocation.arguments`) | `C5` (+ `C8`) | Sem, Proof, VM, `.telosc` |
| `MC-SEL-04` (5-way partition `#_=(_) \| #[...]=(_)` + `#save...` + `#_ \| #_(...) \| #[...]`) | `C0` (alg) → `C5` | Parse, Alg, Sem, Cov, VM, `.telosc` |
| `MC-SEL-05` (`#name` on `Any` errors; `Symbol` vs `Selector` disambiguated) | `C5` (+ `C8`) | Sem, Static, VM, `.telosc` |
| `MC-SEL-06` (`#+(_)` binary method vs `#-` unary getter) | `C0` → `C5` | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-PRED-01` (`matches` ignores overridden `.matches(_)`; dot-send preserved) | `C0` → `C6` | Parse, Sem, Static, VM, `.telosc` |
| `MC-PRED-02` (`x matches Some(v)`, `{ a: 3, b }`, `n is Int` error) | `C6` | Sem |
| `MC-PRED-03` (Control-header `if opt matches None { ... }`, `if rec matches { ... } { ... }`, `if x matches (Account { ... }) { ... }`) | `C0` → `C6` | Parse, Sem, VM |
| `MC-PRED-04` (`if opt not matches None and opt.value > 0`) | `C6` (+ `C8`) | Sem, Flow, Static, VM, `.telosc` |
| `MC-PRED-05` (`sideEffect() matches _` warns always-true & evaluates once) | `C6` (+ `C8`) | Sem, Static, VM, `.telosc` |
| `MC-COL-01` (`[h, *t]` across `List`/`Array`/`Vector<T, N>`, owner-preserving, rejects duck-typed) | `C3` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-COL-02` (`[0..]` vs `[0, ...]` vs `[...]`) | `C0` → `C3` | Parse, Sem, Cov, Static, VM, `.telosc` |
| `MC-COL-03` (`Map {}` vs `Map { #a: 1 }` against `{ #a: 1, #b: 2 }`) | `C3` (+ `C8`) | Parse, Sem, Cov, VM, `.telosc` |
| `MC-SITE-01` (Irrefutable `let` OR, refutable `let` error, `Dynamic` checked `let`) | `C3` (+ `C8`) | Sem, Cov, Static, VM, `.telosc` |
| `MC-SITE-02` (`for (1, x)` raises on mismatch; `for None` variant) | `C3` (+ `C8`) | Sem, Static, VM, `.telosc` |
| `MC-ART-01` (Provider with all new pattern forms → `.telosc` → source-denied consumer) | `C1` (rails) → `C8` (full matrix) | Export, Import, Roots, Validate, Source-Denied Compile & Run |

---

## 8. Spec Promotion Readiness Checklist (Post-`C8` Only — Do Not Execute During Implementation)

Once `MATCH001.C8` reaches `RELEASE_COMPLETE`, perform specification promotion in a dedicated docs pass:

1. Move `docs/workflow/plans/language/matching/spec/*` → `docs/spec/lang/matching/`.
2. Apply all 8 cross-spec amendments listed in [spec/README.md §6](../spec/README.md).
3. Apply the 3 promotion errata logged during planning:
   - **R4:** Update `a matches P is Bool` → `a is T matches P` in `syntax-and-grammar.md` §1.2 and `match-predicate.md` §2.
   - **R6:** Align `Vector<T>` examples in `products-sums-and-collections.md` §5.1 with Universe's `Vector<T, N: Int>` (`*rest` → `Vector<T, N - k>`).
   - **R3:** Note `type-test.invalid-target-kind` (live `diagnostic.rs:444`) in `type-tests-and-or-patterns.md` §1.2.
4. Archive [docs/workflow/tasks/open/lang.pattern-matching-closure.md](../../../../tasks/open/lang.pattern-matching-closure.md) (`T0231`) to closed with verification receipts.
