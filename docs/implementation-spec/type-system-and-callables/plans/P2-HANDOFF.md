> **SUPERSEDED (2026-10-31):** read `../HANDOFF-P5.1-continuation.md` first; this file predates later work.

# P2 handoff — static data and the `const` contract

Date: 2026-10-30. Branch: `main`, uncommitted, same worktree. Plan:
[P2-static-data-and-const.md](P2-static-data-and-const.md). Ledger:
[implementation-state.md](../implementation-state.md) §2, §3, §8.

## 0. Read first

- **Nothing is committed.** The worktree also holds other sessions' uncommitted edits
  (docs, `packages/universe/**`, `telos-core/src/compiler/lib/expr.rs` NullaryVariant arm,
  `static_constant.rs` NullaryVariant deferral, `checker/context.rs`, `static_eval/machine.rs`
  `Expr::AssociatedLookup`, `telos-type-meta/src/validate.rs`). Preserve them. Do not run
  `cargo fmt` (it rewrites ~200 files). Use `-j 4`, `RUST_TEST_THREADS=2`.
- **The Universe does not build in this tree.** The uncommitted `packages/universe/src/object/object.telos`
  declares `intrinsic is<B>(_ target: Testable<B>) -> Bool` with no body. The runtime compiler
  rejects it: `class.declaration_requires_implementation: member 'is' has no body and is not native`.
  Every test that loads the Universe (`VM::new()`, corpus, `telos` CLI) fails on this,
  including tests that predate P2. The failing tests also try to refresh the tracked
  `artifacts/universe.telosc` (schema 14 vs expected 15). This belongs to the P5/TDR-0103
  work, not P2. Until it is fixed, verify at the `telos-semantic` level only.
- **Phase 7 (T7–T15) is blocked** on P3 and P5 (both NOT_STARTED). Do not start it.

## 1. User decisions in this session

1. Scope: phase 2b, T4 first, then the T2/T3/T5 store refactor.
2. **T2 design: embedded pair.** `TypeStore` owns its paired `StaticValueStore`.
   `StaticArgument::Value(StaticValueId)` and `TypeData::Exact(StaticValueId)` refer to values
   in that embedded store. A value from another store is imported canonically, not rejected.
   This deliberately departs from plan §5.1 (separate stores and `SemanticStorePairId`
   lineage checks) and from AD-2 as written. **Pending:** amend P2 §5.1 and README AD-2,
   and the §4 invariant "Type and static-value stores are paired at construction…"
   in implementation-state.md, to describe the embedded pair. No pair id is needed,
   because the pairing is structural.

## 2. Done (compiles: `cargo check --workspace` clean, no warnings)

### T4 (partial)

- `telos-semantic/src/materialization.rs`: `MaterializationDescriptor::Variant { variant, payload }`
  plus `MaterializationCapability::Variant`. A variant with fields becomes `Variant` when every
  field is materializable, and `DeferredStructural(Variant)` otherwise.
- `telos-core/src/modules/static_constant.rs`: runtime materialization through
  `construct_variant_value`, so `Option` gives the immediate `Some` encoding.
  `descriptor_variants_registered` and `descriptor_names_variant` generalize the existing
  NullaryVariant deferral: materialization waits until the enum is registered and then
  happens lazily in `resolve_static_constant`. New unit test
  `option_variant_constants_materialize_as_immediates`, **unrun** (Universe blocker).
- `telos-core/src/compiler/lib/expr.rs`: the `Variant` arm embeds the shared owner value
  when the enum is already registered. Otherwise `emit_static_descriptor` rebuilds the value
  at the load site (push payload, then `ConstructVariant`). Known gap: for a user enum
  declared in the same module, every load builds a fresh instance, so `===` identity is not
  shared (TDR-0098 §2 says one instance per constant). A proper fix needs a lazy
  `LoadStaticConstant` bytecode, which touches the portable instruction table in
  `telos-compiler-artifact/src/executable/instruction.rs`, `artifact/instruction.rs`,
  `artifact/validate.rs`, `bytecode.rs`, and `disasm.rs`.
- Corpus: `#[test] fn static_data()` in `telos-core/tests/core/language/corpus.rs`, plus
  fixtures in `telos-core/tests/fixtures/language/static-data/` (nullary variant, Option
  immediates, payload variant, `Dynamic` boundary). **Unrun.** The `.expected` files are
  inferred from similar fixtures; `static_data_dynamic_boundary` assumes `Boundary` is in
  scope for user modules.
- Not done in T4: **data products** (`StaticValueData::Data`) still become
  `DeferredStructural(Data)`. Lowering one needs a `DataConstructionLoweringSpec` with a
  runtime type recipe (see `build_data_construction_spec` in `semantic_lowering.rs:917`).
  The T4 test `const k = Kind::Arrow(...)` reduces is not written.

### T2 Step A (additive; no producers yet)

- `types/store.rs`: field `values: StaticValueStore` (initialized in `new`/`from_frozen`;
  clones and forks copy it), `TypeData::Exact(StaticValueId)` (last variant),
  `StaticArgument::Value(StaticValueId)` (last variant), and these APIs: `values()`,
  `value_data`, `value_argument(source, ref)`, `exact(source, ref)`, `int_argument(n)`,
  `int_argument_value(arg)` (reads both `Value` and legacy `ConstInt`),
  `value_classifier(id)`, and `format_value(id)`. `format_type` renders value arguments
  and `exact(v)`.
- `static_value/store.rs`: `import_value(source, ref)` copies scalars, `Type`, tuples, data,
  and variants. Sequences, records, and packs return the new error
  `StaticValueStoreError::NotATypeArgument`.
- `types/fits.rs`: `value_fits` fits `Value` arguments against classifiers. Type-level values
  are fitted as terms; other values through `value_classifier` and `is_subtype`.
- `static_value/membership.rs` (new, `#![deny(missing_docs)]`): `static_value_in_type`,
  `StaticMembership`, `StaticMembershipTables`, 2 passing unit tests. Not yet aware of
  `Exact` or `Value`.
- `InferenceStaticArgument::Value(StaticValueId)` and
  `StablePresentationStaticArgument::Value(Box<str>)` were added.
- About 75 exhaustive-match sites were patched mechanically. Most treat `Value` as a leaf
  next to `DynamicType`, and `Exact` as a leaf next to `ConstInt`.

## 3. Audit before Step B (dormant now, wrong once producers exist)

These merged arms treat a value argument like `Dynamic` or like a type. Give each its own arm:

| Site | Current | Needed |
|---|---|---|
| `checker/call.rs:3816`, `telos-core/src/modules/compile.rs:136` | `Value(_) => instantiation.bind_dynamic(param)` | bind the value (instantiation needs a value binding) |
| `checker/call.rs:4269` | `Value(_) => parameter_kind == KindId::TYPE` | fit against the parameter classifier |
| `types/store.rs:1591`, `types/annotation.rs:907`, `types/artifact.rs:2708`, `metadata/export.rs:584`, `telos-core/src/modules/compile.rs:84` | `Value(_) => KindId::TYPE` (kind of argument) | values have a classifier, not a kind; use `value_classifier` / `fits` |
| `api_surface.rs:617` | `Value(_)` renders as Dynamic token | render with `format_value` |
| `checker/associated.rs:1032`, `checker/expression.rs:2697/2784`, `checker/inference.rs:5434/5447` | merged with `DynamicType` | check each |
| `types/artifact.rs` (`TypeData::Exact`, `StaticArgument::Value`), `artifact/export.rs:~2623`, `metadata/export.rs` (`Exact`, `Value`) | return codec / `NonExportableForm` errors | T5 codecs |
| `conformance_identity.rs` (`Exact`, `Value`) | hash `format_value` text | hash a stable value fingerprint (Type values must hash through `self.ty`) |

Find every patched site with:
`git diff -U0 -- telos-semantic/src telos-core/src | grep -n 'Value(_)\|Exact(_)'`.

## 4. Remaining T2 work (Step B onward)

1. **Producers.** Change `TypeStore::const_int` callers (21) and
   `annotation.rs::resolve_static_generic_value` (`annotation.rs:615`; result wrapped as
   `StaticArgument::Term` at `annotation.rs:~3392`) to produce `int_argument` /
   `StaticArgument::Value`. Change `StaticData` producers (type-data constructions) to
   `StaticValueData::Data`/`Variant` values imported via `value_argument`.
2. **Readers.** Every `TypeData::ConstInt` reader listed by
   `rg -n 'TypeData::ConstInt' telos-semantic/src telos-core/src` must read
   `StaticArgument::Value` instead, mostly through `int_argument_value`. Hot ones:
   `static_value/store.rs:~845` (Vector extent), `static_eval/machine.rs:2870`, `:5892`,
   `checker/annotation_elaboration.rs:96`, `:237`, `checker/sequence_literal.rs:303`,
   `types/projection.rs:1118`, `member_projection.rs:192`, `types/annotation.rs:4228`.
3. **Substitution and inference.** A value parameter `N: Int` bound to `3` must substitute
   `Applied { args: [Term(Parameter N)] }` into `[Value(3)]`. Recommended approach: add value
   bindings next to `TypeSubstitution.bindings` (`types/substitution.rs:18`), produced where
   inference unifies `Applied` arguments (`checker/inference.rs`), and consumed in the
   `.map(|argument| match argument …)` arms of substitution and instantiation.
4. **Delete** `ConstInt`, `StaticData`, `StaticDomainForm`, `KindData::StaticDomain`,
   `StaticDomainData`, `AlgebraicStaticTerm`, `AlgebraicStaticConstructor*`,
   `StaticDataFormationError`, the `TypeStore` static-domain fields and frozen-prefix fields,
   `legacy_term_classifier` (`fits.rs:127`), and `StaticValueData::StaticTerm`, along with
   errors `NonProperType` and `ProperTypeAsStaticTerm` (P2 §5.1). G4 absence gate:
   `rg -n 'ConstInt|StaticData\(|StaticDomainData|AlgebraicStaticTerm|KindData::StaticDomain|StaticTerm\(|StaticDomainRef' telos-semantic/src telos-type-meta/src telos-core/src telos-compiler-artifact/src`
   must print nothing.
5. **Tests from plan T2:** `size_of::<StaticArgument>() == 8`; `Vector<Float, 3>` interned
   twice gives one `TypeId`; `exact(3) <: Int`; membership table tests for every §5.1 rule
   (extend `membership.rs` for `Exact`); T0250–T0258, T0261.
6. **Then T3** (retire `type data`: `parser.rs:1538`, `:4639`, `:4844`, `:7047`;
   `AlgebraicPhase` users listed by `rg -n AlgebraicPhase`; migrate the 6 `.telos` and 12
   Rust test files from plan §4; add `data.retired-type-data` and fixture
   `compile-errors/type_data_retired.telos`).
7. **Then T5** (metadata, type-graph, and static-value codecs carry the embedded value graph;
   `FrozenTypeStorePrefix` gains a frozen value prefix; schema bumps per plan §8; readers
   reject the old schema). Then T6.
8. **Parser rules 1 and 3** of plan §5.4 (`is_value_generic_argument_ahead`, `parser.rs:2393`)
   land with step 1, since value arguments only become values once producers emit `Value`.
9. **T1 spec gaps** SG-P2-1…5 (plan §11) are still open. `static.non-static-construction` is
   effectively unreachable today, because `data` constructors have no user bodies.

## 5. Verification commands

```bash
cargo check -j 4 --workspace
RUST_TEST_THREADS=2 cargo test -j 4 -p telos-semantic --lib -- types::fits static_value::membership
RUST_TEST_THREADS=2 cargo test -j 4 -p telos-core --lib static_constant        # needs a buildable Universe
RUST_TEST_THREADS=2 cargo test -j 4 -p telos-core --test language-corpus static_data  # needs a buildable Universe
```

State at handoff: `cargo check -j 4 --workspace --tests` is clean with no warnings, and the
`fits` and `membership` unit tests pass (5/5). Nothing that loads the Universe has run.
