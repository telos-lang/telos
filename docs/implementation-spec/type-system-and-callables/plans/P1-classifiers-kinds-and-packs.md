# P1 — Classifiers, kinds, and packs

| Field | Value |
|---|---|
| Plan | P1 |
| Phases | 1 (kind core, elaboration, canonical builtins), 2a (pack binders, facades), 3 (telescopes, bound references) |
| Depends on | Phases 1 and 2a: nothing. Phase 3: P2 phase 2b (static `Kind` data values must exist as static values) |
| Unblocks | P2 phase 2b (needs phase 1), P4 phase 4 (needs phases 1 and 2a) |
| Normative authority | [Type-Level and Static Domains](../../../spec/lang/typing/type-level-domains.md) §1–§14; [`type.kind`](../../../spec/lang/typing/type/type.kind.md) T0050–T0069; [Generic Constraints](../../../spec/lang/typing/generic-constraints.md) §3–§5; [Universe](../../../spec/universe/README.md) §10.2, §10.3, §18; [Structural Products](../../../spec/lang/product/recognized-products.md) (pack and row formation) |
| Decisions | [TDR-0095](../../../decisions/accepted/0095-domains-classify-static-entities-kinds-are-data-packs-are-values.md), [TDR-0101](../../../decisions/accepted/0101-classifiers-are-proper-types.md) §1–§3 |
| Draft input | [domains-kinds-and-packs.md](../domains-kinds-and-packs.md) |
| Shared decisions | [README](../README.md) AD-1, AD-3, AD-8, AD-9, AD-10 |
| State | [implementation-state.md](../implementation-state.md) §2, §3 |

## 1. Objective

Make the compiler's classification of static entities match the specification:

- every binder classifier is a proper type, represented as a `TypeId`;
- kinds are `Type`, `Row(field)`, `Arrow(parameters, result)` over classifiers, plus `Bound(level)` inside arrows;
- `<F: Type -> Type>`, `<N: Int>`, `<d: Direction>` elaborate by the two-case rule (`TypeForm<e>` when `e : Kind`, `e` when `e : Type`);
- prefixed binders capture pack values whose classifier is `PositionalPack<elab(δ)>` (and the labeled, complete, and row lanes);
- `Any`, `Never`, `Type`, `Kind`, and `Dynamic` resolve by canonical declaration identity;
- kind-polymorphic telescopes (`Const`, `Apply`, `Proxy`, `Arity`) elaborate to closed arrow kinds that round-trip through metadata.

## 2. Scope

**Owns**

- `telos-ast`: classifier syntax and classifier-mode parsing; removal of spelling-based builtin AST nodes.
- `telos-semantic`: `KindData`, kind interning, the `TypeForm` and `BoundType` type nodes, `split_classifier`, classifier elaboration, kind checking and argument fitting, the `TypingBuiltins` identity table, pack binder classification, type-member owners for pack members, kind presentation.
- `telos-type-meta` and `telos-compiler-artifact`: `KindNode` and `TypeNode` shape for kinds, their fingerprints, codecs, validation, and schema numbers.
- `telos-core`: readers of kind metadata (`typing/inspect.rs`, `typing/overlay.rs` kind nodes) and the runtime `TypingClasses` row named `Type`.
- `telos-native-meta`: prelude rows for `Type`, `Kind`, `Any`, `Never`, `Dynamic`.
- Universe: new `universe.typing.domain`, `universe.typing.type` (declarations only), `universe.typing.boundary`; rewrite of `collections/tuple.telos`, `collections/pack.telos`, `collections/record.telos`; removal of `class Type` from `reflection/typing/kind.telos`.
- The migration of every retired pack and row spelling in Universe, examples, corpus, and LSP fixtures.

**Does not own**

- Static data values in types, `exact(v)`, deletion of `TypeData::ConstInt`/`StaticData` and `KindData::StaticDomain` (P2 phase 2b). Phase 1 keeps the legacy static-term kinds behind one bridge function (§5.6).
- The type-value protocol, `TypeShape`, `Argument`, `SubtypeOf`/`Testable`/`Meta` semantics, the shared algebra, and deletion of the rest of `reflection/typing` (P4). P1 declares `SubtypeOf`, `Testable`, `Meta`, `AnyForm`, `Any`, `Never` only as identities so that elaboration can recognize them.
- Runtime type values and their kinds at runtime (P4).
- `domain.no-static-inhabitants` for mutable Universe collections that are `data` (none exist today).

## 3. Normative requirements traced to tasks

| Requirement | Source | Task |
|---|---|---|
| Classifier is a proper type; DOM-CLASSIFY; internal split derived | TLD §1, TDR-0101 §1 | T2, T5 |
| `Kind` / `Parameter` / `BinderMode` / `BoundType` / `Boundary` declarations; Tier-0 knot seeded | TLD §2, Universe §10.3 | T3 |
| `Type : Type`, `kind(Type) == Type` (T0063) | TLD §3 | T2 |
| DOM-CANONICAL-BINDER (`domain.refined-carrier-binder`) | TLD §4 | T5 |
| Arrows over classifiers; `kind(Vector)`, `kind(IsSubtype)`, `kind(Tuple)`, `kind(Record)` | TLD §5.2 | T2, T6, T9 |
| Rows remain a kind | TLD §5.3 | T2, T9 |
| `Kind::Bound`, `BoundType`, DOM-BOUND-CLOSED, `domain.unbound-reference`, T0068, T0069 | TLD §5.4 | T11 |
| Classifier positions, two-case elaboration, `->` in classifier position, `domain.invalid-classifier`, `domain.no-static-inhabitants`, spelling table | TLD §6 | T4, T5 |
| Pack binders as values; `BinderMode`; T0066 | TLD §7 | T9 |
| Telescopes; DOM-FIRST-ORDER; T0067; explicit rank-1 kind polymorphism | TLD §8 | T12 |
| `fits(a, T) iff a ∈ T`; DOM-NO-SUBKIND; T0065 | TLD §9 | T6 |
| `Dynamic` is a boundary term (`Argument::Dynamic`) | TLD §10 | T3 |
| Builtins by canonical identity; Universe §18 "Name-based builtin identity" | TLD §11, Universe §18 | T3 |
| Result classifier is the arrow's result component; default `Type` | TLD §12 | T5, T6 |
| Retired spellings with fix-its (`domain.retired-pack-kind`, `domain.retired-row-kind`) | TDR-0095 §7 | T4, T10 |

## 4. Initial repository audit (superseded by the live implementation)

The table below records the baseline observed when this plan was drafted. It is retained
as migration context, not as a description of the current checkout. The live baseline
verified at `34271d9db016` on 2026-10-30 is summarized after the table; refresh individual
anchors before execution.

| Concern | Anchor | Fact |
|---|---|---|
| Kind store | [`telos-semantic/src/types/kind.rs:6`](../../../../telos-semantic/src/types/kind.rs) | `KindData { Type, RecordRow, TypePack, LabeledTypePack, CompleteTypePack, Arrow { parameters: Box<[KindId]>, result: KindId }, StaticDomain(StaticDomainId) }` |
| Kind ids | [`telos-semantic/src/types/id.rs`](../../../../telos-semantic/src/types/id.rs) (`impl KindId`) | `TYPE = 0`, `RECORD_ROW = 1`, `TYPE_PACK = 2`, `LABELED_TYPE_PACK = 3`, `COMPLETE_TYPE_PACK = 4`; 440 uses in 52 files |
| Kind errors | `kind.rs:28` | `KindApplicationError { NotApplicable, TooManyArguments, ArgumentKindMismatch }`; 23 uses in 4 files |
| Store construction | [`telos-semantic/src/types/store.rs:520`](../../../../telos-semantic/src/types/store.rs) (`TypeStore::new`) | interns the five fixed kinds, `ConstInt` domain, `Never`, `Unit` |
| Domain split | [`telos-semantic/src/static_domain.rs:14`](../../../../telos-semantic/src/static_domain.rs) | `StaticValueDomain { Kind(KindId), ValueType(TypeId) }`; 332 uses in 37 files; built from syntax by `resolve_static_domain` (31 uses in 8 files) |
| Spelling: kinds | `static_domain.rs:129`–`:133`; [`telos-ast/src/ast.rs:1372`](../../../../telos-ast/src/ast.rs)–`:1377`; [`telos-ast/src/parser.rs:2976`](../../../../telos-ast/src/parser.rs)–`:2992`, `:6454`; [`telos-semantic/src/declarations.rs:906`](../../../../telos-semantic/src/declarations.rs)–`:909` | kind names matched as strings |
| Spelling: builtins | [`telos-semantic/src/types/annotation.rs:1237`](../../../../telos-semantic/src/types/annotation.rs), `:1256`, `:2724`, `:2736`; `parser.rs:3325`–`:3354` | `Never`/`Dynamic` become `TypeAnnotationExpr::Never`/`::Dynamic` (12 and 14 uses in 6 files each); `Any` is rejected by spelling |
| Spelling: runtime | [`telos-core/src/primitive/typing.rs:361`](../../../../telos-core/src/primitive/typing.rs), `:782`, `:918`–`:1028`; [`telos-core/src/universe/mod.rs:260`](../../../../telos-core/src/universe/mod.rs) | `TypingClasses` bootstraps a class named `Type` under `AtomicKind`; natives look it up by name |
| Surface kinds | `ast.rs:1306` | `KindSyntax { Type, RecordRow, RecordFields, TypePack, LabeledTypePack, CompleteTypePack, StaticDomain { form }, Arrow { parameter, result }, Grouped, Invalid }`; 136 uses in 11 files; `GenericParameterSyntax.kind: Option<KindSyntax>` (`ast.rs:1408`) |
| `->` | `parser.rs` `parse_callable_type` | `A -> B` parses as a callable type outside `parse_kind_expression` |
| Static terms | `store.rs:207`–`:340` | `TypeData::{ConstInt, StaticData, StaticDomainForm}`, `StaticDomainData`, `StaticArgument { Term, RecordRow, DynamicType }` (removed by P2) |
| Pack nodes | `store.rs:233`–`:241`, `:1636`–`:2017` | `TypePack`, `LabeledTypePack`, `CompleteTypePack`, `TypePackConcat`, `LabeledTypePackConcat` interned with the pack kinds; concat normalization and lane projection operate on them |
| Pack member owners | `store.rs:31`, `:2889` | type-member ids for pack members are built with owner declaration `CompleteTypePack` |
| Static packs | [`telos-semantic/src/static_value/store.rs:162`](../../../../telos-semantic/src/static_value/store.rs) | `StaticPackBacking { positionals: Box<[StaticValueRef]>, labels, labeled_values }`; no type-pack fast path |
| Metadata | [`telos-type-meta/src/kind.rs:24`](../../../../telos-type-meta/src/kind.rs); [`telos-type-meta/src/type_node.rs:261`](../../../../telos-type-meta/src/type_node.rs) | `KindNode` mirrors `KindData`; `TypeNodeEntry { kind, form, structural_fingerprint }`; `TYPE_METADATA_SCHEMA_VERSION = 15` ([`header.rs:19`](../../../../telos-type-meta/src/header.rs)) |
| Semantic graph codec | [`telos-compiler-artifact/src/semantic/type_store.rs:7`](../../../../telos-compiler-artifact/src/semantic/type_store.rs); [`telos-semantic/src/types/artifact.rs`](../../../../telos-semantic/src/types/artifact.rs) | `TYPE_GRAPH_SCHEMA_V1`; `SEMANTIC_WORLD_SCHEMA_V4` section |
| Presentation | [`telos-semantic/src/api_surface.rs:1175`](../../../../telos-semantic/src/api_surface.rs)–`:1181`; `store.rs:982`–`:986`; [`telos-semantic/src/api_surface/signature_presenter.rs:210`](../../../../telos-semantic/src/api_surface/signature_presenter.rs); [`telos-core/src/typing/inspect.rs:716`](../../../../telos-core/src/typing/inspect.rs)–`:732` | kinds printed with retired names |
| Prelude | [`telos-semantic/src/prelude.rs`](../../../../telos-semantic/src/prelude.rs); `telos-native-meta/src/universe.rs` (`UNIVERSE_BINDINGS`) | prelude membership is the `prelude` flag on `UNIVERSE_BINDINGS` rows, resolved through the source declaration catalog |
| Universe facades | [`packages/universe/src/collections/tuple.telos:8`](../../../../packages/universe/src/collections/tuple.telos)–`:41`, `:243`, `:269`, `:273`; [`collections/pack.telos:6`](../../../../packages/universe/src/collections/pack.telos), `:25`–`:34`; [`collections/record.telos:6`](../../../../packages/universe/src/collections/record.telos)–`:74`; [`reflection/typing/kind.telos`](../../../../packages/universe/src/reflection/typing/kind.telos) | pack and row kinds declared as `intrinsic type data`; `class Type is AtomicKind` |
| Retired spellings elsewhere | `examples/telos-typing/**`, `examples/telos-parser/src/parser/types.telos`, `examples/telos_parser.telos`, `benchmarks/perf003/fixtures/feature-dense/shapes.telos`, `telos-core/tests/core/typing_integration/sources/rows/{core,structural_protocols,patterns}.telos`, `telos-core/tests/integration/server/**`, `telos-lsp/tests/fixtures/semantic/{type_kind_completion,collection_syntax_completion}.telos`; 99 Rust files mention the retired names | migration set for T10 |

Live snapshot at `34271d9db016` (`feat: implement type domains and typing builtins`):
`KindData` and `TypeData::TypeForm(KindId)` are present, as are the `type_form` and
`split_classifier` APIs. This is partial P1 work, not completion of T2/T3: the canonical
Universe source still does not provide the final `Type = TypeForm<Kind::Type>` alias,
and the committed `TypingBuiltins::from_catalog` implementation still constructs module
paths and names before calling `DeclarationId::new`. The target contract requires the
source catalog to expose key-to-declaration associations and `TypingBuiltins` to consume
them. Existing Universe paths include `packages/universe/src/typing/types.telos` (plural),
`domain.telos`, and `boundary.telos`; use the actual catalog/source layout rather than
the earlier proposed `type.telos` path.

The inspected artifact values are `TYPE_METADATA_SCHEMA_VERSION = 15`; type graph V1 and
V2 are accepted with V2 written; semantic-world V4 and V5 are accepted; module-world V5
exists; executable schema V1 is current. The portable executable instruction index 129
is already `TypeTestClasses`. Allocate future schema/opcode values only after inspecting
the live registry at landing. These values supersede numerical assumptions in the old
baseline rows and earlier plan text.

## 5. Target architecture

### 5.1 Kind data model

```rust
// telos-semantic/src/types/kind.rs

/// Canonical interned kind of a type-level entity (Type-Level and Static Domains §5).
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum KindData {
    /// `Kind::Type`: proper types.
    Type,
    /// `Kind::Row(field)`: unordered Record field rows whose field values have classifier `field`.
    Row { field: TypeId },
    /// `Kind::Arrow(parameters, result)`: a type-level function over classifiers.
    Arrow { parameters: Box<[ParameterClassifier]>, result: TypeId },
    /// `Kind::Bound(level)`: the kind given by an earlier arrow parameter classified by `Kind`.
    /// Legal only inside the parameters and result of an arrow (DOM-BOUND-CLOSED). Phase 3.
    Bound { level: u32 },
    /// Internal: the kind denoted by a body-scope generic parameter whose classifier is `Kind`.
    /// Never converted to a `Kind` value and never exported; replaced by `Bound` when the
    /// enclosing declaration's arrow is built.
    Parameter(TypeParameterId),
    /// Internal: the representation kind of a TypePack-family node that encodes a static pack
    /// value whose elements are type-level entities of classifier `element`.
    PackRepr { lane: PackLane, element: TypeId },
    /// Legacy static-term domain, kept only until P2 phase 2b deletes `TypeData::ConstInt`
    /// and `TypeData::StaticData`.
    StaticDomain(StaticDomainId),
}

/// One arrow parameter: how arguments are collected and the classifier of each element.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ParameterClassifier {
    pub mode: BinderMode,
    pub element: TypeId,
}

/// Mirror of `universe.typing.domain.BinderMode`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum BinderMode { Single, Positional, Labeled, Complete, Fields }

/// Lane of an internal pack representation node.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum PackLane { Positional, Labeled, Complete }
```

Each interned kind has immutable derived structural properties: whether it contains a
`Bound`, whether it contains a body-scope `Parameter`, and the maximum referenced bound
level. Keep classifier/type dependency properties separate when needed; a kind summary
does not recursively absorb arbitrary `TypeId` structure. These summaries are computed
from canonical structure, do not participate in equality, interning keys, or stable
fingerprints, and are not serialized initially. Abstraction and substitution use O(1)
fast paths when the relevant flag is absent. `max_bound_level` may aid validation but
never replaces positional `DOM-BOUND-CLOSED` checks. T11/T12 tests compare cached values
with a slow recursive reference and show non-dependent operations avoid graph walks.

```rust
#[derive(Clone, Copy, Debug, Default)]
pub struct KindProperties {
    pub contains_bound: bool,
    pub contains_parameter: bool,
    pub max_bound_level: Option<u32>,
}
```

The concrete layout may be bit-packed. For classifier/type terms, add a separate derived
summary (for example `TypeDependencyProperties`) when their `TypeForm`/`BoundType`
children affect abstraction or substitution; do not give `KindProperties` mixed
ownership of arbitrary type graphs.

Fixed ids, interned in `TypeStore::new` in this order so frozen prefixes keep them stable:

| Constant | Meaning | Old constant (renamed in T2) |
|---|---|---|
| `KindId::TYPE = 0` | `Type` | `TYPE` |
| `KindId::ROW_OF_TYPE = 1` | `Row { field: Type }` | `RECORD_ROW` |
| `KindId::POSITIONAL_TYPE_PACK = 2` | `PackRepr { Positional, Type }` | `TYPE_PACK` |
| `KindId::LABELED_TYPE_PACK = 3` | `PackRepr { Labeled, Type }` | `LABELED_TYPE_PACK` (name kept) |
| `KindId::COMPLETE_TYPE_PACK = 4` | `PackRepr { Complete, Type }` | `COMPLETE_TYPE_PACK` (name kept) |

`Row { field: Type }` and the three `PackRepr` kinds mention the classifier `Type`, which is a `TypeId`. Construction order: intern `KindData::Type` (id 0); intern `TypeData::TypeForm(KindId::TYPE)` with kind `TYPE` and store it in the new field `TypeStore::type_classifier_id`; then intern ids 1–4. `FrozenTypeStorePrefix` gains `type_classifier_id`. The 440 uses of the old constants change by mechanical rename only; the C3 pack algorithms keep their node shapes and complexity.

`PackRepr` is an implementation-only representation kind: the classifier of the static
value is `PositionalPack<element>` (and the other lanes), never the kind. It must not
appear in user-facing diagnostics, reflection `Kind` values, API signatures, generated
Telos source, or language-level artifact presentation. Public presentation translates it
to the corresponding Pack classifier/value semantics. `RecordRowId` is likewise an
internal row-formation/solver representation, not a reflection value or member result.
Keep source-relevant Record/row syntax and `UnorderedShape` as the public vocabulary.

### 5.2 Type nodes

```rust
// added to TypeData (store.rs)
/// `TypeForm<k>` for a concrete or body-scope kind `k`. The proper type `Type` is
/// `TypeForm(KindId::TYPE)`. Never formed as an `Applied` node (AD-1).
TypeForm(KindId),
/// `BoundType<level>`: an earlier arrow parameter classified by `Type`. Phase 3.
BoundType(u32),
```

Both have kind `KindId::TYPE`. `TypeStore` API:

```rust
impl TypeStore {
    /// The proper type `Type = TypeForm<Kind::Type>`.
    pub fn type_classifier(&self) -> TypeId;
    /// `TypeForm<k>`; interns once per kind.
    pub fn type_form(&mut self, kind: KindId) -> TypeId;
    /// Derived internal split (TDR-0101 §1): `Kind(k)` exactly for `TypeForm(k)`.
    pub fn split_classifier(&self, classifier: TypeId) -> StaticValueDomain;
    /// Classifier of an entity of kind `k`: `TypeForm<k>`; for `PackRepr`, the pack classifier.
    pub fn classifier_of_kind(&mut self, kind: KindId) -> TypeId;
}
```

`split_classifier` is a single `match` on `TypeData`; it never interns and never canonicalizes. A symbolic classifier (a `Parameter`) returns `ValueType(t)`.

`TypeData::TypeForm(KindId)` is the sole semantic-store representation of
`TypeForm<k>`. Every construction route normalizes through `TypeStore::type_form(k)`;
generic `Applied` construction must not create a second identity for the same form.
`Type` is exactly `type_form(KindId::TYPE)`, not a separately allocated alias node.
`split_classifier` recognizes only this canonical representation. The required gate is
`P1-TYPEFORM-SINGLE-REP`: no checked graph contains both a dedicated node and an
`Applied` node denoting the same `TypeForm<k>`. Source spelling, alias, AST identity,
range, or the timing of kind reduction cannot affect that identity. In particular,
`type_form(k1) == type_form(k2)` exactly when `k1` and `k2` are canonically equal.

### 5.3 `StaticValueDomain` becomes derived

The enum keeps its shape and its 332 uses. What changes is where it comes from: every construction site that built it from syntax (`resolve_static_domain`, `resolve_form_as_kind`) now calls `elaborate_classifier` (§5.5) to get a classifier `TypeId` and then `split_classifier`. Sites that pattern-match `StaticValueDomain::Kind(KindId::TYPE_PACK)` and friends move to `StaticValueDomain::ValueType(pack classifier)` with the `PackRepr` kind on the argument (§5.7). `StaticValueDomain::validate` checks `kind_of(ty) == TYPE` for `ValueType` and accepts every non-internal kind for `Kind`.

### 5.4 Kind values (`kind_to_value`, `value_to_kind`)

Module `telos-semantic/src/types/kind_value.rs` (new, `#![deny(missing_docs)]`):

```rust
/// Converts a closed kind to the `Kind` data value of Universe `universe.typing.domain`.
pub fn kind_to_value(types: &TypeStore, values: &mut StaticValueStore, builtins: &TypingBuiltins, kind: KindId) -> Result<StaticValueRef, KindValueError>;
/// Converts a `Kind` data value back to its interned kind.
pub fn value_to_kind(types: &mut TypeStore, values: &StaticValueStore, builtins: &TypingBuiltins, value: StaticValueRef) -> Result<KindId, KindValueError>;

pub enum KindValueError {
    /// `Parameter`, `PackRepr`, or `StaticDomain` has no `Kind` value.
    InternalKind(KindId),
    /// The value is not a `Kind` variant of the canonical declaration.
    NotAKind,
}
```

Both walk the structure once (O(size)). They are called by phase 3 (explicit `TypeForm<expr>`, static `match` over a `Kind` argument) and by P4 (`t.kind`). They are not called during ordinary type formation. A round-trip property test (T13) checks `value_to_kind(kind_to_value(k)) == k` for every closed kind in the Universe store.

Until P2 phase 2b, `Kind` data values cannot be built statically, so phase 1 and 2a do not call these functions. The module lands in phase 3 (T11).

### 5.5 Classifier syntax and elaboration

`telos-ast/src/ast.rs` replaces `KindSyntax` with:

```rust
/// A classifier expression in classifier position (Type-Level and Static Domains §6).
pub enum ClassifierSyntax {
    /// `(P₁, …, Pₙ) -> R` or `P -> R`.
    Arrow { parameters: Vec<ClassifierParameterSyntax>, result: Box<ClassifierSyntax>, range: SourceRange },
    /// `( … )`.
    Grouped { inner: Box<ClassifierSyntax>, range: SourceRange },
    /// A non-arrow static/type-level expression admitted in classifier position.
    StaticForm(StaticFormSyntax),
    /// Parse recovery.
    Invalid { message: String, range: SourceRange },
}

/// One parameter of a classifier arrow.
pub struct ClassifierParameterSyntax {
    /// `None`, `*`, `**`, or `***`.
    pub mode: Option<ExpansionMode>,
    pub classifier: ClassifierSyntax,
    pub range: SourceRange,
}
```

`StaticFormSyntax` may initially be a type alias or wrapper around the current
`TypeAnnotation` parser representation. That is parser reuse only: classifier semantics
are not limited to that AST category and are determined by evaluating the static form.

`GenericParameterSyntax.kind` becomes `classifier: Option<ClassifierSyntax>`; `StaticDomainSyntax` and its `to_kind_syntax`/`annotation_to_kind` are deleted. Classifier mode is entered at exactly three places: after `:` on a generic binder, after `X:` in a `where` kind constraint, and in a `type` declaration's result annotation. In classifier mode `->` builds `ClassifierSyntax::Arrow`; elsewhere `parse_callable_type` is unchanged. `looks_like_kind_expression` (`parser.rs:6454`) is replaced by the position rule, so `type Positionals: PositionalPack<Type>` and `type [I: Int]: Type` parse without a name list. The parser syntax is a restricted admitted static/type-level expression grammar, not the semantic definition of a classifier expression.

Elaboration lives in a new module `telos-semantic/src/types/classifier.rs` (`#![deny(missing_docs)]`) and replaces `resolve_static_domain` and `resolve_form_as_kind`:

```rust
/// Elaborates a classifier expression to a classifier `TypeId` (TDR-0101 §3).
pub fn elaborate_classifier(cx: &mut ClassifierContext<'_>, syntax: &ClassifierSyntax) -> TypeFormationOutcome<TypeId>;

pub struct ClassifierContext<'a> {
    pub store: &'a mut TypeStore,
    pub declarations: &'a DeclarationTypeTable,
    pub resolver: &'a dyn TypeResolver,
    pub builtins: &'a TypingBuiltins,
    pub site: &'a TypeFormationSite,
    /// Earlier binders of the telescope, by name, with their classifier and parameter id.
    pub telescope: &'a [TelescopeBinder],
    pub position: ClassifierPosition, // Binder | WhereConstraint | TypeResult | ArrowParameter | ArrowResult
    pub diagnostics: &'a mut Vec<SemanticDiagnostic>,
}
```

Algorithm:

```text
elaborate(Arrow(params, r)):
    ps = params.map(p => ParameterClassifier { mode: mode(p), element: elaborate(p.classifier) })
    result = elaborate(r)
    kind = intern Arrow { parameters: ps, result }
    store.type_form(kind)

elaborate(Grouped(c)) = elaborate(c)

elaborate(StaticForm(f)):
    if f names a telescope binder b:
        b.classifier == Kind (TypingBuiltins.kind) => TypeForm(intern Parameter(b.id))      // phase 3
        b.classifier == Type                       => b.parameter type                       // T : Type, v : T  (phase 3)
        otherwise                                  => domain.non-first-order-classifier
    value = evaluate_static_classifier_form(f, current_static_environment)
    if classifier(value) == Kind                    => store.type_form(value_to_kind(value))
    if value is a proper Type value                 => canonical_type(value)
    otherwise                                       => domain.invalid-classifier
```

For an arrow, each component is elaborated as a classifier before the canonical
`Kind::Arrow` is interned and wrapped with `store.type_form`. Non-arrow forms are
resolved/evaluated first; their result category selects `TypeForm<kind>` or the proper
type value directly. This preserves dependent classifiers and aliases without making
their source AST class an identity rule. `Type` resolves by canonical declaration
identity and yields the same ID as `store.type_classifier()`.

`e : Kind` with a concrete static `Kind` value (`<T: Kind::Type>`, `TypeForm<Kind::Arrow(…)>`) needs static data values and lands in phase 3 through `value_to_kind`. Phase 1 recognizes the two `e : Kind` shapes that need no static data: arrows written with `->`, and the identity of `Type`.

Checks after elaboration, in this order, each reporting at the classifier's range:

1. **DOM-CANONICAL-BINDER.** In `Binder` position, a classifier whose declaration is `SubtypeOf`, `Testable`, `Meta`, or `AnyForm` (by `TypingBuiltins` identity), or an `exact(_)` type (P2), is `domain.refined-carrier-binder`. Fix-it: replace `<T: SubtypeOf<B>>` with `<T> where T <: B` (the edit is computed from the two ranges; no text matching).
2. **No static inhabitants.** In `Binder` position, a classifier is `domain.no-static-inhabitants` when it is provably empty of static values: a nominal type whose declaration category is `class` (including `native class`, so `List<Int>` is rejected), a callable type, `Never`, or a union all of whose members are empty. The category comes from `DeclarationTypeTable`, never from the name.
3. **Retired spellings.** When resolution of a `StaticForm` fails and the unresolved name is one of the retired spellings, the diagnostic is `domain.retired-pack-kind` (`TypePack`, `LabeledTypePack`, `CompleteTypePack`, `PositionalTypePack`) or `domain.retired-row-kind` (`RecordFields`, `RecordRow`) with the fix-it of TDR-0095 §7. This is a hint on an already-failed lookup, not an identity rule: the names no longer resolve once T10 deletes their declarations.

An omitted classifier is `type_classifier()`. An omitted `type` result annotation is `type_classifier()` (TLD §12).

### 5.6 Kind checking and argument fitting

New module `telos-semantic/src/types/fits.rs` (`#![deny(missing_docs)]`):

```rust
/// `fits(a, T) iff a ∈ T` (Type-Level and Static Domains §9).
pub fn argument_fits(store: &mut TypeStore, hierarchy: &dyn TypeHierarchy, argument: StaticArgument, classifier: TypeId) -> Fit;

pub enum Fit { Yes, No(FitFailure), Unknown /* symbolic; residual */ }
```

| Classifier | Rule | Cost |
|---|---|---|
| `TypeForm(k)` | the argument is a type-level entity and `kind_of(arg) == k` after `Parameter`/`Bound` substitution; no subkinding (DOM-NO-SUBKIND, T0065) | O(1): `KindId` equality on hash-consed ids |
| pack classifier `Pack<lane: c>` | the argument kind is `PackRepr { lane, element: c }` (packs of type-level entities), or the argument is a static pack value whose elements fit `c` (P2) | O(1) for `PackRepr` |
| any other proper type `T` | static membership of the static value: until P2, a legacy static term of kind `StaticDomain(d)` fits when `legacy_term_classifier(d)` is a subtype of `T` | O(relation) |

`legacy_term_classifier(d)` is the phase-1 bridge: `StaticDomainData::ConstInt` maps to the canonical `Int` declaration's nominal type, `Nominal { declaration }` to that declaration's nominal type, and `Associated` to the applied associated declaration. It is the only code that reads `StaticDomain` kinds after phase 1, and P2 phase 2b deletes it.

Application: `kind_of(F<A₁…Aₙ>)` is the arrow's result classifier converted back to a kind (`TypeForm(k) ↦ k`; a non-`TypeForm` result means the application denotes a static value, not a type: for `IsSubtype<A, B>` the result classifier is `Bool`). `KindApplicationError` keeps `NotApplicable` and `TooManyArguments`; `ArgumentKindMismatch { index, expected: KindId, actual: KindId }` stays for T0065; a new variant `ValueNotInClassifier { index, expected: TypeId }` covers T0064. The 23 existing uses move to the new constructors.

### 5.7 Pack binders (phase 2a)

| Binder | Binder classifier (`TypeId`) | Argument representation | `BinderMode` |
|---|---|---|---|
| `*Ts` / `*Ts: Type` | `PositionalPack<Type>` (the alias resolved to `Pack<*: Type>`) | `TypePack`/`TypePackConcat` node, kind `POSITIONAL_TYPE_PACK` | `Positional` |
| `*Fs: Type -> Type` | `PositionalPack<TypeForm<Type -> Type>>` | `TypePack` node, kind `PackRepr { Positional, TypeForm<Type -> Type> }` | `Positional` |
| `**Ls: Type` | `LabeledPack<Type>` | `LabeledTypePack` node | `Labeled` |
| `***Es` | `CompletePack<Type>` | `CompleteTypePack` node | `Complete` |
| `**Fs` in `Record<…>` | `TypeForm<Kind::Row(Type)>` | internal `RecordRowId` (`StaticArgument::RecordRow`) | `Fields` |
| `*Ns: Int` | `PositionalPack<Int>` | static pack value (P2 phase 2b) | `Positional` |

`TypeStore::type_pack` (`store.rs:1636`) relaxes `ElementNotProperType` to "elements share one type-level classifier", recorded in the `PackRepr` element; mixed classifiers are a formation error. Concat normalization (`store.rs:1829`–`:1921`) is unchanged.

Static values: `StaticValueData` gains the variant `TypePack(TypeId)`: a static pack value whose elements are the type-level entities of one TypePack-family node. `for t in Ts`, rest slicing, `.size`, and the pack views read it through a `StaticPackView` enum (`Values(StaticPackId) | Types(TypeId)`) so neither representation is copied into the other. Memory: a pack of n types costs one `TypeId` in the value store instead of n `StaticValueRef`s (16 bytes each).

Public Pack members use the canonical generic declaration owners: `PositionalPack<T>::View`,
`LabeledPack<T>::View`, `CompletePack<T>::PositionalEntries`, and
`CompletePack<T>::LabeledEntries`. These are declaration identities parameterized by
their generic owner; an optimized `T = Type` reduction may use `PackRepr` but must not
specialize the public member identity. Concrete Tuple members remain distinct:
`Positionals`, `Labeled`, `Entries`, `At`, and `Map`. Preserve Pack `Map` only where the
current normative specification explicitly defines it; currently `universe.md` defines
`PositionalPack<Type>::Map`, which remains that exact operation. Do not add
`LabeledPack::Map` or `CompletePack::Map` by analogy. Internal TypePack-family nodes and
`RecordRowId` do not define public member owners. Record has no public `Fields` member;
formation remains backed by `Kind::Row(Type)` / `RecordRowId`, and public reflection uses
the Product/UnorderedProduct/UnorderedShape surface.

### 5.8 Canonical builtin identity

New module `telos-semantic/src/typing_builtins.rs` (`#![deny(missing_docs)]`):

```rust
/// Canonical declaration identities of the builtin classifiers (AD-3).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypingBuiltins {
    pub any: DeclarationId, pub never: DeclarationId, pub type_alias: DeclarationId,
    pub type_form: DeclarationId, pub any_form: DeclarationId, pub kind: DeclarationId,
    pub parameter: DeclarationId, pub binder_mode: DeclarationId, pub bound_type: DeclarationId,
    pub subtype_of: DeclarationId, pub testable: DeclarationId, pub meta: DeclarationId,
    pub boundary: DeclarationId, pub dynamic: DeclarationId,
}

impl TypingBuiltins {
    /// Builds the table from the canonical Universe declaration catalog; fails if any is missing.
    pub fn from_catalog(catalog: &UniverseSourceDeclarationCatalog) -> Result<Self, TypingBuiltinsError>;
    /// Classifies a resolved declaration; `None` for ordinary declarations.
    pub fn classify(&self, declaration: &DeclarationId) -> Option<TypingBuiltin>;
}
```

The table is built once per canonical image next to `PreludeTypeMap` and carried by
`DeclarationTypeTable` as an immutable derived convenience table. Resolve every field
through the canonical Universe declaration catalog and its `UniverseKey`/declaration
association. Do not reconstruct module paths or declaration names in `TypingBuiltins`.
The catalog remains the single authority for source declaration identity; `UniverseKey`
is an association key, while semantic identity remains `DeclarationId`. Prelude,
`TypingBuiltins`, native/runtime associations, and tooling consume the same catalog
records. Recognition compares resolved declaration identities only, preserving ordinary
lexical shadowing. `classify` may be a `match` over 14 fields and allocates nothing.

The annotation resolver resolves `Never`, `Dynamic`, `Any`, and `Type` as ordinary references, then calls `classify`: `never` gives `store.never()`, `dynamic` gives the checking boundary (`TypeFormResolution::Dynamic`), `any` gives `store.any()`, and `type_alias` gives `store.type_classifier()`.

The store has no top type today (`TypeData` has `Never` but no `Any`; `relation.rs:330` `Any` is a connective, not a type). T3 adds `TypeData::Any`, interned at a fixed id beside `Never`, with the rules of [`type.any`](../../../spec/lang/typing/type/type.any.md) T0200–T0205 implemented where the relation and union code already special-case `Never`: `X <: Any` for every proper `X`; `Any <: X` only for `X = Any`; a union containing `Any` normalizes to `Any`; `Any` is not `Dynamic` (no unchecked sends). The parser stops creating `TypeAnnotationExpr::Never` and `::Dynamic`, which are deleted with their 26 uses; the `Unknown` hint moves from the parser to the resolver's unresolved-name diagnostic.

`Dynamic` binding: `universe.typing.boundary` declares `intrinsic data Boundary { Dynamic }` and `const Dynamic = Boundary::Dynamic`, exported and prelude-flagged (gap SG-P1-1). In type position the resolver recognizes the const's `DeclarationId` by identity without evaluating it; value-position use (`let t = Dynamic`) needs static data and works after P2 phase 2b.

### 5.9 Bound references (phase 3)

When a declaration's generic list is elaborated, each binder gets a level (its index in the outermost parameter list). Building the declaration's arrow kind abstracts body-scope references:

```text
abstract(k: KindId, levels) = match k
    Parameter(p) where p at level i  => Bound { level: i }
    Arrow { ps, r }                  => Arrow { ps.map(abstract_classifier), abstract_classifier(r) }
    other                            => other
abstract_classifier(t: TypeId) = match t
    Parameter(p) where p at level i and classifier(p) == Type => BoundType(i)
    TypeForm(k)                                                => TypeForm(abstract(k))
    structural forms                                           => map children
```

Application substitutes left to right (T0069): `substitute(R, As)` replaces `Bound(i)` with `kind_of(As[i])` and `BoundType(i)` with `As[i]`. The substitution walks only arrow parameter and result classifiers, so its cost is O(size of the kind) per application, memoized in the existing application memo of `types/application.rs`.

DOM-BOUND-CLOSED validation (on every interned `Arrow`): a `Bound(l)` or `BoundType(l)` inside parameter i requires `l < i`; inside the result any `l < n`. A user-written `BoundType<…>` or `Kind::Bound(…)` outside an arrow is `domain.unbound-reference`. Nested parameter arrows never bind (rank-1): `abstract` does not introduce levels for inner arrows.

Kind inference is first-order unification over `KindId` and classifier `TypeId` terms. An inference hole for a `Kind`-classified parameter (`Proxy<_, List>`) is solved from the first later argument whose classifier is `TypeForm<Bound(level)>`: the solution is `kind_of(that argument)`. There is no generalization and no higher-rank quantification; an unsolved hole is the existing inference-hole diagnostic.

### 5.10 Metadata

`telos-type-meta/src/kind.rs`:

```rust
pub enum KindNode {
    Type,
    Row { field: TypeNodeId },
    Arrow { parameters: Box<[ParameterNode]>, result: TypeNodeId },
    Bound { level: u32 },                          // phase 3
    PackRepr { lane: PackLaneRef, element: TypeNodeId },
    StaticDomain(StaticDomainRef),                 // deleted by P2 phase 2b
}
pub struct ParameterNode { pub mode: BinderModeRef, pub element: TypeNodeId }
```

`TypeNode` gains `TypeForm(KindNodeId)` and (phase 3) `BoundType(u32)`. `KindData::Parameter` is never exported: the exporter abstracts first, and validation (`validate.rs`) rejects any kind graph whose arrow mentions a level outside DOM-BOUND-CLOSED, and any `PackRepr` inside an arrow parameter or result (a parameter classifier is a pack *type*, `Pack<*: T>`, never a representation kind). Artifact import must preserve the one-representation invariant: a legacy or noncanonical `Applied(TypeForm, [k])` form is rejected as an invalid graph or normalized through `TypeStore::type_form(k)` before publication; it can never remain a second semantic identity. Fingerprints (`stable_hash.rs`) hash `ParameterNode` as `(mode tag, element fingerprint)`; the fingerprint of an arrow is order-sensitive over parameters. Runtime readers (`typing/inspect.rs:716`–`:732`, `typing/overlay.rs` `RuntimeOverlayKindNode`) gain the new rows; `RuntimeOverlayKindNode::Arrow` takes `ParameterNode`-shaped parameters.

### 5.11 Performance and memory budget

| Path | Before | After | Budget |
|---|---|---|---|
| `kind_of(t)` | O(1) vector index | unchanged | — |
| kind equality on application | O(1) `KindId` compare | unchanged; arrow parameters compare by `TypeId` | — |
| arrow kind size | 4 bytes per parameter | 8 bytes per parameter (`ParameterClassifier`) | ≤ 2× on kind arena; kinds are few (one per declaration signature shape) |
| classifier elaboration | per declaration surface query | unchanged query; one `TypeId` per binder | memoized by `DeclarationSurface` |
| static pack of n types | n/a (kinded `TypeId`) | one `StaticValueData::TypePack(TypeId)` | no per-element allocation |
| builtin recognition | string compare per annotation | one `DeclarationId` comparison after the lookup that already happens | strictly cheaper |

Universe build time is the compile-time guard: G2 measures it.

## 6. Tasks

Each task lists its files and anchors, the Universe files it touches, the migration commit if it removes an old spelling, the tests it adds, its rustdoc obligations, and the gaps that block it.

### T1. Keep the P1 specifications and registry aligned

- **Goal.** Preserve the normative resolutions of SG-P1-1 … SG-P1-4 (§11) and keep the type/kind law registry aligned when implementation lands.
- **Files.** The normative owners now define `Dynamic`'s binding, classifier expression grammar and diagnostics, and Record reflection without a public `Fields` member. Do not reintroduce the resolved proposals below. Run the `registry` gate at the applicable implementation/stabilization checkpoint.
- **Done when.** The resolved gap rows remain linked to their normative owners and the registry gate passes at an implementation checkpoint. The specification-only amendment integration did not run that gate.

### T2. Kind data model and the `TypeForm` node

- **Files and anchors.** `telos-semantic/src/types/kind.rs:6` (rewrite `KindData`, add `ParameterClassifier`, `BinderMode`, `PackLane`); `types/id.rs` (`impl KindId` constants, rename `RECORD_ROW`→`ROW_OF_TYPE`, `TYPE_PACK`→`POSITIONAL_TYPE_PACK`); `types/store.rs:207` (add `TypeData::TypeForm`), `:470` (`TypeStore` field `type_classifier_id`), `:520` (`TypeStore::new` construction order), `:356` (`FrozenTypeStorePrefix.type_classifier_id`), `:982` (`format_kind`), `store.rs` `arrow_kind` (signature takes `Box<[ParameterClassifier]>` and a result `TypeId`); `static_domain.rs:14` (`StaticValueDomain::validate`); add `TypeStore::{type_classifier, type_form, split_classifier, classifier_of_kind}`.
- **Mechanical rename.** The 440 uses of the renamed constants in 52 files; no logic change in that commit.
- **Universe files.** None.
- **Tests.** Unit tests in `store.rs`: `type_classifier` has kind `TYPE` (T0063); `split_classifier(type_form(k)) == Kind(k)` for `TYPE`, an arrow, and a `Parameter` kind; `split_classifier(Int) == ValueType(Int)`; equivalent kind aliases yield the same `type_form` ID; every classifier of an entity of kind `k` uses that same ID; no generic `Applied` node can denote another `TypeForm`; frozen-prefix and artifact round trips preserve identity; `type_form` interns once; frozen-prefix round trip keeps ids 0–4 and `type_classifier_id`.
- **Rustdoc.** Every new variant, field, constant, and method.
- **Blocked by.** —

### T3. Canonical builtin identity and the `universe.typing` declarations

- **Files and anchors.** Existing `telos-semantic/src/typing_builtins.rs` (resolve every field through the canonical catalog/key association; remove local path/name reconstruction); `types/store.rs:207` (`TypeData::Any`, fixed id, `TypeStore::any()`), `:2278` (`union` collapses to `Any`), `types/relation.rs` (top rule beside the existing `Never` rule in `check_subtype_bounded`, `:309`); `telos-semantic/src/prelude.rs` (build `TypingBuiltins` beside `PreludeTypeMap`); `declarations.rs` (`DeclarationTypeTable` carries `Arc<TypingBuiltins>`; delete the name match at `:906`–`:909`); `types/annotation.rs:1237`, `:1256`, `:2724`, `:2736` (replace spelling arms with `TypingBuiltins::classify`); `static_domain.rs:129`–`:133` (deleted with `resolve_form_as_kind` in T5); `telos-ast/src/parser.rs:3325`–`:3354` (stop producing `Never`/`Dynamic` nodes and rejecting `Any`; keep `Self`); `telos-ast/src/ast.rs` (delete `TypeAnnotationExpr::{Never, Dynamic}` and update their 26 uses); `telos-native-meta/src/universe.rs` (`UniverseKey` variants and prelude-flagged `UNIVERSE_BINDINGS` rows for `Type`, `Kind`, `Any`, `Never`, `Dynamic`); `telos-core/src/universe/mod.rs:260` (drop the `Type` row of `TypingClasses`); `telos-core/src/primitive/typing.rs:361`, `:782`, `:918`–`:1028` (use the `AtomicKind` row until P4 replaces kind reflection).
- **Universe files.** Update the live `packages/universe/src/typing/.telos` module index and declaration files (`typing/domain.telos`, the current `typing/types.telos`, and `typing/boundary.telos`); do not assume a singular `type.telos` file. Resolve the source declaration identities through the canonical catalog/UniverseKey associations instead of embedding the file/module paths in semantic code. Add the declarations:

  ```telos
  intrinsic data Kind { Type  Arrow(_ parameters: PositionalPack<Parameter>, _ result: Type)  Row(_ field: Type)  Bound(_ level: Int) }
  intrinsic data Parameter(_ mode: BinderMode, _ element: Type)
  intrinsic data BinderMode { Single  Positional  Labeled  Complete  Fields }
  intrinsic type BoundType<L: Int>
  ```

  `typing/types.telos` declares `intrinsic type TypeForm<K: Kind>`, `intrinsic type AnyForm`, the canonical alias `type Type = TypeForm<Kind::Type>`, `SubtypeOf<B: Type>`, `Testable<B: Type>`, `Meta<C: Type>`, `Any`, and `Never`; `typing/boundary.telos` declares `intrinsic data Boundary { Dynamic }` and `const Dynamic = Boundary::Dynamic`. Update `reflection/typing/kind.telos` to remove `class Type is AtomicKind` and its export; update `reflection/typing/.telos` with a doc comment.
  The `Kind` declaration mentions `PositionalPack` and `Type`, and `Type` mentions `Kind`: the Tier-0 knot. The declaration catalog records all three before any body is elaborated; the elaborator recognizes `Type` by identity (§5.5), so elaborating `Kind`'s fields never elaborates `Type`'s alias body, and `TypeForm<Kind::Type>` is never evaluated during bootstrap.
- **Migration commit.** "typing: resolve builtin classifiers by canonical identity" removes the `Never`/`Dynamic` AST nodes and every spelling arm listed above.
- **Tests.** `telos-semantic` unit: `TypingBuiltins::from_catalog` resolves every required key to the exact catalog declaration ID; missing required entries fail canonical image construction; prelude and typing builtin identities agree; user homonyms such as `Never` and `Type` remain ordinary lexical declarations; `Dynamic` identity comes from its canonical catalog association. Corpus `lang compile-errors`: an unresolved `Dynamc` gets the unresolved-name diagnostic. G3 also searches for duplicated `DeclarationId::new(ModuleId::universe(...), name)` construction outside the canonical catalog and for semantic spelling checks.
- **Rustdoc.** `TypingBuiltins`, its fields, `TypingBuiltin`, `TypingBuiltinsError`, new `UniverseKey` variants.
- **Blocked by.** — (SG-P1-1 is resolved in `universe.md`.)

### T4. Classifier syntax and classifier-mode parsing

- **Files and anchors.** `telos-ast/src/ast.rs:1306`–`:1400` (replace `KindSyntax`, delete `StaticDomainSyntax`), `:1408` (`GenericParameterSyntax.classifier`); `telos-ast/src/parser.rs` `parse_kind_expression` (`:2969`), `kind_static_domain_form_ahead`, `looks_like_kind_expression` (`:6451`), the three classifier-position call sites (generic binder `:` , `where X:`, `type` result annotation), `parse_type_member_decl` (`:6460`); the 136 `KindSyntax` uses in 11 files (AST consumers in `telos-semantic`, `telos-lsp`, `telos-doc`).
- **Behavior.** In classifier mode: `(` starts either a grouped classifier or an arrow parameter list (decided by a following `->` after the matching `)`), `*`/`**`/`***` are legal only inside an arrow parameter list, and `->` is right-associative (`Type -> Type -> Type` is `Type -> (Type -> Type)`). The catch-all syntax node is `StaticForm` and may temporarily wrap `TypeAnnotation`; that is parser representation only, since T5 evaluates the static form and selects `TypeForm<k>`, a proper Type value, or an error by result category.
- **Diagnostics added to `DiagnosticCode`.** `domain.retired-pack-kind`, `domain.retired-row-kind` (emitted by T5's resolver hint).
- **Universe files.** None (spellings are migrated in T10).
- **Tests.** `telos-ast` integration: every row of the TLD §6 table parses to the expected `ClassifierSyntax`; `<F: (*Type) -> Type>`; `where F: Type -> Type`; `type IsSubtype<A: Type, B: Type>: Bool = …`; `(Int) -> Int` outside classifier mode is still a callable type; prefix outside an arrow parameter list is a syntax error. Semantic tests cover equivalent aliases/static forms producing one canonical classifier.
- **Rustdoc.** `ClassifierSyntax`, `ClassifierParameterSyntax`, every variant and field.
- **Blocked by.** — (SG-P1-2 is resolved in `type-level-domains.md` and `generic-constraints.md`.)

### T5. Classifier elaboration

- **Files and anchors.** New `telos-semantic/src/types/classifier.rs`; `static_domain.rs:83` (`resolve_static_domain` becomes a thin wrapper over `elaborate_classifier` + `split_classifier`, then is removed once its 31 uses in 8 files call the new function), `:121` (`resolve_form_as_kind`, deleted); `types/type_member.rs` (`TypeMemberDomain` built from classifiers); `types/parameter.rs` (binder classifier stored per `TypeParameterData`).
- **Diagnostics added.** `domain.invalid-classifier`, `domain.refined-carrier-binder` (with fix-it), `domain.no-static-inhabitants`, `domain.non-first-order-classifier`.
- **Phase-1 limit.** A classifier that names an earlier binder of the same list is reported as `domain.non-first-order-classifier` when that binder is not classified by `Kind` or `Type`, and with the existing unsupported-formation diagnostic otherwise, until T12.
- **Tests.** `telos-semantic` unit tests for each row of the TLD §6 table; rejection of `<T: SubtypeOf<Number>>` with the exact fix-it edit; `<xs: List<Int>>` rejected; `<F: Type -> Type>` gives `TypeForm(Arrow([Single Type], Type))`; omitted classifier gives `Type`; `type Count<*P>: Int` result classifier `Int`.
- **Rustdoc.** Module doc; `elaborate_classifier`, `ClassifierContext`, `ClassifierPosition`, `TelescopeBinder`.
- **Blocked by.** — (SG-P1-3 is resolved in the Type-Level and Static Domains diagnostics table.)

### T6. Kind checking and argument fitting

- **Files and anchors.** New `telos-semantic/src/types/fits.rs`; `types/kind.rs:28` (`KindApplicationError::ValueNotInClassifier`); `types/application.rs` and `types/instantiation.rs` (application kind checks and result kind); the 23 uses of `KindApplicationError` in 4 files; `legacy_term_classifier` bridge in `fits.rs`.
- **Tests.** Unit: T0054–T0058 and T0064–T0065 as table-driven cases (`Map<List>` accepted, `Map<Int>` rejected with `ArgumentKindMismatch`, `Vector<Float, 3>` accepted through the legacy bridge, `Vector<Float, "x">` rejected with `ValueNotInClassifier`); `kind(IsSubtype<A, B>)` result classifier `Bool`.
- **Rustdoc.** `argument_fits`, `Fit`, `FitFailure`, the new error variant.
- **Blocked by.** —

### T7. Metadata, artifact codecs, and runtime kind readers (phase-1 schema bump)

- **Files and anchors.** `telos-type-meta/src/kind.rs:24` (`KindNode`, `ParameterNode`), `type_node.rs:261` (`TypeNode::TypeForm`), `stable_hash.rs`, `encode.rs`, `budgeted.rs`, `validate.rs` (new rules of §5.10), `header.rs:19` (bump); `telos-semantic/src/types/artifact.rs` (`KindData` ↔ codec rows); `telos-semantic/src/metadata/` exporter; `telos-compiler-artifact/src/semantic/type_store.rs:7` (bump), `container.rs:200` (section schema acceptance); `telos-core/src/typing/inspect.rs:716`–`:732`; `telos-core/src/typing/overlay.rs` (`RuntimeOverlayKindNode`); `artifacts/universe.telosc` regenerated by `preflight`.
- **Tests.** `telos-type-meta` round trip for every `KindNode` row; validation rejects `PackRepr` inside an arrow and rejects/normalizes a noncanonical applied `TypeForm` encoding before publication; artifact round trip preserves one `TypeForm` identity; fingerprint of `Arrow([Single Type], Type)` is stable across two encodings; readers reject unsupported schema versions.
- **Rustdoc.** New nodes, fields, and validation error variants.
- **Blocked by.** —

### T8. Presentation, API surface, and tooling

- **Files and anchors.** `telos-semantic/src/api_surface.rs:742`, `:1175`–`:1181`; `api_surface/signature_presenter.rs:210`; `types/store.rs:982`, `:2484`–`:2492` (format of pack nodes as pack values, `Pack(Int, String)`); `canonical_image.rs:2770`–`:2773`; `artifact/static_definition_import.rs:217`; LSP completion of classifier names (`telos-lsp`, fixture `tests/fixtures/semantic/type_kind_completion.telos`).
- **Behavior.** Kinds print in classifier syntax: `Type -> Type`, `(*Type) -> Type`, `(Type, Int) -> Type`; `PackRepr` never prints as a kind.
- **Tests.** API-surface golden updates (`telos-semantic/tests/golden`); LSP completion offers `Type`, `Kind`, `Int` at a classifier position and no retired names.
- **Blocked by.** —

### T9. Pack binders as values (phase 2a)

- **Files and anchors.** `types/classifier.rs` (prefixed binder classifier of §5.7); `types/store.rs:1636` (`type_pack` element-classifier rule), `:31`, `:2889` (type-member owners); `static_value/store.rs:263` (`StaticValueData::TypePack`), new `StaticPackView`; `static_eval/machine.rs` (`StaticIterationCursor` and pack slicing read `StaticPackView`); `types/type_member.rs`, `types/projection.rs` (member lookup by `PackRepr` lane); `types/row.rs` (`Row { field }` classifier for `**Fs`).
- **Tests.** Unit: classifier of each pack binder row (T0066); `for t in Ts` over a `TypePack` value allocates no per-element static value (assert the value store length is unchanged across the loop); `Ts::Map<Option>` resolves through the exact normative declaration owner; Pack view and complete-lane member identities use the generic canonical Pack declarations; internal `PackRepr` never prints as a public kind; Record types still form through internal row semantics, have no `Fields` member, and reflect through Product/UnorderedProduct/UnorderedShape.
- **Rustdoc.** `StaticValueData::TypePack`, `StaticPackView` and its methods.
- **Blocked by.** T10 must land in the same commit series (the facades and the semantic owners move together).

### T10. Universe facade rewrite and spelling migration (phase 2a)

- **Universe files.** `collections/pack.telos` owns the generic canonical declarations `PositionalPack<T>::View`, `LabeledPack<T>::View`, `CompletePack<T>::PositionalEntries`, and `CompletePack<T>::LabeledEntries`, with the normative view data shapes. Do not add `CompletePack::Positionals`/`Labeled`; do not introduce TypePack view aliases. Preserve a Pack `Map` only where an explicit normative declaration exists; the current `PositionalPack<Type>::Map` declaration in `universe.md` remains on that exact owner. `collections/tuple.telos` keeps its distinct `Tuple::Positionals`, `Labeled`, `Entries`, `At`, and `Map` members where normative. Remove the historical Pack domain declarations and bounds. `collections/record.telos` removes `RecordFields` and `Record::Fields`; Record formation still uses `Kind::Row(Type)` and internal `RecordRowId`, with public observation through Product/UnorderedProduct/UnorderedShape. Retired names are removed from remaining Universe, examples, corpus, and LSP fixtures.
- **Other files.** Every `.telos` file in §4 "Retired spellings elsewhere"; Rust test sources among the 99 files that embed the retired names in Telos source strings.
- **Migration commit.** "packs: retire TypePack, LabeledTypePack, CompleteTypePack, RecordFields". Negative fixtures that pin `domain.retired-pack-kind` and `domain.retired-row-kind` are added in the same commit under `telos-core/tests/fixtures/language/kinds/negative/`.
- **Tests.** G4 and G5.
- **Blocked by.** — (SG-P1-4 is resolved by removal of the public `Record::Fields` member.)

### T11. Bound references and kind values (phase 3)

- **Files and anchors.** `types/kind.rs` (`KindData::Bound`), `store.rs` (`TypeData::BoundType`, `abstract_kind`, `substitute_bound`, DOM-BOUND-CLOSED check in `arrow_kind`); new `types/kind_value.rs` (§5.4); `types/application.rs` (substitution on application, memoized); `telos-type-meta` `KindNode::Bound`, `TypeNode::BoundType`, validation of levels; schema bump.
- **Diagnostics added.** `domain.unbound-reference`.
- **Tests.** Unit: `kind(Proxy) == Arrow([Single Kind, Single TypeForm<Bound(0)>], Type)`; `kind(Apply)` as TLD §5.4; substitution of `Apply<Int, Bool, IsPositive, 3>`… gives result classifier `Bool`; a level ≥ parameter index is rejected at intern; `kind_to_value`/`value_to_kind` round trip over every closed kind of the Universe store (T0068). Cached kind/type dependency summaries match a slow recursive reference; non-dependent abstraction/substitution returns the original interned ID without recursive descent; exact parameter-position validation still rejects invalid levels; `Parameter` kinds never reach metadata.
- **Blocked by.** P2 T4 (static `Kind` data values).

### T12. Telescopes and kind inference (phase 3)

- **Files and anchors.** `types/classifier.rs` (telescope scope, lift the phase-1 limit), `types/parameter.rs` (binder level), `types/instantiation.rs` (first-order kind unification for holes), static evaluation of a classifier expression with earlier binders as symbolic static values (`static_eval/machine.rs` `EvaluateTypeForm`).
- **Behavior.** `type Const<K: Kind, A: Type, B: K>: Type = A`, `type Apply<D: Type, R: Type, F: (D) -> R, X: D>: R = F<X>`, `data Proxy<K: Kind, T: K>`, `type Arity<K: Kind>: Int = match K { Kind::Arrow(parameters, _) => parameters.size  _ => 0 }`; explicit `TypeForm<Kind::Arrow(Pack(Parameter(BinderMode::Single, Type)), Type)>` elaborates through `value_to_kind`.
- **Tests.** Corpus label `kinds` (new directory `telos-core/tests/fixtures/language/kinds/`, new `#[test] fn kinds()` in `telos-core/tests/core/language/corpus.rs`): one PASS case per declaration above; NEGATIVE cases for T0067 (`<T: Int, x: T>` → `domain.non-first-order-classifier`), T0068 (user `BoundType<0>` at top level → `domain.unbound-reference`), T0065 (`Proxy<Kind::Type, List>` → kind mismatch).
- **Blocked by.** T11.

### T13. Metadata round trip and incremental invalidation for phase 3

- **Files.** `telos-type-meta` tests; `telos-core/tests/incremental.rs` (new case).
- **Tests.** `kind(Proxy)`, `kind(Const)`, `kind(Apply)` exported and re-imported are equal and closed; editing a `type` declaration's result classifier changes its `DeclarationSurface` fingerprint and invalidates a dependent's kind check, and leaves an unrelated declaration green.

## 7. Gates

| Gate | Phase | Commands (AD-9 names) | Covers |
|---|---|---|---|
| G1 | 1 | `ast`, `semantic`, `type-meta`, `artifact` | T2–T8 unit and codec tests; T0050–T0065 table tests |
| G2 | 1 | `core`, `invariants`, `incremental`, `lsp`; Universe build time: `cargo run --release -q -p telos-cli --bin telos -- universe ensure --state "$T/state" --output "$T/u.telosc"` with `T=$(mktemp -d)`, median of 3, ≤ 5% above the baseline recorded at plan start | integration; object-model invariants; compile-time budget |
| G3 | 1 | spelling gate (commands below); each must print nothing | Universe §18, TLD §11 |
| G4 | 2a | `lang collections`, `lang rest`, `lang values`, `cargo test -p telos-core --test core typing_integration`; outputs byte-identical to the pre-migration run except the new `kinds/negative` cases | pack behavior unchanged |
| G5 | 2a | migration gate (command below); must print nothing outside `telos-core/tests/fixtures/language/kinds/negative/` | TDR-0095 §5, §7 |
| G6 | 3 | `lang kinds`, `semantic`, `type-meta` | T0066–T0069; DOM-BOUND-CLOSED; DOM-FIRST-ORDER |
| G7 | 3 | `incremental`, `core`, `invariants` | T13; cold and incremental agreement |
| G8 | every landing | `registry`, `docs` for `telos-ast telos-semantic telos-type-meta telos-compiler-artifact telos-core telos-native-meta`, `workspace` | registry laws; rustdoc; Clippy |

G3 commands:

```bash
rg -n '"(Never|Dynamic|Any|Type|TypePack|LabeledTypePack|CompleteTypePack|RecordFields|RecordRow)"\s*(=>|\||\))' telos-ast/src/parser.rs telos-ast/src/ast.rs telos-semantic/src/types/annotation.rs telos-semantic/src/static_domain.rs telos-semantic/src/declarations.rs
```

```bash
rg -n 's == "(Type|RecordFields|TypePack|LabeledTypePack|CompleteTypePack)"' telos-ast/src
```

```bash
rg -n 'DeclarationId::new\(ModuleId::universe|ModuleId::universe\([^)]*\).*"(Type|TypeForm|Kind|Any|Never|Dynamic|SubtypeOf|Testable|Meta)"' telos-semantic telos-core telos-native-meta telos-lsp
```

Classify every match: canonical catalog definitions and synthetic test fixtures are
allowed; semantic builtin recognition, `TypingBuiltins` construction, and native/runtime
association code must consume the catalog's key-to-declaration mapping.

```bash
rg -n 'class\(vm, "Type"\)' telos-core/src
```

G5 command:

```bash
rg -n 'TypePack|LabeledTypePack|CompleteTypePack|RecordFields|PositionalTypePack' -g '*.telos' -g '!**/.telos/**' packages examples telos-core/tests telos-lsp/tests benchmarks
```

The plan/specification source also has a migration guard for obsolete public declaration
forms, not prose that states the removed member is absent:

```bash
rg -n 'CompletePack<.*intrinsic type (Positionals|Labeled)|intrinsic type Fields: *(RecordFields|TypeForm<Kind::Row)' packages/universe docs/specs docs/implementation-spec/type-system-and-callables
```

Expected output is empty except any historical records that are explicitly marked as
superseded; the active plan and normative surface must contain no such proposal.

Registry laws covered by name: T0050–T0063 (G1), T0064–T0065 (G1), T0200–T0205 for the new top type (G1), T0066 (G4), T0067–T0069 (G6). Each table-driven test names the law id in its test name (`t0065_no_subkinding`), so `cargo test -p telos-semantic t006` runs the kind laws.

## 8. Artifact and schema changes

| Landing | Change | Schema |
|---|---|---|
| Phase 1 (T7) | `KindNode` reshaped; `TypeNode::TypeForm`; type graph `KindData` rows | At landing, inspect accepted readers and live constants, then choose the next schema versions. At the checked baseline, metadata is 15, type graph V1/V2 is accepted with V2 written, and semantic-world V4/V5 is accepted; do not assume fixed numeric bumps. |
| Phase 2a (T9) | `StaticValueData::TypePack` in the static-value graph codec (`telos-compiler-artifact/src/semantic/static_value.rs`) | static-value graph schema bumped; `SEMANTIC_WORLD` section schema bumped |
| Phase 3 (T11) | `KindNode::Bound`, `TypeNode::BoundType` | type metadata, type graph, `SEMANTIC_WORLD` section bumped |

`artifacts/universe.telosc` is regenerated by `preflight` in each landing commit.

## 9. Dependencies

| On | For | Kind |
|---|---|---|
| P2 T4 | phase 3 (static `Kind` values, `value_to_kind`) | hard |
| P2 phase 2b | deletion of the legacy bridge (§5.6) | P2 owns the deletion |
| — | P2 needs T2, T5, T6 | P1 provides |
| — | P4 needs T3 (identities), T9–T10 (packs as values) | P1 provides |
| P3 | none | independent |

## 10. Risks

| Risk | Likelihood | Mitigation |
|---|---|---|
| 440-use constant rename hides a semantic change | medium | the rename is its own commit with no logic change; G1 runs before and after |
| Tier-0 knot loops during bootstrap | medium | `Type` recognized by identity (§5.5); a bootstrap test elaborates `universe.typing` with a step budget of 1,000 and asserts completion |
| `PackRepr` leaks into source-visible behavior (error messages, reflection) | medium | presentation never prints it (T8); metadata validation rejects it inside arrows (T7); G4 output comparison |
| User code shadows `Never`/`Dynamic` and changes meaning | low | lexical shadowing is the specified behavior (Universe §19); T3 test pins it |
| Retired-spelling hint mistaken for identity | low | the hint fires only after resolution fails (§5.5 check 3) |
| `TypeForm` formed twice as `Applied` and as dedicated node | low | `intern` of `Applied` with origin `TypeForm` declaration is a debug assertion and a release `Invalid` formation outcome |

## 11. Specification gaps

| Id | Gap | Resolution | Implementation task |
|---|---|---|---|
| SG-P1-1 | How the prelude exports `Dynamic` "as `Boundary::Dynamic`": export lists name declarations, not data cases | **Resolved** in Universe §10.3: the canonical `Dynamic` binding is exported and prelude-flagged; type-position recognition uses identity. | T3 |
| SG-P1-2 | No grammar production for classifier expressions; Generic Constraints §4 says `GenericParameter ":" Kind` | **Resolved** in TLD §6 and Generic Constraints §4: classifier positions accept classifier expressions with dedicated arrow syntax; parser representation remains distinct from semantic result category. | T4 |
| SG-P1-3 | Catalog entries for `domain.invalid-classifier`, `domain.refined-carrier-binder`, `domain.no-static-inhabitants`, `domain.non-first-order-classifier`, `domain.unbound-reference`, `domain.retired-pack-kind`, `domain.retired-row-kind`, `domain.retired-domain` | **Resolved** in the Type-Level and Static Domains diagnostics table. | T4, T5, T11 |
| SG-P1-4 | Historical `Record::Fields` exposes the retired RecordFields/row representation | **Resolved:** remove the public member. Record formation continues to use `Kind::Row(Type)` / internal `RecordRowId`; public structural reflection is Product / UnorderedProduct / UnorderedShape. | T10 |

## 12. Rustdoc obligations

Every new module (`types/classifier.rs`, `types/fits.rs`, `types/kind_value.rs`, `typing_builtins.rs`) starts with `//!` and `#![deny(missing_docs)]`. Every new or changed public item in `kind.rs`, `id.rs`, `store.rs`, `static_value/store.rs`, `ast.rs`, `telos-type-meta/src/kind.rs`, `type_node.rs`, and `telos-native-meta/src/universe.rs` has `///` docs on the item, each field, and each variant, naming the specification section it implements. G8 `docs` must pass.

## 13. Deferred

Variance-aware arrow kinds, implicit kind generalization, higher-rank kinds, rows as `Values(UnorderedShape)` (TDR-0095 Rejected/Deferred). `domain.retired-domain` exists for `<D: Domain, …>` only as a resolver hint (T5), since `Domain` was never shipped.
