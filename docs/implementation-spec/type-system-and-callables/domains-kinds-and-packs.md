# Domains, kinds, and packs: implementation draft

**Status:** Draft  
**Implements:** [TDR-0095](../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0101](../../decisions/accepted/0101-classifiers-are-proper-types.md)  
**Normative owners:** [Type-Level and Static Domains](../../spec/lang/typing/type-level-domains.md), [`type.kind`](../../spec/lang/typing/type/type.kind.md) (T0050–T0069), [Generic Constraints §5](../../spec/lang/typing/generic-constraints.md)

## 1. Initial implementation audit

This table records the repository state when this draft was written. It is a historical
baseline, not a claim about the current checkout; use the P1 plan and
[implementation state](implementation-state.md) for the live implementation status.

| Concern | Today | Location |
|---|---|---|
| Kind store | `KindData { Type, RecordRow, TypePack, LabeledTypePack, CompleteTypePack, Arrow { parameters: Box<[KindId]>, result: KindId }, StaticDomain(StaticDomainId) }` | [`telos-semantic/src/types/kind.rs:6`](../../../telos-semantic/src/types/kind.rs) |
| Domain split | `StaticValueDomain { Kind(KindId), ValueType(TypeId) }`: the right shape, but internal only and unused by arrow parameters | [`telos-semantic/src/static_domain.rs:14`](../../../telos-semantic/src/static_domain.rs) |
| Builtin `Type` | resolved by spelling | [`static_domain.rs:129`](../../../telos-semantic/src/static_domain.rs) |
| Builtin `Never`, `Dynamic` | resolved by spelling | [`telos-semantic/src/types/annotation.rs:1237`](../../../telos-semantic/src/types/annotation.rs), `:1256`, `:2724`, `:2736` |
| Spelling in the parser | `Never`, `Dynamic` become dedicated AST nodes and `Any` is rejected by spelling; kind names are matched by spelling in `parse_kind_expression` and `looks_like_kind_expression` | [`telos-ast/src/parser.rs:3325`](../../../telos-ast/src/parser.rs) (`:3331`, `:3349`), `:2976`–`:2992`, `:6454`; [`telos-ast/src/ast.rs:1372`](../../../telos-ast/src/ast.rs) (`StaticDomainSyntax::annotation_to_kind`) |
| Spelling in declaration tables | `TypePack`/`LabeledTypePack`/`CompleteTypePack`/`RecordFields` mapped to kind ids by module and name | [`telos-semantic/src/declarations.rs:906`](../../../telos-semantic/src/declarations.rs) |
| Spelling in the runtime | `class(vm, "Type")` looks up the Universe `Type` class by name | [`telos-core/src/primitive/typing.rs:361`](../../../telos-core/src/primitive/typing.rs) (and `:782`, `:918`–`:1028`) |
| Intersections | no `TypeData::Intersection` node exists; `TypeStore::union` sorts by store-local `TypeId` | [`telos-semantic/src/types/store.rs:2278`](../../../telos-semantic/src/types/store.rs) |
| Static terms in the type store | `TypeData::ConstInt`, `TypeData::StaticData(AlgebraicStaticTerm)`, `StaticDomainData { ConstInt, Nominal, Associated }`, `StaticArgument { Term(TypeId), RecordRow(RecordRowId), DynamicType }` | [`telos-semantic/src/types/store.rs`](../../../telos-semantic/src/types/store.rs) (around lines 270–340) |
| Metadata mirror | `KindNode` mirrors `KindData`; `KindNodeEntry` carries `structural_fingerprint: Fingerprint128` | [`telos-type-meta/src/kind.rs:24`](../../../telos-type-meta/src/kind.rs) |
| Surface kinds | `KindSyntax { Type, RecordRow, RecordFields, TypePack, LabeledTypePack, CompleteTypePack, StaticDomain { form }, Arrow, Grouped, Invalid }` | [`telos-ast/src/ast.rs:1306`](../../../telos-ast/src/ast.rs) |
| `->` | `A -> B` without parentheses parses as a callable type | [`telos-ast/src/parser.rs:2063`](../../../telos-ast/src/parser.rs) (`parse_callable_type`) |
| Facades | `intrinsic type data TypePack/LabeledTypePack/CompleteTypePack` and `impl<***Es: CompleteTypePack> Tuple<***Es>` | [`packages/universe/src/collections/tuple.telos`](../../../packages/universe/src/collections/tuple.telos) |
| | `type PositionalTypePackView = PositionalPackView<Dynamic>`; `impl<***Es: CompleteTypePack> Pack<***Es>` | [`collections/pack.telos`](../../../packages/universe/src/collections/pack.telos) |
| | `intrinsic type data RecordFields`; `impl<**Fs: RecordFields> Record<**Fs>` | [`collections/record.telos`](../../../packages/universe/src/collections/record.telos) |
| | `class KindDescriptor`, `class AtomicKind`, `class FunctionKind`, `class Type is AtomicKind` | [`reflection/typing/kind.telos`](../../../packages/universe/src/reflection/typing/kind.telos) |
| | `class TupleIterator<***Es: CompleteTypePack>` and its two conformance `impl`s | [`collections/tuple.telos:243`](../../../packages/universe/src/collections/tuple.telos) (`:269`, `:273`) |

Finding: most of TDR-0095 surfaces distinctions the semantic core already makes internally (`StaticValueDomain`). The removals are C3-era encodings that existed because types were not values. Under TDR-0101 the internal split stays internal: the source-level classifier is a `TypeId`.

## 2. Target data model

```rust
/// Canonical kind (interned). Parameters and results are classifier types.
pub enum KindData {
    Type,
    Row { field: TypeId },
    Arrow { parameters: Box<[ParameterClassifier]>, result: TypeId },
    /// Earlier arrow parameter classified by `Kind` (de Bruijn level).
    Bound { level: u32 },
}

pub struct ParameterClassifier {
    pub mode: BinderMode,     // Single | Positional | Labeled | Complete | Fields
    pub element: TypeId,
}

/// Internal split derived from a classifier; never a source-level value.
pub enum StaticValueDomain {
    Kind(KindId),       // classifier normalizes to TypeForm<k>
    ValueType(TypeId),  // any other classifier
}
```

- A classifier is a `TypeId`. `TypeStore::split_classifier(t: TypeId) -> StaticValueDomain` derives the internal split: `TypeForm<k>` gives `Kind(k)`, anything else gives `ValueType(t)`. A symbolic `t` stays `ValueType(t)` until substitution; the split is a query, not a canonicalizing constructor, so no source-visible value changes shape.
- `StaticValueDomain` keeps its current shape and becomes derived. Call sites that build it from syntax build a classifier `TypeId` instead and call `split_classifier`.
- `KindData::StaticDomain` disappears. `StaticDomainData::ConstInt` becomes the classifier `Int`, and `Nominal { declaration }` becomes the classifier of that data type.
- `KindData::{TypePack, LabeledTypePack, CompleteTypePack, RecordRow}` disappear. Binders compute `PositionalPack<element>` and similar (§4). Records use `Row { field }`.
- `BoundType<L>` is an applied intrinsic type with a static `Int` argument. `Kind::Bound` and `BoundType` are valid only inside an arrow's parameters and result; elaboration reports `domain.unbound-reference` elsewhere.
- `KindNode` in `telos-type-meta` mirrors the new `KindData`, including `Bound`. Bump the type-metadata schema.
- Two internal-only kind forms remain, as [Type-Level and Static Domains §14](../../spec/lang/typing/type-level-domains.md) permits: `KindData::Parameter(TypeParameterId)` gives the kind of a body-scope binder classified by `Kind` (abstracted to `Bound(level)` when the declaration's arrow is built), and `KindData::PackRepr { lane, element }` marks a TypePack representation node of a static pack of type-level entities. Neither is ever converted to a `Kind` value or exported inside an arrow. See [plan P1](plans/P1-classifiers-kinds-and-packs.md) §5.

### 2.1 `TypeForm<k>`

For every canonical `Kind` value `k`, `TypeForm<k>` is one canonical semantic proper type.
The semantic store's dedicated `TypeData::TypeForm(KindId)` node is its sole
representation; generic application must normalize through the canonical constructor and
must not create a second identity. Membership is `kind(a) == k` (T0062). Runtime
reification remains governed by the runtime type-value plan.

## 3. Classifier elaboration

### 3.1 Syntax

Replace `KindSyntax` with:

```rust
pub enum ClassifierSyntax {
    /// `(D₁, …, Dₙ) -> R` or `D -> R` in classifier position.
    Arrow { parameters: Vec<ClassifierParameterSyntax>, result: Box<ClassifierSyntax>, range: SourceRange },
    /// `( … )` grouping.
    Grouped(Box<ClassifierSyntax>),
    /// `*D`, `**D`, `***D` inside arrow parameter lists.
    Prefixed { mode: BinderModeSyntax, element: Box<ClassifierSyntax> },
    /// Any other admitted static/type-level expression.
    StaticForm(StaticFormSyntax),
    Invalid(SourceRange),
}
```

The parser enters classifier mode after `:` on a generic binder, after `where X:`, and in a `type` declaration's result annotation. In that mode `->` builds `ClassifierSyntax::Arrow`. Everywhere else the existing `parse_callable_type` behavior is kept. `StaticFormSyntax` may temporarily reuse `TypeAnnotation` parser structures, but semantic elaboration evaluates the admitted static form and selects `TypeForm<k>`, a proper Type value, or an error by result category. `TypePack`, `LabeledTypePack`, `CompleteTypePack`, `PositionalTypePack`, and `RecordFields` parse as ordinary identifiers; Universe and corpus uses are rewritten in the migration commit of §7.

### 3.2 Elaboration

```text
elaborate(classifier, scope) -> TypeId
    Arrow       => intern Kind::Arrow(params.map(elaborate), elaborate(result)); TypeForm<that canonical kind>
    Prefixed    => only valid as an arrow parameter; sets BinderMode
    Expr(e)     => v = static_eval(e, scope)
                   match static_type(v):
                       Kind   => TypeForm<v>
                       Type   => v
                       _      => error domain.invalid-classifier
```

Earlier telescope binders referenced by the result become bound references when the declaration's arrow is built: a binder classified by `Kind` becomes `Kind::Bound(level)`, one classified by `Type` becomes `BoundType<level>`.

Static evaluation of a classifier is an ordinary static query with the telescope's earlier binders in scope as symbolic static values. Checks:

- **DOM-FIRST-ORDER:** after evaluating, walk the resulting classifier. Any free binder reference must belong to a binder classified by `Kind` or `Type`. Otherwise report `domain.non-first-order-classifier`.
- **DOM-CANONICAL-BINDER:** if the classifier is strictly below some `TypeForm<k>` (`SubtypeOf<_>`, `Testable<_>`, `exact(_)`), report `domain.refined-carrier-binder` with the `where` fix-it.
- **`domain.no-static-inhabitants`:** if the classifier `T` is provably a class type or a mutable collection, warn (or error in binder position).

## 4. Pack binders

`*Ts: δ` elaborates to `PositionalPack<elaborate(δ)>`, with `BinderMode::Positional` recorded on the parameter. The labeled and complete lanes are analogous. `**Fs` in Record grammar is `TypeForm<Row(δ)>` with `BinderMode::Fields`; the owning grammar decides, as today.

Representation: static packs of types keep the TypePack and `TypePackConcat` nodes as their value representation. `StaticValueData::Pack` gets a fast path, `TypeElements(TypePackId)`, so pack values of types do not expand into per-element `StaticValueData::Type`. Pack algorithms (rest slicing, views, `for t in Ts`) dispatch on that representation. This keeps the C3 performance work while removing the kind.

## 5. Canonical builtin resolution

Delete the string matches at `annotation.rs:1237/1256/2724/2736` and `static_domain.rs:129`. Resolve `Any`, `Never`, `Type`, `Kind`, `Meta`, and `Dynamic` through linked lookup of `universe.typing` declarations, with the compiler holding their `DeclarationId`s, seeded at Tier 0. `Dynamic` resolves to the `Boundary::Dynamic` static value. The annotation resolver recognizes that value (by identity) in type position as the checking boundary, and `StaticArgument::DynamicType` becomes `Argument::Dynamic`.

## 6. Kind checking

- First-order unification over interned `KindId` terms and classifier `TypeId`s, with variables for telescope binders classified by `Kind` or `Type`; bound levels are substituted on application (T0069).
- `fits(a, T)` uses static membership (the static `is` path of the [membership kernel](membership-kernel.md)). For `T = TypeForm<k>` this is `KindId` equality after canonicalization.
- The existing `KindApplicationError::ArgumentKindMismatch` covers T0065. Add `ClassifierApplicationError::ValueNotInClassifier` for value parameters.

## 7. Universe facade migration

| File | Change |
|---|---|
| `collections/tuple.telos` | drop historical pack-domain declarations and `CompleteTypePack` bounds; keep Tuple's own `Positionals`, `Labeled`, `Entries`, `At`, and `Map`; preserve only Pack members explicitly named by the normative specs, including the existing `PositionalPack<Type>::Map` declaration |
| `collections/pack.telos` | declare canonical generic `PositionalPack<T>::View`, `LabeledPack<T>::View`, `CompletePack<T>::PositionalEntries`, and `CompletePack<T>::LabeledEntries`; do not add TypePack-specific aliases or CompletePack `Positionals`/`Labeled` aliases |
| `collections/record.telos` | drop `RecordFields` and public `Record::Fields`; retain internal `Kind::Row(Type)` / `RecordRowId` formation; expose structural reflection through Product, UnorderedProduct, and UnorderedShape |
| `reflection/structural.telos` | import `Type` from `universe.typing` |
| `reflection/typing/kind.telos` | delete (replaced by `universe.typing.domain`) |
| `typing/domain.telos`, current `typing/types.telos`, `typing/boundary.telos`, and the planned `typing/shape.telos` | [Universe §10.3](../../spec/universe/README.md); follow live source/catalog layout rather than assuming a singular `type.telos` path |

## 8. Tests

- Registry: `docs/spec/lang/typing/tools/validate_registry.py` (passes after the spec change).
- Unit: `split_classifier` gives `Kind(k)` exactly for `TypeForm<k>`, including symbolic `k` after substitution; no `Kind` constructor canonicalizes.
- Unit: `kind(Proxy)`, `kind(Const)`, and `kind(Apply)` round-trip through `telos-type-meta` with closed bound references (T0068).
- Corpus: each row of the [classifier spelling table](../../spec/lang/typing/type-level-domains.md) as an accepted case.
- Corpus: `Const`, `Apply`, `Arity`, `Proxy` telescopes; non-first-order classifier rejection.
- Incremental: changing a `type` declaration's result classifier invalidates dependents' kind checks (fingerprint over the classifier's content).
