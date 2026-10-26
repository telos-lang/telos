# 03 — Signature presentation

A signature is the thing a reader looks at longest. This document specifies how the compiler
turns semantic types, callables, storage, and declarations into a **semantic element
stream** that the frontend renders without parsing. It closes D3, D5, D6, D7, D8 (the data
half) and underpins the line-breaking, hover, and class-side behaviour in
[05](05-declaration-pages.md).

## 1. The problem with the current builders

`phalcom-semantic/src/api_surface.rs` has a family of builders —
`format_callable_signature`, `format_requirement_signature`, `format_declaration_signature`,
`format_field_signature`, `format_declared_field_signature`, `format_variant_signature`,
`format_type_parameters`, `format_where_clause`, `format_constraint`, `format_term`,
`format_declared_type`, `format_kind_syntax` [V]. They repeat the same punctuation pushing,
and they disagree about types: constraint subjects link their trait, but parameter and
return types call `store.format_type(...)` and emit one unlinked `Type` token. Adding a new
builder means choosing again. The remedy is a single presenter that every builder calls.

## 2. `SemanticTypePresenter`

### 2.1 Placement and ownership

The presenter is a compiler service in `phalcom-semantic`, in its own module (for example
`phalcom-semantic/src/presentation/type_presenter.rs`), not a private helper of
`api_surface.rs`. The LSP hover path, Telosdoc, and future reflection viewers must obtain
type spellings from the same implementation (the brief's point about not inventing
spellings independently). `api_surface.rs` becomes a consumer.

```rust
pub struct SemanticTypePresenter<'s> {
    store: &'s TypeStore,
    snapshot: &'s SemanticSnapshot,
    scope: BinderScope,          // which TypeParameterIds map to which PortableApiTargetV1::TypeParameter
    references: ReferenceTableBuilder, // interns PortableApiReferenceV1, returns indexes
}

impl SemanticTypePresenter<'_> {
    pub fn type_term(&mut self, term: &TypeTerm, out: &mut ElementSink);
    pub fn type_id(&mut self, ty: TypeId, out: &mut ElementSink);
    pub fn kind(&mut self, kind: KindId, out: &mut ElementSink);
    pub fn constraint(&mut self, c: &GenericConstraint, out: &mut ElementSink);
    pub fn generic_parameters(&mut self, g: &GenericSignature, out: &mut ElementSink);
    pub fn where_clause(&mut self, g: Option<&GenericSignature>, out: &mut ElementSink);
}
```

### 2.2 Exhaustiveness is a compile-time property

`TypeData` is a large enum (nominal and applied types, unions, tuples, records, pack
families, callables, families, lambdas, `Self`, associated and type-member projections,
`ConstInt`, `StaticData`) [V]. The presenter matches `TypeData` **with no wildcard arm**.
Adding a type form to the store then fails to compile until presentation is decided. That
turns "silently printed as a debug string" into a build error. Forms that are not
documentation-relevant (for example `TypePackConcat`, `CallableFromPacks`) still get an
explicit arm that renders their canonical source-level spelling or, if none exists, a
defined placeholder with a diagnostic counter (§8), never `Debug` output.

### 2.3 Coverage table

| Semantic form | Spelling | Reference emitted |
|---|---|---|
| Nominal type, no arguments | `Object` | `Declaration` |
| Applied nominal type | `List<Int>` | head: `Declaration`; each argument recursively |
| Generic binder | `I` | `TypeParameter { owner, index }` |
| Kind | `Type`, `Type -> Type` | `Foundation(Type)` for the base kind |
| Function / callable type | `(A, B) -> C` | recursive over parameters and result |
| `Self` | `Self` | none (receiver role) |
| Associated projection | `<I as Iterator>::Item` | subject recursively; trait `Declaration`; member `AssociatedType` |
| Type-member projection | `T::Member` | subject recursively; `TypeMember` |
| Union | `A \| B` | each arm recursively |
| Intersection | `A & B` | each arm recursively |
| Exact case | `exact(x)` | `Variant` / `Declaration` |
| Tuple / record | `(A, B)`, `{ a: A }` | recursive; record labels as `Member` role |
| `Any`, `Never`, `Unit` | as spelled | `Foundation(...)` or their `Declaration` (T4 in [02](02-semantic-presentation-model.md)) |
| `Dynamic` | `Dynamic` | `Foundation(Dynamic)` |
| Static terms (`ConstInt`, `StaticData`) | literal spelling | none |
| Pack forms | canonical pack spelling | recursive over elements |

### 2.4 Associated projections (closes D7)

For `TypeData::AssociatedProjection(p)` the presenter emits, in order:

```text
<                   punctuation
<subject type>      recursive (e.g. TypeParameter I)
as                  keyword
<trait>             nominal type, Declaration reference to p.trait_ref.declaration
<trait arguments>   if any, "<" … ">" recursive
>::                 punctuation
<member name>       member role, AssociatedType reference
```

The member name comes from resolving `p.requirement` (an `AssociatedTypeRequirementId`
whose `index` is canonical, doc comment in `phalcom-semantic/src/traits.rs`) against the
owning trait's header to its declared name. This lookup is the presenter's, and the
numeric index never reaches the stream (DS-I6). If a name cannot be resolved — which would
indicate a corrupt snapshot — the presenter emits `Item#<index>`-style diagnostics
**only** as a counted fallback (§8) and the validation harness fails on any occurrence in
fixtures. [O] whether the header exposes the name directly; task A3 settles it.

`TypeStore::format_type` keeps printing the index because it is a debugging and
diagnostics formatter whose output is part of other tests. The fix is the presenter, not a
change to the store's formatter. Nothing in Telosdoc calls `format_type` for display
after Slice A (an acceptance grep, AT-PRES-6).

## 3. Element stream

Signatures are flat sequences of elements, not trees, so the wire stays simple and the
frontend renders in one pass.

```rust
pub enum PortableApiSignatureElementV1 {
    Token {
        role: PortableApiTokenRoleV1,
        text: Box<str>,
        reference: Option<u32>,          // index into section.references
    },
    GroupStart { role: PortableApiGroupRoleV1 },
    GroupEnd,
    /// A break opportunity. Rendered as `flat` when the enclosing group is flat,
    /// as a newline plus indent when the group is broken.
    Break { flat: Box<str> },
}
```

Well-formedness (validated on decode): `GroupStart`/`GroupEnd` balance, nesting depth is
bounded by a limit, `Break` appears only inside a group, and `reference` indexes resolve.

## 4. Token roles

The taxonomy grows from 11 coarse kinds to roles the renderer can map to distinct CSS
variables (D8). `PortableApiTokenKind` is replaced by `PortableApiTokenRoleV1`:

| Role | Examples | Interactive | CSS variable |
|---|---|---|---|
| `Keyword` | `class`, `data`, `trait`, `where`, `as`, `is`, `type` | no | `--syntax-keyword` |
| `Declaration` | the declared name at the head of its own signature | self-anchor | `--syntax-declaration` |
| `NominalType` | `Object`, `Iterator`, `Bound` | yes | `--syntax-type` |
| `TypeParameter` | `I`, `U`, `T` | yes (binder) | `--syntax-type-parameter` |
| `Kind` | `Type`, `Type -> Type` | yes | `--syntax-kind` |
| `Member` | `new`, `Item`, `_upstream`, `lower`, variant names | yes | `--syntax-member` |
| `Receiver` | `Self` | no (context hint) | `--syntax-receiver` |
| `Parameter` | `upstream`, `_` | no | `--foreground` |
| `Mutability` | `mut` | no | `--syntax-mutability` |
| `Operator` | `\|=`, `->`, `<:`, `==` | no | `--syntax-operator` |
| `Punctuation` | `<`, `>`, `(`, `)`, `::`, `,`, `:` | no | `--syntax-punctuation` |
| `Literal` | literal values | no | `--syntax-literal` |
| `Space` | non-breaking text between tokens | no | none |

The old `Identifier`, `Type`, `Constraint`, `Modifier`, `Text` kinds are retired:
identifiers split into `Declaration`/`Member`/`Parameter` by what they name, `Type` into
`NominalType`/`TypeParameter`/`Kind`, `Modifier` into `Mutability` (the only modifier the
signature needs once `@class` goes), `Constraint` into ordinary tokens inside a
`Constraint` group, `Text` into `Space`.

The wire carries **roles, not colours**. Colours are CSS (DS-I11 and [07](07-frontend-architecture.md) §4).
Nominal types never use the destructive/error colour; that was D8.

## 5. Group roles and layout

```rust
pub enum PortableApiGroupRoleV1 {
    Declaration,            // whole header
    GenericParameters,      // <I: Type, U: Type>
    GenericParameter,       // one binder with its kind
    Parameters,             // ( … )
    Parameter,              // one parameter
    Result,                 // -> T
    WhereClause,            // where … 
    Constraint,             // one constraint
    ProductComponents,      // data X( … )
    Component,              // one component
    VariantList,            // data X { … }
    Variant,                // one variant with payload
    Payload,                // ( … ) of a variant
    TypeArguments,          // <A, B> on an applied type
    FunctionType,           // (A) -> B inside a type
}
```

The compiler does **not** insert newlines or indentation (the brief: "the compiler should
not insert presentation newlines"). It marks structure; the renderer decides, from the
available width, which groups break.

### 5.1 Break placement per signature kind

| Signature | Flat form | Break opportunities |
|---|---|---|
| Callable | `new(_: I, _: F) -> Self where I \|= Iterator` | after `(`, between each `Parameter` group, before `)`, before `Result`, before `WhereClause`, between constraints |
| Class header | `class A<I: Type> is Object where I \|= X` | before `WhereClause`; between generic parameters |
| Data product | `data Pair<A: Type, B: Type>(_ first: A, _ second: B)` | after `(`, between `Component` groups, before `)` |
| Data sum | `data T { A, B(_: X) }` | between `Variant` groups; the renderer may elide trailing variants (§5.2) |
| Constraint | `I \|= Iterator<Item>` | none inside one constraint |

Breaking is greedy per group: when a group does not fit, its direct `Break`s become
newlines at one indent level deeper, and child groups are tried flat first. This is the
Wadler/Oppen style the repository's formatter family already follows in spirit; the
algorithm is specified once in [07](07-frontend-architecture.md) §5.

### 5.2 Eliding long variant lists

The renderer may collapse the tail of a `VariantList` after N groups. The compiler marks
each `Variant` group; the renderer counts groups. Eliding is a view decision, so "21 more
variants" is computed, never stored.

## 6. Declaration, storage, and component signatures

### 6.1 Class header (closes D1)

```text
class MappedIterator<I: Type, U: Type> is Object
```

Elements: `Keyword(class) Space Declaration(MappedIterator)@self GenericParameters(...)
Space Keyword(is) Space NominalType(Object)@Declaration(Object)`, plus an optional
`WhereClause`. The `Declaration` token's reference is the symbol's own target (self-anchor,
no hover). `is <superclass>` is **always** present except for the root `Object`, which
emits `class Object`.

### 6.2 Storage (closes D3)

```text
mut _upstream: I
mut _mapper: (<I as Iterator>::Item) -> U
    _done: Bool
```

For a mutable field the stream begins `Mutability(mut) Space`; an immutable field has no
modifier and begins directly with `Member(_done)`. Column alignment of the bare name under
`mut` is a rendering concern; the stream does not pad. A field whose type is unknown emits
only the name; a known type appends `Punctuation(:) Space <type>`. These streams belong to
member signatures; the class header stream does not include storage, because the declaration
shell lays out storage rows itself ([05](05-declaration-pages.md) §3).

### 6.3 Data product (closes the data half of D3/D4)

```text
data Interval<T: Type>(_ lower: Bound<T>, _ upper: Bound<T>)
```

One stream: `Keyword(data) … ProductComponents( Component( Parameter(_) Space Member(lower)
@DataComponent Punctuation(:) Space <type> ) … )`. The `_` is the external label; the
local name `lower` carries the `DataComponent` reference. No `let`, no `field`.

### 6.4 Data sum

```text
data IntervalRelation<T: Type> { BothEmpty, LeftEmpty(_: Interval<T>), … }
```

`VariantList` containing `Variant` groups; each variant's name token is `Member` with a
`Variant` reference; record payload fields use `Parameter`/`Member` with `VariantField`
references where the field has semantic identity.

## 7. Callable signatures and class-side context (closes D5)

The stored callable signature is **context-free**: it never contains `@class` or `Self.`.

```text
new(_: I, _: (<I as Iterator>::Item) -> U) -> Self where I |= Iterator
```

The member records `dispatch_side: Class`. The bundle and renderer qualify it per page
(DS-I5):

| Rendering context | Rendered receiver |
|---|---|
| Class page, class-side member | `Self.new(…)` |
| Metaclass page | `new(…)` |
| Instance method on a class page | `next()` (no receiver) |
| Search result / hover for a class-side member | `MappedIterator.new(…)` |

`Self.` is injected by the renderer as a `Receiver`-role prefix, not stored. The returned
`Self` stays as a `Receiver` token in the type position and is contextually the instance
type. Because the presentation treats the qualifier as a view decision, a future change to
how class-side dispatch is spelled needs no artifact change.

## 8. Fallback accounting

Every point where the presenter cannot produce a precise element (unresolved associated
name, an intrinsic with no spelling) increments a named counter in a
`SignaturePresentationReport` returned alongside the stream and logged through
`telos-observability` ([`docs/implementation-spec/telosdoc/observability.md`](../telosdoc/observability.md)).
The Universe documentation build fails (not warns) when the fallback counter is non-zero
under `--check`, so a regression to `::0`-style output cannot ship quietly.

## 9. Inferred types and `Unknown`

The helper `format_declared_type` currently maps `Dynamic` and `Unknown` to `"Any"` [V],
which asserts a type the author did not write. The presenter instead:

- emits the declared type when `DeclaredTypeState::Known`;
- emits `Dynamic` as a `Foundation(Dynamic)` reference for `DeclaredTypeState::Dynamic`;
- **omits** the `: T` suffix for `Unknown`, rather than fabricating `Any`.

Provenance (declared / inferred / native) is on the member (`type_provenance`,
[02](02-semantic-presentation-model.md) §5.1), not in the token stream.

## 10. Migration of the existing builders

| Existing function | Disposition |
|---|---|
| `format_type_parameters`, `format_kind_syntax` | folded into `generic_parameters` / `kind` |
| `format_where_clause`, `format_constraint`, `format_term` | folded into `where_clause` / `constraint` / `type_term` |
| `format_declared_type` | removed; callers use `type_term` on the fact's state |
| `format_callable_signature`, `format_requirement_signature` | one `callable_signature` builder; requirement vs implementation differ only in input |
| `format_declaration_signature` | `declaration_header`, per shape |
| `format_field_signature`, `format_declared_field_signature` | `storage_signature` and `component_signature` |
| `format_variant_signature` | `variant_signature` |
| `is_operator` | stays; moves to member-kind derivation |

Existing unit tests for these live in `phalcom-semantic/tests/semantic/documentation.rs`
[V]; they are rewritten against the element stream rather than preserved by shim.
