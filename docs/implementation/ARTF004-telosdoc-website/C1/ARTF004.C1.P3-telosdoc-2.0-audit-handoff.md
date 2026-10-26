# Telosdoc 2.0 implementation audit

**Repository:** `aureat/phalcom-lang`  
**Audited branch:** `main`  
**Confirmed head:** `985d567fd3cff76cd2ef2b5df0c26353e52b62c0`  
**Audit basis:** exact-file reads from that revision, the implementation delta since the previous audit, focused tests recorded in the repository, and the new failure ledger.

Per your clarification, I am **not treating backward compatibility with any earlier `PRESENTATION` representation as a requirement**. There is no need for a `PRESENTATION_SCHEMA_V2` merely because the structure changed. The rich representation can and should become the definition of **V1**. In fact, that freedom should be used more aggressively than the current implementation does.

---

# 1. Executive verdict

The implementation establishes the **correct architectural direction**, but Telosdoc 2.0 is **not yet architecturally complete** and should not be considered the final V1 contract.

The strongest parts are now real rather than aspirational:

- API enumeration is no longer fundamentally driven by documentation comments.
- Undocumented nominal declarations can appear.
- Classes, traits, data declarations and enums receive real declaration kinds.
- Higher-kinded generic parameter kinds and `where` constraints are now rendered.
- Direct inheritance and conformance edges exist.
- Subclass and conformer inverse relationships are derived.
- `package.namespace = "universe"` is accepted for the trusted compiler Universe source root while remaining forbidden to ordinary packages.
- `archon doc` has a default Universe-inclusion policy.
- Semantic signature spans are rendered with a substantially better visual vocabulary.
- The implementation has focused test coverage and, importantly, the implementation session recorded its own unresolved blockers rather than declaring false completion.

However, several foundational problems remain.

The most important are:

| Severity | Finding | Assessment |
|---|---|---|
| **P0** | API identities are display-path strings rather than stable artifact identities | Architectural correctness defect |
| **P0** | Public documentation does not filter member visibility | Can expose private/package/module members |
| **P0** | Method overloads can collide on the same member anchor/signature ID | Incorrect output / duplicate anchors |
| **P0** | New rich bundle path discards parts of existing Telosdoc data | Params, returns, examples, semantic links regress |
| **P0** | Universe documentation is still absent from the committed Universe artifact | Original Universe-doc requirement not delivered |
| **P0** | Cross-package/Universe type linking is structurally unsupported | Explicit user requirement not delivered |
| **P0** | `PRESENTATION` API arrays are not properly bounded/validated during decode | Malformed artifact can request pathological allocations |
| **P1** | Type expressions are flattened to strings | Prevents rich nested type linking and semantic rendering |
| **P1** | Conformance export is only a shallow edge | No conditional conformance, witness, associated binding or impl members |
| **P1** | API inventory omits supported entity families | Type members, associated types, static cases, module bindings, etc. |
| **P1** | Signature projection is not fully source-faithful | Loses local parameter names, rest form, alias RHS, generic superclass application, authored/inferred distinction |
| **P1** | Member output is not deterministic | Source-backed `SurfaceMap` iteration is `HashMap` iteration |
| **P1** | React renderer still lacks actual Telos code highlighting and semantic wrapping | Visual target only partially achieved |
| **P1** | `archon doc` rebuilds the React app with `pnpm` | Wrong distribution/runtime model for future users |
| **P1** | Universe source root is accepted by Archon, but canonical Universe compilation identity is still unresolved | `archon check packages/universe` still fails later |

The repository's own current `CHECKPOINT.md` describes P3 as **PARTIAL**, and that is the correct status.

The important conclusion is:

> **Do not polish the website further before fixing the V1 semantic identity and data model.**

The current implementation is close enough that visual work is tempting, but the major remaining defects are at the compiler/artifact boundary.

---

# 2. Requirement-by-requirement status

## 2.1 Original requested functionality

| Requirement | Current status | Audit |
|---|---|---|
| Undocumented declarations exported | **Partially implemented** | Works for nominal declarations and several member categories, but API enumeration is still incomplete |
| Trait conformances exported | **Partially implemented** | `ConformsTo` edges exist, but conformances are not first-class API entities |
| Full signatures | **Partially implemented** | Generics, parameter types, returns, kinds and `where` clauses improved; several important pieces remain |
| Type bounds | **Mostly started** | Generic kinds and constraints render; type references inside them remain incomplete |
| Declaration types | **Partial** | Mostly formatted textual types rather than structured semantic type expressions |
| Class inheritance | **Implemented at direct-edge level** | Direct parent and direct subclasses exist |
| Superclasses and subclasses visible | **Implemented, limited** | Direct relationships only; no inherited-member provenance or rich hierarchy |
| Parent/ownership of declaration | **Incomplete** | Module path exists; stable ownership graph is not fully modeled |
| Highlighted declaration head | **Implemented at basic token level** | Semantic token styling exists |
| Highlighted method names | **Incomplete** | Ordinary method name uses generic `identifier`; no method-definition token role |
| Telos-like declaration rendering | **Partially implemented** | Much better, but signatures are flattened and forced onto one horizontal line |
| All types clickable | **Not implemented** | Most type tokens have `target: None` |
| Universe docs available by default | **Wired but not operational** | Current Universe artifact has no `PRESENTATION` section |
| Click from package types into Universe docs | **Not implemented** | Cross-package targets are deliberately discarded |
| `archon` usable inside `packages/universe` | **Manifest issue fixed, workflow still broken** | Reserved namespace error is gone; semantic compilation fails later |

The feature has moved substantially forward, but most remaining gaps cluster around the exact things that distinguish a real compiler-backed API explorer from a decorated declaration list.

---

# 3. What was implemented well

Several design decisions should be retained.

## 3.1 Compiler-owned API enumeration is the right boundary

The introduction of:

```text
phalcom-semantic/src/api_surface.rs
```

is the correct architectural move.

The new:

```rust
pub struct ApiSurfaceProjection {
    pub symbols: Vec<PortableApiSymbol>,
    pub signatures: Vec<PortableApiSignature>,
    pub relationships: Vec<PortableApiRelationship>,
    pub total_eligible: usize,
}
```

separates API existence from documentation-comment existence.

That directly fixes the original conceptual problem where:

```text
no documentation record
        ↓
no site entry
```

was effectively true.

The current implementation now enumerates from semantic state and attaches documentation optionally.

That boundary should remain.

---

## 3.2 Undocumented declarations are genuinely represented

In `build_api_surface`, nominal declarations come from:

```rust
source_module.structure.declaration_sources
```

and are included independently of:

```rust
snapshot.documentation.get(...)
```

The tests explicitly cover an undocumented class.

That is a substantive improvement.

The frontend also has an explicit `"Undocumented."` presentation instead of simply dropping the item.

---

## 3.3 Generic declaration headers have improved after the initial implementation

The current head is ahead of the P3 checkpoint documentation here.

`api_surface.rs` now has explicit support for:

```text
<T: Type>
<F: Type -> Type>
where ...
Self |= Trait<F>
Subtype constraints
Equivalent constraints
```

For the target example:

```telos
trait Applicative<F: Type -> Type>
    where Self |= Functor<F>
```

the implementation can now reproduce the essential textual shape.

That part is moving in the correct direction.

---

## 3.4 Direct hierarchy relationships are sensibly centralized

`Inherits` and `ConformsTo` are stored as relationship edges, and the bundle derives inverse indexes:

```text
Inherits
    → subclasses

ConformsTo
    → implementedBy
```

This is preferable to storing redundant descendant arrays in every artifact symbol.

Keep this inverse-index approach.

---

## 3.5 The Universe manifest fix has a sound security shape

The original error:

```text
invalid `package.namespace`: `universe` is a reserved import root
```

is fixed at the manifest layer through:

```rust
ManifestAuthority {
    Ordinary,
    CompilerBuiltin,
}
```

and the built-in authorization additionally checks:

```rust
BUILTIN_UNIVERSE.matches(
    package_name,
    namespace,
    version
)
```

The authority is derived from the configured compiler Universe source root rather than accepting any package named `universe`.

Tests cover:

- ordinary `universe` rejection;
- `core` / `std` rejection;
- reserved dependency aliases;
- copied Universe manifests remaining ordinary;
- the canonical Universe manifest receiving built-in authority.

This is substantially better than a simple namespace exception.

---

# 4. P0 — API identity is currently wrong

This is the most important architectural issue in the implementation.

## 4.1 Current implementation

`api_surface.rs` builds declaration IDs as:

```rust
fn declaration_symbol_id(declaration: &DeclarationId) -> String {
    let module = declaration
        .module
        .path
        .components()
        ...
        .join(".");

    format!("{module}.{}", declaration.name)
}
```

and top-level symbols similarly use:

```rust
format!("{module_id_str}.{decl_name}")
```

The portable DTO then stores:

```rust
pub struct PortableApiSymbol {
    pub id: Box<str>,
    ...
}
```

and relationships use:

```rust
pub struct PortableApiRelationship {
    pub source: Box<str>,
    pub target: Box<str>,
    ...
}
```

These are **display paths masquerading as semantic identities**.

That is not robust enough.

## 4.2 This directly contradicts the existing Telosdoc implementation specification

`docs/implementation-spec/telosdoc/presentation-artifact.md` already says:

> use existing stable artifact identity types

and explicitly forbids:

```text
display-name path as identity
```

The new implementation violates that rule.

This should be fixed while V1 is still unfrozen.

## 4.3 Why it matters immediately

Suppose two packages expose:

```text
collections.Vector
```

The current relationship endpoint:

```text
collections.Vector
```

does not say which package owns it.

Likewise:

```text
errors.Error
```

cannot distinguish:

```text
universe@X/errors.Error
foo@Y/errors.Error
```

This is the underlying reason cross-package type linking remains awkward.

The bundle currently works around the problem by simply deleting targets outside the current bundle.

That avoids 404s but does not solve API navigation.

## 4.4 Recommended V1 representation

Use the stable identity types already present in the compiler.

Conceptually:

```rust
pub enum PortableApiEntityRefV1 {
    Module(StableModuleRef),
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
    Field(StableFieldRef),
    DataComponent(StableDataComponentRef),
    Variant(StableVariantRef),
    VariantField(StableVariantFieldRef),
    AssociatedType(StableAssociatedTypeRequirementRef),
    TypeMember(StableTypeMemberRef),
    StaticDomain(StableStaticDomainDeclarationRef),

    Conformance(StableImplRef),

    ModuleBinding {
        module: StableModuleRef,
        name: Box<str>,
    },
}
```

`StableImplRef` already exists in the semantic/artifact identity infrastructure and is already used by:

```text
StableCallableOwnerRef::Conformance(StableImplRef)
```

No new ad-hoc identity system is necessary.

Then:

```rust
pub struct PortableApiRelationshipV1 {
    pub source: PortableApiEntityRefV1,
    pub target: PortableApiEntityRefV1,
    pub kind: PortableApiRelationshipKindV1,
}
```

Display strings should be **derived presentation fields**, not identity.

---

# 5. P0 — cross-package and Universe linking is not actually implemented

This directly affects one of your main requirements.

## 5.1 Current bundle intentionally removes external targets

`telos-doc-site/src/bundle.rs` currently says:

```rust
// A bundle is self-contained: a target it does not publish ...
// is unlinked text, not a dangling link.

if let Some(target) =
    t.target.as_deref()
        .filter(|target| resolvable.contains(target))
{
    ...
}
```

Therefore:

```telos
fn parse(_ value: String) -> Result<Int, Error>
```

cannot produce clickable `String`, `Result`, `Int`, or `Error` when those types belong to Universe unless those declarations are in the same package bundle.

The `archon` collection may contain a Universe bundle, but the producer has already discarded those targets.

## 5.2 The collection layer also lacks enough identity

The frontend collection builds:

```typescript
const allIds = new Set<string>();
```

across every package.

That is insufficient.

Two packages may legitimately have the same local symbol path.

A target cannot just be:

```typescript
target: "collections.Vector"
```

It must identify the package as well.

## 5.3 Correct target

The bundle should carry something conceptually equivalent to:

```typescript
type ApiSymbolRef = {
  package: PackageRef;
  symbol: StableApiEntityRef;
};
```

The React router should then resolve:

```text
ApiSymbolRef
    ↓
DocumentationCollection index
    ↓
package route + human-readable slug
```

The URL can remain readable.

Identity and URL are different concerns.

---

# 6. P0 — public documentation can export non-public members

This is a correctness issue.

The implementation correctly applies public filtering to the **top-level declaration**:

```rust
let exported = is_exported(module_id, decl_name);

if retention == DocumentationRetentionV1::Public && !exported {
    continue;
}
```

But once the declaration is included, its members are enumerated without checking their member visibility.

For callables it iterates:

```rust
surface.instance.callable_signatures
surface.class.callable_signatures
```

and fields via:

```rust
surface.instance.fields_by_name
```

but does not consult:

```rust
surface.instance.callable_visibility
surface.class.callable_visibility
surface.instance.field_visibility
```

Those visibility tables already exist.

Therefore:

```telos
public class Client {
    public run() { ... }

    private secret() { ... }

    package internalHelper() { ... }
}
```

can potentially yield all three members under `DocumentationRetentionV1::Public`.

That is not an acceptable definition of public API documentation.

### Required invariant

For `Public` retention:

```text
public declaration
  +
member is semantically public
  =
included member
```

For `All`:

```text
all declarations + all supported members
```

Do not infer member visibility from owner visibility.

---

# 7. P0 — overloaded methods can collide

This is a concrete bug.

Variants correctly use their complete selector:

```rust
let anchor =
    format!("{}:variant", variant_id.selector.encode());
```

Methods do not.

Instance methods use:

```rust
let anchor =
    format!("{member_name}:instance");
```

Class methods use:

```rust
let anchor =
    format!("{member_name}:class");
```

Trait requirements use the same base-name strategy.

Telos selectors distinguish more than their base names.

These can be distinct callables:

```telos
foo(_ value: Int)
foo(name: String)
foo(_ a: Int, _ b: Int)
```

but all may collapse onto:

```text
foo:instance
```

Consequences:

1. Member anchors collide.
2. `signature_id` collides.
3. The `BTreeMap<String, PortableApiSignature>` silently replaces an earlier signature with the later one.
4. The bundle can emit duplicate member anchors.
5. Frontend schema validation can reject the resulting bundle.

This needs to use the canonical selector.

For example:

```text
foo(_):instance
foo(name):instance
foo(_,_):instance
```

or, preferably, make the callable's stable identity authoritative and derive a collision-safe URL anchor from it.

---

# 8. P0 — the rich API bundle currently loses Telosdoc information

This is probably the most important functional regression.

`generate_bundle()` now has two completely separate paths:

```rust
if !input.section.symbols.is_empty() {
    return generate_bundle_from_api_surface(input);
}
```

Otherwise it uses the old records-based `SiteModel`.

The new rich path does **not join the API surface back to the documentation records**.

## 8.1 Concrete lost fields

For members the new code emits:

```rust
m_obj.insert("params".into(), json!([]));
```

It does not export resolved:

```text
@param
@returns
@raises
```

documentation.

For declarations:

```rust
sym_obj.insert("examples".into(), json!([]));
sym_obj.insert("seeAlso".into(), json!([]));
```

despite `PortableDocumentationRecordV1` already retaining examples and directives.

That means adding the semantic API surface has accidentally caused the richer output path to drop existing Telosdoc features.

## 8.2 Semantic prose links are also bypassed

The old path builds:

```text
LinkIndex
Resolver
body_of(...)
```

The new path copies:

```rust
body_markdown
```

directly from the API symbol.

It does not join `PortableDocumentationRecordV1.references` through the existing semantic-link machinery.

The React `DocumentationBody` only understands normal Markdown hrefs that already happen to equal known symbol IDs.

That is not equivalent to compiler-resolved Telosdoc semantic references.

## 8.3 Correct architecture

There should be **one composition phase**:

```text
Portable API surface
        +
Portable documentation records
        +
semantic relationships
        ↓
ApiDocumentationModel
        ↓
        ├── React bundle
        ├── static site
        ├── search index
        └── future IDE/reflection consumers
```

Not:

```text
records → old site model

API surface → separate new bundle model
```

The current dual architecture is the root cause of several inconsistencies.

---

# 9. P1 — supported API entity families are still missing

`PortableApiSymbolKind` contains:

```text
Module
Class
Trait
Data
Enum
TypeAlias
Function
Method
Property
Variant
Field
AssociatedType
TypeMember
StaticCase
Constant
```

But `build_api_surface()` currently emits none of the following:

```text
AssociatedType
TypeMember
StaticCase
Property
Function
Constant
```

The implementation contains **zero producer paths** for these kinds.

That is particularly notable because the semantic source index already retains:

```rust
pub declaration_sources
pub callable_sources
pub field_sources
pub type_member_sources
```

and Telosdoc's documentation attachment system supports additional owner categories beyond those currently exported by `api_surface`.

So the API inventory is no longer documentation-comment-driven, but it is still not yet **complete**.

### Required inventory audit

V1 should explicitly enumerate support for:

- modules;
- classes;
- traits;
- data declarations;
- sum variants;
- variant fields;
- product components;
- aliases;
- ordinary module bindings;
- constants;
- functions;
- stored fields;
- properties/accessors if semantically distinct;
- instance callables;
- class-side callables;
- constructors;
- operators;
- associated types;
- type members;
- static domains;
- static cases;
- conformances;
- conformance-owned callables.

Anything supported by the language but intentionally excluded should be explicitly specified.

---

# 10. P1 — conformances are far too shallow

Conformance support is only partially implemented.

Current code does:

```rust
for (_, contribution) in snapshot.conformance_index.iter() {
    if contribution.target.declaration() == decl_id {
        let trait_id = &contribution.trait_ref.declaration;
        ...
        relationships.push(
            ConformsTo(declaration, trait_declaration)
        );
    }
}
```

That retains only:

```text
implementing nominal declaration
        →
trait declaration
```

It discards most of the actual conformance semantics.

But `ConformanceContribution` already carries:

```rust
pub impl_id: ImplId,
pub source_module: ModuleId,
pub trait_ref: TraitRef,
pub target: ConformanceTarget,
pub target_head: TypeId,
pub generic_signature: Option<GenericSignature>,
pub authorized: bool,
pub eligible: bool,
pub source: SemanticSourceSpan,
...
```

The repository also has witness plans, associated-type binding information, and conformance-owned callables.

## 10.1 Example loss

A conformance equivalent to:

```telos
impl<T> Collection<T> |= Iterable<T>
    where T |= Comparable
```

currently becomes conceptually:

```text
Collection → Iterable
```

The documentation loses:

```text
<T>
<T>
where T |= Comparable
source impl identity
associated type bindings
implemented requirements
witness callables
```

That is not enough for a rich API website.

## 10.2 Conformance should be first-class

Use:

```rust
PortableApiEntityRefV1::Conformance(StableImplRef)
```

and an entity resembling:

```rust
pub struct PortableApiConformanceV1 {
    pub id: StableImplRef,

    pub target: PortableApiTypeExprV1,
    pub trait_ref: PortableApiTraitRefV1,

    pub generics: Box<[PortableApiGenericParameterV1]>,
    pub constraints: Box<[PortableApiConstraintV1]>,

    pub associated_bindings:
        Box<[PortableAssociatedTypeBindingV1]>,

    pub witnesses:
        Box<[PortableConformanceWitnessV1]>,

    pub documentation:
        Option<PortableDocumentationOwnerV1>,
}
```

Then pages can show:

> **Conforms to** `Functor<F>` where `Element |= Comparable`

and expand into the actual satisfaction map.

---

# 11. P1 — signature representation is improved but still incomplete

The current head can render substantially more than the first implementation, but it is still primarily a formatted-text projection.

## 11.1 Ordinary callable signatures use effective type knowledge

`format_callable_signature()` uses:

```rust
TypeKnowledge
```

and then:

```rust
store.format_type(...)
```

Unknown parameter types become:

```text
Any
```

That is dangerous presentation semantics.

An omitted annotation is not equivalent to the author writing:

```telos
: Any
```

Similarly, inferred and declared return types are not the same thing.

The repository already has the more appropriate source-owned representation:

```rust
CallableSemanticSignature {
    callable,
    owner,
    side,
    selector,
    generics,
    parameters: Box<[CallableParameterSemantic]>,
    declared_return,
    inferred_return,
    source,
    effects,
    raises,
    ...
}
```

Use that.

---

## 11.2 Local parameter names are lost

For ordinary callables the formatter uses:

```rust
param.external_label
    .as_ref()
    .map_or("_", ...)
```

but ignores:

```rust
param.local_name
```

Thus:

```telos
foo(_ value: String)
```

can become:

```telos
foo(_: String)
```

That is not source-faithful.

A rich documentation signature should preserve both external and local parameter spellings where the language syntax distinguishes them.

---

## 11.3 Rest/variadic mode is ignored

`CallableParameter` contains:

```rust
pub rest: RestMode
```

but the signature renderer does not use it.

That is a missing part of the callable contract.

---

## 11.4 Generic superclass applications are lost

The hierarchy contains both:

```rust
superclass: DeclarationId
```

and:

```rust
supertype_template: GenericSupertypeTemplate
```

The current documentation projection uses only:

```rust
snapshot.hierarchy.superclass(decl_id)
```

Therefore an inheritance declaration such as conceptually:

```telos
class Child<T> is Base<T>
```

risks being represented only as:

```telos
class Child<T> is Base
```

The generic supertype template is the richer authority and should be projected.

---

## 11.5 Type aliases omit their RHS

`TypeAliasInfo` already contains:

```rust
pub generic_signature
pub form: TypeId
pub structural_form
pub dependencies
```

but `format_declaration_signature()` treats aliases as:

```text
type Alias<T>
```

without rendering:

```text
= TargetType<T>
```

That is a significant omission from a declaration header.

---

# 12. P1 — most types are still not clickable

This is distinct from cross-package routing.

Even **within one package**, most type references have no semantic target.

For callable parameters:

```rust
PortableApiSignatureToken {
    kind: Type,
    text: type_str,
    target: None,
}
```

For returns:

```rust
target: None
```

For field types:

```rust
target: None
```

For generic conformance arguments:

```rust
target: None
```

Only some special cases currently receive targets, principally:

- the declaration itself;
- superclass;
- trait declaration in a `where ... |= Trait` constraint.

So the frontend's link rendering infrastructure is substantially ahead of the producer.

---

# 13. Flattened type strings are the underlying problem

The implementation currently does:

```rust
store.format_type(type_id)
```

and emits the result as one token.

Suppose the type is:

```telos
Result<Vector<String>, ParseError>
```

A single token cannot independently link:

```text
Result
Vector
String
ParseError
```

even if the compiler knows every target.

This should not be solved by parsing the formatted string in TypeScript.

The compiler must export a type-expression structure.

For example:

```rust
pub enum PortableApiTypeExprV1 {
    Named {
        declaration: StableDeclarationRef,
        arguments: Box<[PortableApiTypeExprV1]>,
    },

    TypeParameter {
        owner: PortableGenericOwnerV1,
        ordinal: u32,
        display_name: Box<str>,
    },

    SelfType,

    Function {
        parameters: Box<[PortableApiTypeExprV1]>,
        result: Box<PortableApiTypeExprV1>,
    },

    Tuple {
        elements: Box<[PortableApiTypeExprV1]>,
    },

    Applied {
        constructor: Box<PortableApiTypeExprV1>,
        arguments: Box<[PortableApiTypeExprV1]>,
    },

    Projection {
        base: Box<PortableApiTypeExprV1>,
        member: StableTypeMemberRef,
    },

    // Exact variants required by Telos's real type algebra.
}
```

Alternatively, reuse the existing portable type machinery where that can cleanly represent documentation types.

The important rule is:

> **Never convert a semantic type to display text and then try to recover semantic structure from the text.**

---

# 14. P1 — rich API artifact output is not deterministic

The documentation architecture says presentation encoding must be deterministic.

Top-level symbols are explicitly sorted:

```rust
symbols.sort_by(...)
```

and relationships are sorted.

But members are populated from:

```rust
surface.instance.callable_signatures.iter()
surface.class.callable_signatures.iter()
surface.instance.fields_by_name.iter()
```

`SurfaceMap` uses:

```rust
source: HashMap<K, V>
```

for source-built semantic surfaces.

Its iterator is therefore a `HashMap` iterator.

The resulting:

```rust
PortableApiSymbol.members
```

is not sorted before serialization.

`PresentationSectionV1::encode()` only canonically sorts documentation records.

Therefore two equivalent compiler processes can produce different member ordering and consequently different artifact bytes.

That violates the intended deterministic presentation contract.

### Fix

After constructing each symbol:

```rust
members.sort_by(...)
```

using stable semantic order, preferably:

1. source declaration order where semantically meaningful and stable;
2. otherwise stable identity / encoded selector order.

Then validate that serialized arrays are canonically ordered.

---

# 15. P0 — artifact decoding does not adequately bound new API tables

This is an implementation-quality issue worth fixing before V1 freezes.

`PresentationSectionV1::decode_with_allocation_budget()` reads:

```rust
let symbol_count =
    input.reader.read_u32()? as usize;

let mut symbols =
    Vec::with_capacity(symbol_count);
```

and similarly for:

```text
signature_count
relationship_count
```

Unlike the generic `Wire for Vec<T>` implementation elsewhere in the artifact codec, these counts are not checked before capacity allocation against:

```text
max_semantic_entries_per_family
items_left
remaining bytes
allocation budget
```

A malformed short payload can encode an enormous `u32` count before providing any corresponding rows.

The decoder can then attempt a pathological allocation.

This bypasses the careful bounded-collection pattern already present in `module_world.rs`:

```rust
if count > T::collection_limit(...)
    || count > input.reader.remaining()
    || count > input.items_left
{
    return Err(...);
}

input.items_left -= count;

let mut values =
    input.allocations.vector::<T>(count)?;
```

The presentation decoder should use the same discipline.

---

# 16. P1 — the artifact has essentially no API referential validation

`PresentationSectionV1` currently decodes API structures but does not perform a semantic structural validation pass.

There should be validation for at least:

```text
unique symbol identities
unique signature identities
unique member identities / anchors
signature_id → existing signature
relationship source → valid entity
relationship target → valid local or external stable entity
token target → valid stable target
superclass → valid declaration target
conformance → valid conformance/trait target
member owner consistency
no duplicate canonical relationships
canonical ordering
visibility enum consistency
coverage bounds
```

Currently several of these are only detected later, if at all, by frontend Zod parsing.

That is too late.

An invalid `.telosc` presentation section should fail as an invalid presentation section.

---

# 17. Coverage calculation is currently not authoritative

`project_documentation_section()` currently computes:

```rust
documented_symbols =
    records.len();

total_symbols =
    api_surface.total_eligible.max(records.len());
```

That `max(...)` is a red flag.

It is masking disagreement between two different concepts rather than proving a coverage invariant.

The documentation record population and API inventory do not currently enumerate exactly the same entity families.

For example, documentation may contain owners the API surface does not export.

Therefore:

```text
records.len()
```

is not necessarily:

```text
number of API entities considered documented
```

### Correct model

Construct the eligible stable entity set first:

```text
eligible_public_api_entities
```

Then:

```text
documented =
eligible_entities
∩
documentation_record_owners
```

Coverage becomes:

```text
documented.len() / eligible.len()
```

with optional category breakdowns:

```text
modules
types
members
conformances
type members
```

No `max()` should be needed.

---

# 18. The current frontend is a useful foundation, but not yet the requested rich site

## 18.1 Good parts

`ApiSignature` now provides distinct styling for:

```text
keyword
identifier
punctuation
type
typeParameter
parameter
constraint
modifier
literal
operator
```

That is materially better than plain code text.

The class/trait pages now surface:

```text
Extends
Conforms to
Subclasses
Implemented by
```

The general page structure is solid.

---

## 18.2 Method names still do not have semantic highlighting

Ordinary method definitions are emitted as:

```rust
PortableApiTokenKind::Identifier
```

rather than something like:

```text
Method
DeclarationName
CallableDefinition
```

So method names cannot receive dedicated syntax styling distinct from arbitrary identifiers.

I would add a semantic role dimension rather than endlessly expanding token kinds:

```rust
pub enum PortableApiTokenRoleV1 {
    Definition,
    Reference,
    Label,
    ParameterDefinition,
    TypeParameterDefinition,
}
```

Then a token can be:

```text
kind = Method
role = Definition
```

---

## 18.3 Code examples are still completely unhighlighted

The React routes currently render:

```tsx
<pre>
  <code>{example.code}</code>
</pre>
```

There is no Shiki dependency in `apps/telos-docs/package.json`.

So the requested highlighted Telos code blocks are still absent.

This should use a Telos grammar and a build-time or deterministic client-side highlighter.

---

## 18.4 Signatures do not wrap semantically

`ApiSignature` uses:

```text
whitespace-pre
overflow-x-auto
```

This means long signatures remain one horizontally scrolling line.

That is the opposite of the ScalaDoc-like goal for complex generic declarations.

The semantic signature needs break opportunities, such as:

```text
after comma in generic list
after comma in parameter list
before `where`
between constraints
before long return type
```

This is another reason to export structured signatures rather than a flat sequence of strings.

---

## 18.5 Member signatures currently create nested links

`MemberList` wraps the whole signature in:

```tsx
<a href={`#${member.anchor}`}>
    <ApiSignature ... />
</a>
```

But `ApiSignature` can itself emit:

```tsx
<a href="...">
```

or a Router `<Link>` for type references.

Once rich type linking is completed this results in nested interactive links.

That is invalid HTML and produces unpredictable browser/accessibility behavior.

The member permalink should be a separate adjacent control:

```text
[#]  map<T>(...) -> Result<T, Error>
```

not a wrapper around the semantic signature.

---

## 18.6 Property support is inconsistent even at the frontend

The Zod schema accepts:

```text
group = "properties"
kind = "property"
```

but `MemberList.GROUPS` does not include a `properties` section.

Even once the compiler starts emitting properties, they would not be grouped into the visible member sections.

This is a smaller issue, but it demonstrates that the schema and renderer are not yet locked together.

---

# 19. Universe integration audit

This area has two separate problems.

## 19.1 Reserved namespace handling: fixed

The original namespace rejection is genuinely resolved.

That portion can be considered successful.

---

## 19.2 `archon` on the Universe source package is still not generally functional

The repository's new failure ledger records:

```text
F-001: archon check packages/universe fails
```

The failure is no longer manifest parsing.

The trusted Universe source root enters the normal package pipeline and receives a `ResolvedProjectId`.

But Universe-specific compiler behavior is keyed on the canonical Universe module identity.

Consequently things such as intrinsic bindings and access rules do not recognize the source package as the canonical Universe.

The failure ledger specifically traces examples such as `Pack`.

So the original symptom moved from:

```text
manifest rejects universe
```

to:

```text
Universe source package is accepted
but compiled under the wrong semantic identity
```

That is progress, but not closure.

### Correct solution

The trusted Universe root needs an Archon boundary route into the canonical Universe build/check path, or the package planning model must have a first-class trusted built-in root identity.

Do **not** make random `ResolvedProjectId` packages look like Universe by checking paths inside semantic rules.

---

# 20. Universe documentation is still not actually available by default

The new CLI policy is right:

```rust
if !args.no_universe
    && package != "universe"
{
    universe_bundle(...)
}
```

The intended source is also right:

```text
toolchain universe.telosc
```

rather than recompiling Universe source for every documentation command.

But the repository's own P3 checkpoint states that the committed:

```text
artifacts/universe.telosc
```

has no `PRESENTATION` section.

The current behavior is therefore:

```text
archon doc
    ↓
attempt Universe documentation
    ↓
no presentation section
    ↓
warning
    ↓
Universe omitted
```

Thus the requirement:

> Universe documentation should be available by default.

is **not delivered in the current checked-in toolchain**.

### Required closure

The canonical Universe artifact build must invoke the same API/documentation presentation projection used for ordinary packages.

Then regenerate:

```text
artifacts/universe.telosc
```

and make absence of expected Universe documentation a toolchain-integrity error for a documentation-capable toolchain, not an ordinary warning.

---

# 21. `PRESENTATION` V1 should be cleaned up now, not layered further

Your clarification changes my recommendation significantly.

There is no reason to carry the current transitional dual representation into future Telos.

## Remove the records-only V1 constructor

Current code contains:

```rust
PresentationSectionV1::new(
    retention,
    coverage,
    records,
)
```

which creates:

```text
symbols = []
signatures = []
relationships = []
records = [...]
```

That makes V1 have two fundamentally different semantic shapes.

Remove it.

There should be one complete V1.

---

## Remove bundle fallback behavior

Current:

```rust
if !section.symbols.is_empty() {
    rich_api_path()
} else {
    legacy_records_path()
}
```

should disappear.

There should be:

```text
PresentationSectionV1
       ↓
validate
       ↓
compose ApiDocumentationModel
       ↓
render
```

exactly once.

---

## Make the frontend V1 schema strict

The React schema currently has compatibility-shaped defaults such as:

```typescript
subclasses: z.array(...).default([])
implementedBy: z.array(...).default([])
relationships: z.array(...).default([])
```

and still allows generic:

```text
kind = "declaration"
```

If V1 has never been public, there is little value in hiding incomplete producers behind defaults.

Make V1 require its canonical rich shape.

Missing fields should fail the build.

That will prevent compiler and renderer from drifting silently.

---

# 22. Recommended final V1 architecture

I would reshape the current implementation into this architecture:

```text
SemanticSnapshot
 │
 ├── declaration authority
 ├── callable signatures
 ├── type algebra
 ├── hierarchy
 ├── conformances
 ├── associated/type members
 ├── visibility
 └── source index
 │
 ▼
ApiSurfaceIndex
 │
 │ stable entities only
 │
 ├── entities
 ├── semantic signatures
 ├── typed relationships
 └── visibility / origin
 │
 ├──────────────┐
 │              │
 ▼              ▼
DocumentationIndex
               authored docs
               directives
               examples
               semantic links
 │              │
 └──────┬───────┘
        ▼
ApiDocumentationModel
        │
        ▼
PRESENTATION V1
        │
        ├── source-free artifact consumer
        └── source compiler consumer
        │
        ▼
ApiDocBundle V1
        │
        ▼
React documentation application
```

The key principle is:

> `ApiDocumentationModel` is the joined model. Renderers never manually join semantic entities and documentation comments.

---

# 23. Suggested V1 `PRESENTATION` shape

Conceptually:

```rust
pub struct PresentationSectionV1 {
    pub retention: DocumentationRetentionV1,
    pub coverage: DocumentationCoverageV1,

    pub api: PortableApiSurfaceV1,
    pub documentation: PortableDocumentationImageV1,
}

pub struct PortableApiSurfaceV1 {
    pub entities: Box<[PortableApiEntityV1]>,
    pub relationships: Box<[PortableApiRelationshipV1]>,
}

pub struct PortableDocumentationImageV1 {
    pub records: Box<[PortableDocumentationRecordV1]>,
}
```

An entity:

```rust
pub struct PortableApiEntityV1 {
    pub id: PortableApiEntityRefV1,

    pub display: PortableApiDisplayIdentityV1,
    pub kind: PortableApiEntityKindV1,
    pub visibility: PortableApiVisibilityV1,

    pub owner: Option<PortableApiEntityRefV1>,

    pub signature: PortableApiSignatureV1,

    pub documentation:
        Option<PortableDocumentationOwnerV1>,

    pub source:
        Option<PortableSourceLocationV1>,
}
```

A declaration's list of members should generally be derivable from:

```text
Contains
```

relationships rather than copying separate unrelated identity representations.

You can cache member ordering for presentation if required.

---

# 24. Structured signature model

Use semantic structure first, display tokens second.

For example:

```rust
pub struct PortableApiCallableSignatureV1 {
    pub callable: StableCallableRef,
    pub side: PortableDispatchSideV1,

    pub generic_parameters:
        Box<[PortableApiGenericParameterV1]>,

    pub parameters:
        Box<[PortableApiParameterV1]>,

    pub return_type:
        PortableApiReturnTypeV1,

    pub constraints:
        Box<[PortableApiConstraintV1]>,
}
```

Parameters:

```rust
pub struct PortableApiParameterV1 {
    pub ordinal: u32,

    pub external_label: Option<Box<str>>,
    pub local_name: Box<str>,

    pub rest: PortableRestModeV1,

    pub authored_type:
        Option<PortableApiTypeExprV1>,

    pub resolved_type:
        PortableApiTypeExprV1,
}
```

Return:

```rust
pub struct PortableApiReturnTypeV1 {
    pub authored:
        Option<PortableApiTypeExprV1>,

    pub resolved:
        PortableApiTypeExprV1,

    pub origin: PortableTypeOriginV1,
}
```

Then produce display tokens deterministically from this structure.

This gives the website both:

```text
source-like declaration
```

and:

```text
compiler-known semantic type
```

without confusing the two.

---

# 25. Relationship model that should exist in V1

The enum already contains several useful names, but the producer only uses two.

V1 should implement and define semantics for:

```text
Contains
Inherits
ConformsTo
Refines
Requires
Implements
Overrides
```

I would also consider, only where semantically meaningful:

```text
Reexports
Specializes
AssociatedBinding
```

Most importantly, every relationship must carry stable endpoints.

For witness mapping:

```text
Conformance
   ├── Implements
   │      trait requirement → implementation callable
   │
   └── AssociatedBinding
          trait associated type → bound type
```

This would enable a much more useful trait page.

---

# 26. Site design after the semantic fixes

Once the data model is fixed, the requested visual experience becomes straightforward.

A trait page should look conceptually like:

```text
functional.higher_kinded

TRAIT

Applicative

trait Applicative<F: Type -> Type>
    where Self |= Functor<F>

An applicative computation context.

────────────────────────────────────────

Hierarchy

    Functor<F>
        ↑
    Applicative<F>
        ↑
    Monad<F>

────────────────────────────────────────

Class-side requirements

pure<A>(
    _ value: A
) -> F<A>

    Creates an applicative value.

────────────────────────────────────────

Conformances

Option
    Option |= Applicative<Option>

Result
    Result<E, _> |= Applicative<...>
    where ...

────────────────────────────────────────

Related
    Functor
    Monad
```

Every semantic type token should be individually clickable.

For a class:

```text
CLASS

Vector<Element>

class Vector<Element: Type>
    is Sequence<Element>
    where ...

Inheritance
Object → Collection<Element> → Sequence<Element> → Vector<Element>

Conforms to
Iterable<Element>
Collection<Element>
...

Constructors
...

Instance methods
...

Class methods
...

Inherited from Sequence<Element>
...

Conformance implementations
...
```

This is the point where ScalaDoc-like richness becomes meaningful.

---

# 27. `archon doc` distribution model needs another pass

The current implementation calls:

```text
pnpm --dir apps/telos-docs build
```

for every documentation build.

That means a future user running:

```bash
archon doc
```

would need:

```text
Node.js
pnpm
installed frontend dependencies
a writable React project build
```

That is not a reasonable toolchain contract.

The focused Archon documentation tests taking on the order of two minutes are another symptom of the same architecture.

## Intended production model

The Telos toolchain should ship **prebuilt renderer assets**:

```text
toolchain/
└── share/telos/docsite/
    ├── index shell
    ├── hashed JS
    ├── hashed CSS
    ├── fonts/assets
    └── renderer metadata
```

Then:

```text
archon doc
    ↓
compile API bundle
    ↓
copy/link prepared renderer assets
    ↓
write package/collection JSON
    ↓
optionally prerender route shells
```

No `pnpm` should be required.

The repository-development workflow may continue using:

```bash
pnpm dev
pnpm build
```

but that is a toolchain-development concern, not a package-user dependency.

---

# 28. Documentation watch mode is narrower than its command semantics

`source_stamp()` watches only:

```text
root Archon.toml
root/src/**
```

If the command is:

```bash
archon doc --dependencies
```

and a path dependency changes, the served documentation does not notice that dependency source change.

Once multi-package documentation is considered first-class, watch scope should derive from the resolved documentation collection.

This is not a blocker for V1 semantic correctness, but it should be fixed before calling `archon doc serve --dependencies` complete.

---

# 29. Verification audit

The repository records useful focused verification.

The P3 walkthrough reports successful focused gates for:

- 7 manifest-authority tests;
- API surface tests;
- documentation tests;
- 6 presentation codec tests;
- the Telos doc-site suites;
- one source-free package-documentation test;
- five Archon doc vertical tests;
- six frontend tests;
- frontend type checking;
- focused Clippy/documentation checks.

A later fix also records:

```text
archon doc --dependencies
```

passing after the package-route/prerender fix.

That is useful evidence.

However:

### Not yet verified

The repository itself records that these were not closed:

```text
archon check packages/universe
archon doc from packages/universe
actual Universe documentation inclusion
source/artifact relationship parity
browser-level visual inspection
full cross-package type navigation
```

Additionally, there are **no GitHub workflow runs or commit-status checks attached to the current head**.

The broad semantic suite has a failure ledger of 50 failures. The baseline comparison proved 34 of the reached failures pre-existed the Telosdoc work; 16 remained unreached in the interrupted baseline run. I would therefore **not attribute the general semantic-suite failures to Telosdoc**, but neither would I treat the broad baseline as fully certified.

---

# 30. Recommended implementation sequence

Given that V1 has no compatibility burden, I would now stop incremental patching and finish the contract in a disciplined sequence.

## Slice A — freeze the real V1 identity/schema

Do this first.

- Replace string API identities with stable artifact identities.
- Introduce stable conformance identity through `StableImplRef`.
- Make relationship endpoints stable typed refs.
- Remove records-only `PresentationSectionV1`.
- Remove rich/legacy bundle bifurcation.
- Make V1 frontend schema strict.
- Remove generic compatibility-only `"declaration"` fallback where real kind is always known.
- Add validation.

**Gate:** no `Box<str>` is used as final semantic API identity.

---

## Slice B — complete API inventory and visibility

Add:

- type members;
- associated types;
- static domains/cases;
- module bindings;
- top-level constants/functions;
- variant fields;
- conformances;
- conformance callables;
- correct member visibility filtering;
- canonical owner/containment.

**Gate:** compiler inventory test proves every supported documentable/exportable semantic family appears exactly once.

---

## Slice C — structured signatures and type expressions

Replace `store.format_type()`-as-data with structured type projection.

Use:

- `CallableSemanticSignature`;
- `TypeAliasInfo`;
- `GenericSupertypeTemplate`;
- trait headers/surfaces;
- canonical type algebra.

Preserve:

```text
external label
local name
rest mode
declared type
resolved type
type origin
return origin
generic parameter kinds
constraints
alias RHS
generic superclass application
```

**Gate:** every semantic declaration fixture round-trips into source-faithful signature text and per-reference link targets.

---

## Slice D — complete conformances and relationships

Add first-class:

```text
conformance entity
conditional constraints
trait arguments
associated type bindings
requirement → implementation witnesses
override relationships
trait refinement
member origin
```

**Gate:** one generic conditional conformance fixture proves all relationships without string matching.

---

## Slice E — reunify Telosdoc content

Join `DocumentationIndex` to the API entity graph by stable owner identity.

Preserve:

```text
summary
body
@param
@typeparam
@returns
@raises
@see
examples
semantic links
deprecation
source location
```

Both:

```text
telos doc --format site
```

and:

```text
archon doc
```

must consume this same joined model.

**Gate:** the same test declaration yields identical documentation semantics in both renderers.

---

## Slice F — artifact rigor

Implement:

- bounded collection decode;
- allocation-budgeted API arrays;
- unique identity validation;
- endpoint validation;
- canonical ordering;
- deterministic member order;
- signature-reference integrity;
- coverage invariants;
- external-project collection from API refs as well as Telosdoc links.

**Gate:** fuzz/counterexample-style malformed `PRESENTATION` fixtures fail boundedly; repeated builds are byte-identical.

---

## Slice G — canonical Universe closure

- Project `PRESENTATION V1` during canonical Universe artifact creation.
- Regenerate `artifacts/universe.telosc`.
- Route trusted Universe root Archon operations through canonical Universe authority.
- Validate Universe docs from source and artifact.
- Make Universe inclusion default.
- Implement actual package-qualified cross-links.

**Gate:**

```bash
cd packages/universe
archon check
archon doc build
```

works.

And in a normal package:

```bash
archon doc build
```

produces clickable links into Universe without compiling Universe source.

---

## Slice H — final website presentation

Only then finish:

- Shiki Telos grammar;
- semantic signature line breaking;
- dedicated method/declaration token styling;
- inheritance visualization;
- conformance/witness sections;
- inherited members grouped by defining owner;
- source links;
- rich search;
- accessibility;
- responsive layout.

Fix the nested-link issue at the same time.

---

## Slice I — production renderer distribution

Remove Node/pnpm from `archon doc` runtime requirements.

Publish prepared React assets as part of the toolchain.

Measure:

```text
cold documentation generation
warm documentation generation
doc-comment-only edit
single signature edit
Universe bundle load
site size
search index size
```

---

# 31. Required acceptance tests before declaring Telosdoc 2.0 complete

I would make these non-negotiable.

| Gate | Required assertion |
|---|---|
| Undocumented API | Undocumented public declarations and members appear |
| Visibility | Private/package/module members do not appear under Public retention |
| Overloads | Same-base selectors produce distinct entities and anchors |
| Signature fidelity | Local names, external labels, rest modes, alias RHS and generic superclass arguments preserved |
| Type links | Every named type component resolves independently |
| Higher kinds | `F: Type -> Type` preserved structurally and visually |
| Constraints | `Self |= Functor<F>` contains independent clickable trait/type references |
| Conformance | Conditional generic conformances retain target, arguments and constraints |
| Witnesses | Trait requirements point to implementing members |
| Associated types | Requirements and conformance bindings exported |
| Inheritance | Parent and direct subclasses resolve by stable ID |
| Documentation | Params, type params, returns, raises, examples and semantic prose links survive rich API projection |
| Cross-package | Package type can link to dependency type |
| Universe | Package type can link to matching toolchain Universe type |
| Source-free | Source and `.telosc` produce equivalent API documentation graphs |
| Determinism | Repeated builds produce identical presentation bytes |
| Bounded decoding | Hostile counts fail before large allocation |
| Referential integrity | Missing signature/relationship endpoints reject artifact |
| Coverage | Denominator equals exact eligible semantic entity set |
| Static renderer | Rich and React renderers consume the same joined model |
| Distribution | `archon doc` works without Node/pnpm installed |
| Universe root | `archon check` and `archon doc` work from `packages/universe` |

---

# 32. Final assessment

The implementation made a **substantial and worthwhile architectural jump**. The previous Telosdoc system fundamentally could not represent the API you wanted; the current one can now see the shape of that system.

The key foundation is present:

```text
semantic API inventory
+ documentation
+ relationships
+ presentation artifact
+ React renderer
```

But those components are not yet composed into one rigorous model.

The largest mistake would now be to treat the present string-ID/token representation as “good enough” and continue adding frontend features around it. Because Telos has no deployed compatibility obligation, **this is exactly the moment to make V1 structurally correct**.

My priority order would be:

1. **Replace display-path API identities with stable package-qualified semantic identities.**
2. **Fix member visibility and overload identity immediately.**
3. **Replace formatted type strings with structured type expressions and complete signatures.**
4. **Make conformances first-class, including witnesses and associated bindings.**
5. **Join the API graph back to the full Telosdoc record model so nothing is lost.**
6. **Make artifact decoding/validation deterministic and bounded.**
7. **Emit rich `PRESENTATION V1` into the canonical Universe artifact and solve the Universe-root canonical identity path.**
8. **Then finish the ScalaDoc-like visual layer and package the React renderer so `archon doc` requires no Node toolchain.**

Once those are done, the architecture will support what you originally described: **a compiler-authored, source-free, semantically navigable representation of the Telos API where declarations look like Telos, every meaningful type is clickable, relationships are explicit, conformances are inspectable, and Universe feels like an integrated standard library rather than a special-case external website.**