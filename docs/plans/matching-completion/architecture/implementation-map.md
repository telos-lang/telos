# Implementation ownership map

This file is the concrete code-navigation map for the matching program. Paths are repository-relative.

## 1. Syntax / AST

### Primary files

- `telos-ast/src/ast.rs`
  - `Pattern`
  - `VariantPattern`
  - `VariantPatternMode`
  - `MatchExpr`, `MatchArm`, `MatchArmBody`
- `telos-ast/src/parser.rs`
  - `parse_pattern`
  - `parse_or_pattern`
  - `parse_pattern_atom`
  - `parse_identifier_or_variant_pattern`
  - Tuple/List/Record/Map pattern helpers
  - match-arm parsing
- `telos-ast/src/structural_hash.rs`
  - every new pattern AST node must participate
- tests:
  - `telos-ast/tests/parser.rs`
  - `telos-ast/tests/match_patterns.rs`

### C1 expected touchpoints

Add a type-pattern AST form for `name is T`. Reuse the existing type-test target syntax/representation rather than encoding the RHS as a string or an arbitrary method call.

### C3 expected touchpoints

Product-pattern spelling was ratified 2026-12-01. Prefer an unresolved constructor/product source form that remains syntax-only; semantic analysis decides Product versus Variant by canonical owner identity.

## 2. Semantic pattern model

### Primary files

- `telos-semantic/src/match_semantics.rs`
  - `PatternResolution`
  - `MatchResolution`
  - `MatchArmResolution`
  - `PatternSiteResolution`
  - binding/proof/witness/space products
- `telos-semantic/src/checker/pattern.rs`
  - recursive pattern resolution
  - contextual singleton resolution
  - or-binding joins
  - variant candidate resolution
  - conversion to coverage patterns
  - blocked-reason propagation
- `telos-semantic/src/checker/expression.rs`
  - `synthesize_match_expr`
  - `if let` / `while let`
  - branch result joins and flow facts
- `telos-semantic/src/checker/statement.rs`
  - declaration pattern validation/binding
  - `for` pattern-site analysis

### C1 design rule

Do not duplicate type-test semantics inside `checker/pattern.rs`. Factor/reuse checker-owned operations from `checker/type_test.rs` so expression tests and pattern tests share:

- target formation;
- membership proof;
- runtime evidence selection;
- diagnostic policy;
- dependency-phase upgrades.

A pattern-specific wrapper may change the result shape (binding/refinement/coverage), not the underlying membership relation.

### C3 design rule

Add a dedicated resolved Product pattern form. Do not extend `ResolvedVariantPattern` with “product-like” candidates.

## 3. Type-test authority

Primary file: `telos-semantic/src/checker/type_test.rs`.

Reusable products already exist:

- `TypeTestAnalysis`
- `TypeTestClassification`
- `TypeTestRuntimeEvidence`
- static membership proof machinery
- runtime evidence construction
- trusted flow predicate integration

C1 should factor an internal API usable from both `Expr::TypeTest` and Pattern::TypeTest. The factoring should avoid creating a fake `TypeTestExpr` solely to reuse code.

Recommended conceptual split:

```text
form_type_test_target(...)
classify_membership(subject, target, site...)
publish_expression_type_test(...)        // expression-only
resolve_pattern_type_test(...)           // pattern-only
```

Exact Rust names may differ, but semantic ownership should follow this separation.

## 4. Coverage engine

Primary files:

- `telos-semantic/src/checker/coverage/pattern.rs`
- `telos-semantic/src/checker/coverage/usefulness.rs`
- coverage module support types
- conversion from `PatternResolution` in `checker/pattern.rs`

Current coverage constructors:

- Wildcard
- Char
- Variant
- Or
- Tuple
- List
- opaque Record predicate
- opaque Map predicate

C1 adds a certified membership/type-space constructor or equivalent decomposition path.

C3 adds Product only if it can be represented without leaking inaccessible structure.

Do not bolt special-case exhaustiveness logic into `synthesize_match_expr`; all forms must flow through the coverage engine.

## 5. Static evaluation

Primary file: `telos-semantic/src/static_eval/pattern.rs`.

Required closures:

- C1: TypeTest static membership.
- C2: Map semantics; List rest materialization/recursive child match.
- C3: dedicated `StaticValueData::Data` Product path; remove Product-via-Variant conflation.

Related static-value owners:

- `telos-semantic/src/static_value/*`
- static evaluation budget/cancellation modules.

Any new scan/materialization must charge fuel and honor cancellation.

## 6. Semantic persistence

Expected touchpoints for every new `PatternResolution` variant:

- `telos-semantic/src/types/proof.rs`
- `telos-semantic/src/artifact/export/proof.rs`
- `telos-semantic/src/artifact/import/proof.rs`
- `telos-semantic/src/artifact/roots.rs`
- `telos-semantic/src/db/fingerprint.rs`
- `telos-semantic/src/phase_evidence.rs`
- `telos-semantic/src/static_callable.rs`
- static body/definition products as discovered by exhaustive compiler errors/search
- wire/schema crate(s) used by proof artifact serialization

Use compiler exhaustiveness after adding an enum variant as an inventory aid, but do not assume compile errors enumerate every semantic consumer; retain a source search checklist.

## 7. Semantic-to-core projection

Primary file: `telos-core/src/modules/semantic_lowering.rs`.

Current executable products:

- `ExecutablePattern`
- `ExecutableMatchArm`
- `MatchLoweringSpec`
- `PatternSiteLoweringSpec`

Current invariant: `project_match_resolution` rejects any match whose semantic exhaustiveness is not Proven.

C1 adds executable TypeTest evidence.

C3 adds executable Product projection information.

The projection layer must never call semantic search/resolution APIs to rediscover identity.

## 8. Runtime compiler

Primary files:

- `telos-core/src/compiler/lib/patterns.rs`
  - `setup_pattern_frame`
  - `count_pattern_temp_depth`
  - `emit_executable_pattern`
  - declaration destructuring path
- `telos-core/src/compiler/lib/match_expr.rs`
  - match scrutinee once
  - per-arm staged frame
  - virtual Variant optimization
  - invariant-failure trap
- `telos-core/src/compiler/lib/expr.rs`
  - `if let` / `while let` executable pattern sites
- `telos-core/src/compiler/lib/loops.rs`
  - `for` lane pattern execution
  - current mismatch behavior: explicit runtime raise
- `telos-core/src/compiler/lib/product_opt.rs`
  - virtual product/scalar replacement interactions
- `telos-core/src/compiler/lib/error.rs`
  - missing/invalid lowering diagnostics

### Runtime design requirements

- new forms use the existing staged-binding frame;
- failure jumps remain local until whole-pattern success;
- TypeTest invokes certified membership runtime machinery, not selector send;
- Product uses representation-aware logical projection, not user getters;
- virtual-product optimizations may gain TypeTest/Product cases only after generic executable behavior is correct.

## 9. Runtime membership

Primary file: `telos-core/src/typing/membership.rs`.

The pattern compiler should consume the same runtime evidence/plan representation already projected for ordinary type tests. Do not call the broad reflected membership API merely because it exists if the certified type-test lowering has a narrower authoritative entry point.

C1 should identify and reuse/factor the exact lowering path used by `Expr::TypeTest`.

## 10. Diagnostics

Primary registry: `telos-semantic/src/diagnostic.rs`.

Existing matching codes include:

- `match.non_exhaustive`
- `match.arm_redundant`
- `match.pattern.or_binding_mismatch`
- `match.pattern.or_redundant`
- `match.pattern.impossible`
- `match.analysis.blocked`
- `declaration.pattern_refutable`

Existing type-test codes include invalid target, unresolved subject, missing runtime evidence, erased specialization, structural-test unavailable, constant-test warnings, and blocked proof.

C1 should reuse the type-test diagnostic family where the failure is fundamentally target/evidence formation, and matching diagnostics where the failure is pattern-space/arm structure. Avoid two codes for the same semantic defect.

C3 will likely require new product-pattern diagnostics for inaccessible or slot-only components; names should be added only once the product source form is ratified.

## 11. Tooling

Primary file: `telos-semantic/src/tooling/patterns.rs`.

Current products:

- completion candidates;
- missing-case edit plans;
- Generate Match plans.

Current weaknesses worth addressing in C4:

- Tuple witness formatting is placeholder-like;
- List witness formatting emits `[...]`, which is not the live list-rest pattern spelling;
- witness rendering is detached from richer authority/type context.

Tooling improvements should be driven by semantic witness structure and canonical syntax helpers, not ad hoc strings.

## 12. Test ownership

Minimum focused suites:

- AST/parser: `telos-ast/tests/parser.rs`, `match_patterns.rs`
- semantic pattern/coverage integration: existing `telos-semantic/tests/semantic/**`
- artifact/incremental: semantic artifact + incremental suites
- runtime: `telos-core/tests/core/language/**`, compiler/execution suites
- static evaluation: semantic static definition/callable tests
- source integration: server/example fixtures where matching is exercised

Each checkpoint file defines its narrower required tests.
