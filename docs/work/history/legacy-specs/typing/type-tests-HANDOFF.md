# Type tests (`is`) — implementation handoff

> **Historical, non-authoritative migration material.** Retired on 2026-11-30; not a current implementation or semantic specification. Consult docs/spec for current owners.

> **Historical handoff:** Its interim legacy-surface decision below is superseded by
> [TDR-0103](../../../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md).
> The final contract has no runtime `Object.is(_)` or `Object.is!(_)` Method and no
> selector send for semantic membership. Remaining call-site/bootstrap migration is
> tracked by the P5 implementation plan.

Status as of 2026-10-28, base `ff7d5312b`. Everything below is **uncommitted** in the main checkout. The tree does **not** compile yet: `telos-ast`, `telos-compiler-artifact`, and `telos-semantic` pass `cargo check`; `telos-core` fails (details in "Remaining work", step 1). Do not commit until `cargo check --workspace` is green.

Normative spec: [type-tests.md](../../../../spec/lang/typing/type-tests.md) (still untracked; commit it together with the implementation).

## Decisions taken

1. **Dedicated AST node.** `x is T` / `x is not T` parse to `Expr::TypeTest(TypeTestExpr { subject, target: TypeAnnotation, negated, op_range, range })`. The right side goes through `parse_type_form`, never `parse_binary`. `is not` is a flag on the node, not a wrapping `Unary(Not)`.
2. **`is!` is rejected at parse time.** `x is! T` gives `SyntaxErrorKind::LegacyStrictTypeTest`, code `type-test.legacy-is-bang`. A chained `a is B is C` gives `SyntaxErrorKind::ChainedTypeTest`, code `type-test.chained`. The candidate-membership forms (`is in`, `is! in`, `is not in`, `is! not in`, i.e. `Expr::IsMembership`) are owned by a different spec and are left untouched.
3. **Semantic product in a side table.** `telos-semantic/src/checker/type_test.rs` defines `TypeTestAnalysis`, `TypeTestClassification { ProvenTrue, ProvenFalse, Runtime(TypeTestRuntimeEvidence) }` and `TypeTestRuntimeEvidence::NominalAncestry { classes: Box<[DeclarationId]> }`. These are stored in `CheckingContext::type_tests` and then in `CallableAnalysis::type_tests`, both of type `TypeTestAnalysisIndex = AnalysisMap<ExpressionId, TypeTestAnalysis>`. This follows the `known_invalid_positional_expansions` pattern. Flow probes run in child contexts, so discarded speculation never reaches the index.
4. **Classification (spec §5–§6).**
   - The target is formed with `ctx.resolve_type_form`, and its kind must be `Type`.
   - A `Dynamic` target is an error: `type-test.dynamic-target`.
   - An `Unknown` subject that has no prior cause is an error: `type-test.unresolved-subject-type`.
   - The decision order is: proven subtype `S <: T`, then `ProvenTrue`; disjointness proof (`prove_disjoint`), then `ProvenFalse`; otherwise a runtime plan or an evidence-specific error.
   - Blocked, cancelled, budget-exceeded, or internal-failure relation outcomes produce `type-test.proof-blocked`.
   - `always-true` and `always-false` are **warnings**.
   - A failed subtype proof never counts as disjointness.
5. **Disjointness rule.** `prove_disjoint` handles `Never` and decomposes unions member-wise. Otherwise two types are disjoint only when both nominal origins are runtime classes and neither is a subclass of the other. This relies on single inheritance. `is_runtime_class(decl)` means `decl == Object || hierarchy.superclass(decl).is_some()`; that is how traits are excluded. The handoff assumed a `pattern_space.rs` subsystem; it **does not exist on main**, so this local proof stands in for it.
6. **Runtime plan scope (minimum sound release, spec §27).**
   - Supported: non-generic nominal classes, plus unions of them (target members already disjoint from the subject are dropped first).
   - Rejected with their own diagnostics:
     - `Applied` targets: `erased-specialization`.
     - Parameter, Self, or projection targets: `missing-type-witness`.
     - Tuple, Record, or Callable targets: `structural-test-unavailable`.
     - Anything else: `runtime-test-unavailable`.
   - There is no `Any` type in the language today. `Object` already acts as the top type for classes, so `x is Object` is proven true. No `Any` class was invented.
7. **Flow.**
   - `extract_trusted_predicate` first calls `type_test::trusted_type_test_predicate`, which looks up the certified `TypeTestAnalysis` by source range.
   - `IsInstance` / `IsNotInstance` are no longer produced from method calls. The `"is" | "is!"` shape and `is_canonical_type_test` were removed.
   - In `transfer.rs`, positive refinement under `AuthoritativeObservation` now behaves as follows:
     - A `Dynamic` binding gains an established fact while its declared contract stays `Dynamic`.
     - A non-subtype, non-disjoint prior refines to the target instead of producing a false `Contradiction`.
     - Union members are intersected member-wise.
   - `DerivedFilter` (equality) keeps its old conservative behaviour, except that it no longer contradicts without a disjointness proof.
8. **Artifact transport.**
   - New wire family `CallableTypeTestV1` plus `CallableTypeTestClassificationV1` in `telos-compiler-artifact/src/semantic/world.rs`. It is added to both callable-analysis record structs and covers the ordering, limit, row-count, and type validation.
   - Export and import live in `telos-semantic/src/artifact/{export,import}.rs`.
   - Type roots are in `roots.rs`. The incremental fingerprint is `hash_type_tests` in `db/fingerprint.rs`.
   - `artifacts/universe.telosc` will go stale; the artifact store rebuilds it automatically (see `.cargo/config.toml`).
9. **Lowering.**
   - `telos-core/src/modules/semantic_lowering.rs` has `TypeTestLoweringSpec { negated, operation }` with `TypeTestLoweringOperation::{Constant(bool), NominalAncestry { classes }}`.
   - `ModuleLoweringSemantics::type_tests: BTreeMap<SourceRange, TypeTestLoweringSpec>` is filled by `project_type_test`, a pure representation change.
   - `ProjectionError::AmbiguousTypeTest` is raised when two specs at one range disagree.
   - `Constant` holds the observed result after negation.
10. **Runtime engine.** `telos-core/src/typing/membership.rs::value_in_class_ancestry(vm, value, class)` walks the class chain with no dispatch. It is the single relation that compiled `is` (and later reflection) must share.
11. **Historical legacy surface (superseded).** At the time of this handoff, `Object.is` / `Object.is!` and their bootstrap surfaces were kept as ordinary methods. TDR-0103 retires those methods; the current bootstrap and legacy call sites remain migration work and do not define the language contract.

## Remaining work (in order)

1. **Get `telos-core` compiling.**
   - Register `pub mod membership;` in `telos-core/src/typing/mod.rs`. Fix its import to `use crate::heap::ClassId;`; `crate::class::ClassId` is wrong.
   - Add the opcode `TypeTestClasses { count: u16, negated: bool }`. Stack effect: `[subject, class_1..class_count]` becomes `Bool`. Touch these places:
     - `telos-core/src/bytecode.rs`: name table entry, enum variant with docs, `index() => 128`, and `VARIANTS = 129`.
     - `telos-compiler-artifact/src/executable/instruction.rs`: `129 => TypeTestClasses => Fallthrough { count: u16 => Count, negated: bool => Flag }`.
     - `telos-core/src/artifact/instruction.rs`: both directions.
     - `telos-core/src/artifact/validate.rs`: `require_stack_values(count + 1)` and `linear(count + 1, 1)`.
     - `telos-core/src/vm/dispatch.rs`: pop the classes and the subject, push `Value` bool of any-match XOR `negated`. A non-class operand is `RuntimeError::Internal`.
     - Possibly opcode stats and disassembler matches as well; the compiler will point at them.
   - In `telos-core/src/compiler/lib/expr.rs`, add an `Expr::TypeTest(test)` arm in `compile_non_binary_expr_want`:
     - Look up `self.lowering()?.type_tests.get(&test.range)`. If lowering is present but the spec is missing, fail with a new `CompilerError::MissingTypeTestLowering(SourceRange)` in `compiler/lib/error.rs`.
     - `Constant(b)`: `compile_expr(subject)`, `Pop`, then `True` or `False`. The subject is still evaluated (spec §7).
     - `NominalAncestry`: `compile_expr(subject)`, then `emit_declaration_class_reference(decl, range)` for each class, then `TypeTestClasses`.
     - Never compile `test.target` as a value.
     - Decide what to do when no lowering exists at all. The recommendation is to error, not to fall back to `is` dispatch.
   - In `telos-core/src/modules/compile.rs` (the runtime-requirement planner that currently builds `contextual_receiver_requirements`), add a `RuntimeDependencyRequirement` for each `NominalAncestry` class owned by another module. Use producer `RuntimeRequirementProducer::CompilerGeneratedRead` and model it on `contextual_receiver_read_requirement`. Without this, a finalized link can miss the class read.
2. **Fix the test-only struct literals.** `cargo check --workspace --tests` will flag every `CallableAnalysis { .. }` and `CallableAnalysisRecordV1/V2 { .. }` literal that now lacks `type_tests`. Known places:
   - `telos-semantic/src/artifact/{export,import,roots,compatibility_tests}.rs`
   - `telos-semantic/src/source_index/mod.rs`
   - `telos-semantic/tests/semantic/**`
   - `telos-compiler-artifact/tests/*`
3. **Smoke tests**, using the `telos` CLI or a core test. Each case must hold:
   - `dog is Animal` returns true when `Dog` subclasses `Animal`.
   - A user class that overrides `is(_)` cannot change the result or the refinement.
   - `sideEffect() is Object` evaluates `sideEffect()` exactly once.
   - `x is List<Int>` gives `type-test.erased-specialization`.
   - `x is List` gives `type-test.invalid-target-kind`.
   - `x is! T` gives `type-test.legacy-is-bang`.
   - `if v is Dog { v.bark() }` type-checks when `v: Dynamic`.
   - `x: Animal | Int` with `x is Dog` narrows to `Dog` and does not report a contradiction.
   - Also check that `if x is Dog {` does not make the type-form parser swallow `{`.
4. **Fix the corpus.** Run `scripts/test.sh core` and `scripts/test.sh lang` and expect fallout:
   - Tests that assert `Object.is` dispatch or `is!` semantics.
   - Golden files that pick up new always-true warnings.
   - Universe and telogue sources that use `is` against generic or unsaturated types; check `term.raw is LogicList` and `error is LogicResourceError`.
   - Error fixtures belong in the negative lane (see memory `telos-golden-test-lanes`).
   - Add parser tests to `telos-ast/tests/parser.rs`, replacing the old `MethodCall("is")` expectations.
5. **Source/artifact parity check.** Compile a module that uses `is` and round-trip it through `.telosc`; the lowering must be identical. The `universe.telosc` rebuild must succeed.
6. **Spec and status updates.** Not done yet:
   - Add an implementation-status note to [type-tests.md](../../../../spec/lang/typing/type-tests.md) listing what is supported and what is deferred.
   - Update the reflection doc ([runtime-reflection.md](../../../../spec/lang/reflection/runtime-typing.md)) to say reflection must share `typing::membership`.
   - Note in [the object-model spec](../../__unstructured__/spec/current/object-model.md) that `Object.is` is ordinary behaviour.
7. **Deferred slices.** These match handoff slices T5 to T8; the rule for each is either a sound runtime plan or a compile error.
   - Exact-case and generic data cases: variant identity plus specialization evidence. Today the static path works through `ExactCase` subtyping, and the runtime path is rejected.
   - Applied generics and symbolic `T` that carry real runtime evidence: reuse `RuntimeTypeRecipe` and the runtime type environments, and add a `TypeTestRuntimeEvidence` variant for them.
   - Tuple, record, and callable membership from trusted product or signature metadata, never by probing getters.
   - Projection normalization before classification (`types::projection::normalize_type`).
   - A shared reflection adapter over `typing::membership` that keeps its capability check.
   - Removing or renaming `Object.is` / `is!` in Universe (handoff slice T9).
   - Exception `catch` matching in `vm/control.rs` still dispatches `error_val.is(class_val)` by selector. Move it to `value_in_class_ancestry` as well.

## Gates before commit

```bash
cargo check --workspace --tests
scripts/test.sh ast
scripts/test.sh core
scripts/test.sh lang
```

Commit per green checkpoint. Stage only the files listed in this handoff, never `git add -A`, because concurrent sessions may share this checkout. Do not run `cargo fmt`.
