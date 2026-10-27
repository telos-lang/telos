---
id: ARTF006.C1.P1
program: ARTF006
checkpoint: ARTF006.C1
kind: implementation-plan
status: COMPLETE
completion: IMPLEMENTED
verification: BASELINE_BLOCKED
requires:
  - ARTF005.C1
---

# ARTF006.C1.P1 — Semantic Docsite Reclosure and Completion
## Luna Patch-Grade Implementation Plan

**Program:** ARTF006 — Telosdoc Semantic Docsite Reclosure
**Cycle:** C1 — Semantic Docsite
**Patch:** P1
**Baseline:** `main@38291f4d3e933215c9943e71df1ef1bac5ef59b0`
**Plan type:** patch-grade implementation plan
**Primary goal:** reclose the compiler → `PRESENTATION` → doc bundle → React semantic documentation pipeline after the semantic-docsite merge, then complete the remaining fidelity, graph, reference, renderer, accessibility, determinism, and real-Universe verification work.

---

# 1. Objective

ARTF006.C1.P1 must establish one authoritative semantic documentation pipeline:

```text
SemanticSnapshot
    ↓
build_api_surface(...)
    ↓
PresentationSectionV1
    ├── semantic entities
    ├── structured signatures
    ├── presentation-owned TypeGraphV1
    ├── type roots / facts / parameters / constraints
    ├── relationships
    └── Telosdoc records
    ↓
telos-doc-site
    ├── derived indexes
    ├── reference index
    ├── search documents
    ├── declaration/member page models
    └── type-system graph model
    ↓
apps/telos-docs
    ├── semantic signatures
    ├── declaration/member pages
    ├── reference hover/focus cards
    ├── search
    └── type-system explorer
```

The implementation must preserve semantic authority at the compiler boundary. The bundle may derive indexes and presentation groupings; the React renderer may lay out and style semantic data; neither may rediscover Telos semantics by parsing strings.

---

# 2. Baseline findings that drive the patch

The merged `main` retained a strong semantic type-graph foundation and a relatively advanced React renderer, but the canonical Rust `PRESENTATION` wire is materially poorer than the intended ARTF005 design.

Confirmed baseline symbols and locations:

```text
phalcom-compiler-artifact/src/presentation.rs
  PortableApiEntityRefV1                  ~683
  PortableApiSymbolKind
  PortableApiMember
  PortableApiSymbol
  PortableApiRelationshipKind
  PresentationSectionV1                   ~1265

phalcom-semantic/src/api_surface.rs
  build_api_surface(...)
  current declaration/member/signature/type-fact projection
  current FieldSignatureTable::iter_owner usage ~1921+

phalcom-semantic/src/signature.rs
  CallableSemanticSignature               ~245
  FieldSemanticSignature                  ~666
  CallableSignatureTable
  FieldSignatureTable::iter_owner(...)

phalcom-semantic/src/source_index/scope.rs
  SourceCallableKind                      ~12
  SourceDeclarationKind                   ~23
  FieldSourceInfo                         ~56
  TypeMemberSourceInfo                    ~66
  SourceBindingKind                       ~79
  SourceBindingInfo                       ~108
  SourceScopeIndex                        ~146

phalcom-semantic/src/db/product.rs
  TypeMemberDeclarationProduct            ~29

phalcom-semantic/src/snapshot.rs
  field_signatures                        ~364
  type_member_declarations                ~389
  static_definitions                      ~401
  static_constants                        ~403
  module_static_bindings                  ~407

telos-doc-site/src/bundle.rs
  BUNDLE_SCHEMA = 2                       ~31
  api_graph(...)                          ~351
  member_group_and_kind_api(...)          ~313
  bundle document emission                ~841

apps/telos-docs/src/schema/api-docs.ts
  SUPPORTED_SCHEMA = 2
  semantic member/reference/graph schemas

apps/telos-docs/src/components/docs/semantic/semantic-signature.tsx
apps/telos-docs/src/components/docs/semantic/semantic-token.ts
apps/telos-docs/src/components/docs/reference-card.tsx
apps/telos-docs/src/components/docs/type-system.tsx
apps/telos-docs/src/lib/graph.ts
apps/telos-docs/src/lib/graph-layout.ts

phalcom-core/tests/core/object_model/invariants.rs
  presentation_metaclass_edges_equal_the_runtime_metaclass_chain
  currently references removed PortableApiTargetV1
```

The patch therefore begins with wire and compiler reclosure. Do **not** begin with frontend visual work.

---

# 3. Hard architectural invariants

These invariants are binding for every patch in P1.

## 3.1 One presentation identity system

`PortableApiEntityRefV1` is the sole canonical portable identity for API/documentation entities.

Do not restore the discarded branch-local `PortableApiTargetV1` as a parallel identity system.

Every linkable, hoverable, graphable, documentable semantic entity must be representable through `PortableApiEntityRefV1`.

## 3.2 One presentation type graph

`PresentationSectionV1::type_graph`, `type_roots`, `type_facts`, `parameters`, and `constraints` remain the canonical machine-readable presentation type graph.

Do not introduce a second docs-specific semantic type store.

## 3.3 Relationships are the graph authority

Superclass, conformance, refinement, implementation, override, metaclass, instance-of, and subtype facts must be encoded as relationships.

Do not maintain duplicate authoritative strings on symbols such as:

```text
symbol.superclass
symbol.conformances
```

once the rich relationship model lands.

## 3.4 Compiler facts flow outward

For each semantic property:

```text
compiler semantic product
    ↓
portable typed wire
    ↓
bundle projection/index
    ↓
React rendering
```

Never reverse the dependency by parsing rendered text.

Examples:

```text
FieldSemanticSignature.mutable
    → PortableApiMutabilityV1
    → bundle.member.mutability
    → UI

DispatchSide::Class
    → member.dispatch_side
    → class-side grouping
    → UI

associated requirement identity + trait header
    → declared associated name
    → typed associated reference
    → UI
```

## 3.5 Documentation reflects Telos semantics, not schema convenience

Do not invent:

- metaclasses for traits or data;
- top-level functions from closure-valued bindings;
- `enum` as a user-facing declaration kind;
- `let` for stored fields;
- internal associated-type ordinals as names;
- subtype edges solely to simplify graph layout.

---

# 4. Delivery strategy

Implement P1 in twelve sequential patches:

```text
P1.1  merge reconciliation / compile closure
P1.2  rich PRESENTATION wire
P1.3  references + semantic signature presenter
P1.4  declaration projection
P1.5  member projection
P1.6  relationship graph / metaclass / subtype closure
P1.7  bundle reclosure
P1.8  frontend schema + semantic token convergence
P1.9  graph loading/performance architecture
P1.10 DOM-level accessibility/component tests
P1.11 real Universe verification
P1.12 closeout, status, baselines
```

Each patch must be independently reviewable and run its focused gates before the next patch proceeds.

---

# 5. P1.1 — Merge reconciliation and compile closure

## Goal

Remove stale references to pre-consolidation presentation types and establish the exact canonical identity strategy before adding new semantics.

## Primary files

```text
phalcom-core/tests/core/object_model/invariants.rs
phalcom-compiler-artifact/src/presentation.rs
docs/implementation/ARTF006/C1/CHECKPOINT.md
docs/implementation/ARTF006/C1/STATUS.md
```

## Required changes

### 5.1 Fix the stale object-model test

Current test:

```text
presentation_metaclass_edges_equal_the_runtime_metaclass_chain
```

currently imports/pattern-matches the removed:

```rust
PortableApiTargetV1
```

Do not delete the test.

First make it compile against the current entity model, then strengthen it later in P1.6.

Temporary P1.1 behavior may inspect the current declaration identities if metaclass identities are not yet available, but the test must remain present as a compile gate.

### 5.2 Add a reconciliation note to the C1 checkpoint

Do not rewrite historical branch claims as though they never happened.

Add an explicit post-merge section:

```markdown
## Post-consolidation reconciliation

The semantic-docsite branch previously implemented richer presentation types
(`PortableApiTargetV1`, member-kind split, declaration shapes, etc.).
The merge retained the canonical presentation type graph and renderer work but
consolidated identity back into `PortableApiEntityRefV1`, removing those richer
branch-local types. P1 reintroduces the required semantics by extending the
canonical consolidated model rather than restoring a parallel identity system.
```

## Acceptance

- no active Rust source imports `PortableApiTargetV1`;
- object-model test target compiles;
- no new compatibility adapter is introduced solely to preserve the removed type.

## Focused gate

Run the specific test target/filter containing:

```text
presentation_metaclass_edges_equal_the_runtime_metaclass_chain
```

At P1.1, it is acceptable for semantic assertions to remain limited until P1.6, but compilation must be restored.

---

# 6. P1.2 — Rich canonical `PRESENTATION` wire

## Goal

Make `phalcom-compiler-artifact` capable of transporting all semantic documentation entities and relationships without a second identity model.

## Primary files

```text
phalcom-compiler-artifact/src/presentation.rs
phalcom-compiler-artifact/tests/presentation_test.rs
phalcom-compiler-artifact/src/limits.rs        # only if presentation limits live here
```

---

## 6.1 Extend `PortableApiEntityRefV1`

Current canonical enum is too narrow.

Target shape:

```rust
pub enum PortableApiEntityRefV1 {
    Module(StableModuleRef),

    Declaration(StableDeclarationRef),

    /// Presentation identity of a Class declaration's class object.
    Metaclass(StableDeclarationRef),

    Callable(StableCallableRef),
    Field(StableFieldRef),

    DataComponent(StableDataComponentRef),
    Variant(StableVariantRef),
    VariantField(StableVariantFieldRef),

    AssociatedType {
        owner: StableDeclarationRef,
        name: Box<str>,
    },

    TypeMember(StableTypeMemberRef),

    TypeParameter {
        owner: PortableApiBinderOwnerV1,
        index: u32,
    },

    StaticDomain(StableStaticDomainDeclarationRef),

    StaticCase {
        domain: StableStaticDomainDeclarationRef,
        selector: Box<str>,
    },

    ModuleBinding {
        module: StableModuleRef,
        name: Box<str>,
    },

    Foundation(PortableApiFoundationV1),
}
```

Add:

```rust
pub enum PortableApiBinderOwnerV1 {
    Declaration(StableDeclarationRef),
    Callable(StableCallableRef),
}

pub enum PortableApiFoundationV1 {
    Any,
    Never,
    Unit,
    Dynamic,
    Type,
}
```

### Identity rule for type parameters

Do **not** include display name in equality-bearing identity:

```rust
TypeParameter { owner, index }
```

The source/display name belongs in the reference table.

This prevents renaming a binder from changing semantic target identity unnecessarily.

---

## 6.2 Update every codec and validation path

For each new entity variant update, in the same patch:

```text
PortableApiEntityRefV1::write
PortableApiEntityRefV1::read
allocation-budget cloning, if explicit
project()/project accessor
project admission
external-project collection
deterministic ordering
validation
tests
```

Prohibit wildcard matches.

Unknown tags must fail closed.

---

## 6.3 Split symbol and member kinds

Target top-level symbol kind:

```rust
pub enum PortableApiSymbolKind {
    Module,
    Class,
    Metaclass,
    Trait,
    Data,
    TypeAlias,
    Constant,

    /// Reserved for a future first-class module function declaration.
    /// P1 does not synthesize this from callable-valued bindings.
    Function,
}
```

Introduce:

```rust
pub enum PortableApiMemberKindV1 {
    InstanceField,
    ClassField,
    DataComponent,

    Variant,
    VariantField,

    Constructor,
    Method,
    Operator,
    Property,

    AssociatedType,
    TypeMember,
    StaticCase,
}
```

Remove member-only kinds from `PortableApiSymbolKind`.

Remove user-facing `Enum`.

---

## 6.4 Add declaration shape

Introduce:

```rust
pub enum PortableApiDeclarationShapeV1 {
    Module,

    Class {
        effective_superclass: Option<PortableApiReferenceIndex>,
        superclass_origin: PortableApiSuperclassOriginV1,
        metaclass: PortableApiReferenceIndex,
    },

    Metaclass {
        instance_class: PortableApiReferenceIndex,
        effective_superclass: PortableApiReferenceIndex,
    },

    DataProduct,
    DataSum,

    Trait {
        refines: Box<[PortableApiReferenceIndex]>,
    },

    TypeAlias,
    Constant,
    Function,
}

pub enum PortableApiSuperclassOriginV1 {
    Explicit,
    ImplicitObject,
    Root,
}
```

Invariant:

```text
Object:
  effective_superclass = None
  origin = Root

class A {}:
  effective_superclass = Object
  origin = ImplicitObject

class A is Object {}:
  effective_superclass = Object
  origin = Explicit
```

The rendered source-shaped header of the latter two remains identical.

---

## 6.5 Expand `PortableApiMember`

Target minimum:

```rust
pub struct PortableApiMember {
    pub entity: PortableApiEntityRefV1,
    pub parent: Option<PortableApiEntityRefV1>,

    pub anchor: Box<str>,
    pub name: Box<str>,

    pub kind: PortableApiMemberKindV1,
    pub dispatch_side: Option<StableDispatchSide>,

    pub mutability: Option<PortableApiMutabilityV1>,
    pub type_provenance: Option<PortableApiTypeProvenanceV1>,

    pub signature_id: Option<Box<str>>,

    pub flags: PortableApiMemberFlagsV1,
    pub deprecated: Option<Box<str>>,

    pub summary: Option<Box<str>>,
    pub body_markdown: Option<Box<str>>,
}
```

Add:

```rust
pub enum PortableApiMutabilityV1 {
    Immutable,
    Mutable,
}

pub enum PortableApiTypeProvenanceV1 {
    Declared,
    CompilerInferred,
    TrustedNative,
    Generated,
    Unknown,
    Dynamic,
}
```

`PortableApiMemberFlagsV1` should represent only semantic flags intended for UI display, e.g.:

```text
abstract
final
native
primitive
```

Do not encode arbitrary frontend badges.

---

## 6.6 Add structured signature elements

The current frontend already understands semantic break/group concepts. Move that structure into the canonical wire.

Target:

```rust
pub enum PortableApiSignatureElementV1 {
    Atom {
        role: PortableApiTokenRoleV1,
        text: Box<str>,
        reference: Option<PortableApiReferenceIndex>,
        anchor: Option<Box<str>>,
    },

    GroupStart(PortableApiGroupRoleV1),

    GroupEnd,

    Break {
        flat: Box<str>,
    },
}
```

Recommended token roles:

```text
Keyword
Declaration
NominalType
TypeParameter
Kind
Member
Receiver
Parameter
Mutability
Operator
Punctuation
Literal
Text
```

Recommended group roles:

```text
Declaration
GenericParameters
Parameters
ReturnType
WhereClause
Constraint
Member
```

The wire tells the browser **where wrapping may occur**; the browser decides whether to wrap at current width.

---

## 6.7 Add canonical reference table

Add to `PresentationSectionV1`:

```rust
pub references: Vec<PortableApiReferenceV1>,
```

Recommended record:

```rust
pub struct PortableApiReferenceV1 {
    pub target: PortableApiEntityRefV1,
    pub display_name: Box<str>,
    pub qualified_name: Box<str>,
    pub kind: PortableApiReferenceKindV1,
}
```

The compiler does not need to encode `local`/`external` bundle availability. That is decided by the bundle/collection layer.

Reference indexes are used by:

- signature atoms;
- declaration shapes;
- any other bounded portable presentation structure needing a semantic target.

---

## 6.8 Expand relationship vocabulary

Target:

```rust
pub enum PortableApiRelationshipKind {
    Contains,
    Inherits,
    ConformsTo,
    Refines,
    Requires,
    Implements,
    Overrides,

    MetaclassOf,
    InstanceOf,
    Subtypes,
}
```

Relationship endpoints are typed `PortableApiEntityRefV1`.

If human-readable IDs remain on `PortableApiRelationship`, they are diagnostic/presentation conveniences only and must not be used as identity authority.

---

## 6.9 Remove duplicate symbol authority

Once shapes and relationships exist, remove or retire authoritative use of:

```text
PortableApiSymbol.superclass
PortableApiSymbol.conformances
PortableApiSymbol.type_params
```

The canonical sources become:

```text
shape
signature
relationships
reference table
```

---

# 7. P1.2 wire validator

Add a complete presentation validator.

Suggested entry point:

```rust
impl PresentationSectionV1 {
    pub fn validate(
        &self,
        limits: &ValidationLimits,
    ) -> Result<(), ArtifactError>;
}
```

## 7.1 Entity invariants

Validate:

- symbol entity uniqueness;
- member entity uniqueness;
- `(owner, anchor)` uniqueness;
- signature ID uniqueness;
- reference target uniqueness;
- all reference indexes in bounds;
- all project identities admitted;
- local defined targets unambiguous.

## 7.2 Shape invariants

Validate:

```text
Class + Root        → no effective superclass
Class + non-Root    → effective superclass present
Metaclass           → corresponding instance Class exists
Class.metaclass     → points to corresponding Metaclass entity
DataProduct/Sum     → only with Data symbol
Trait shape         → only with Trait symbol
```

Only `Class` declarations may have `Metaclass` presentation entities.

## 7.3 Member invariants

Validate:

```text
InstanceField:
  dispatch side == Instance
  mutability present

ClassField:
  dispatch side == Class
  mutability present

DataComponent:
  mutability == Immutable

Constructor:
  dispatch side == Class

VariantField:
  parent == Variant

AssociatedType:
  owner/parent is Trait
```

Non-storage members must not carry invented mutability.

## 7.4 Signature invariants

Validate:

- group stack balanced;
- maximum depth;
- no `Break` outside an active group;
- reference index in range;
- no dangling signature ID;
- no malformed group end;
- no internal numeric associated-requirement display leaks in fixture tests.

## 7.5 Graph-shape invariants

At the wire level validate structural legality:

```text
MetaclassOf:
  Class declaration → corresponding Metaclass

InstanceOf:
  Metaclass → class declaration Metaclass

Subtypes:
  only type/foundation-capable endpoints
```

Semantic truth is compiler-owned; the artifact validator ensures representational consistency.

---

# 8. P1.2 tests

Rebuild `phalcom-compiler-artifact/tests/presentation_test.rs` around the rich schema.

## Required positive matrix

Round-trip at least one value of every:

```text
PortableApiEntityRefV1 variant
PortableApiSymbolKind
PortableApiMemberKindV1
PortableApiDeclarationShapeV1
PortableApiMutabilityV1
PortableApiTypeProvenanceV1
PortableApiRelationshipKind
PortableApiSignatureElementV1
PortableApiTokenRoleV1
PortableApiGroupRoleV1
```

Assert:

```text
encode → decode → encode
```

is byte-identical.

## Required hostile cases

Reject:

```text
unknown entity tag
unknown member-kind tag
unknown relation-kind tag
duplicate symbol entity
duplicate member entity
duplicate anchor
duplicate reference target
out-of-range reference index
unbalanced group
Break outside group
group-depth overflow
illegal class Root shape
invalid metaclass instance target
invalid storage mutability shape
stale reduced presentation layout
```

## Determinism case

Build semantically identical sections with different discovery orders:

```text
symbols reversed
members reversed
relationships reversed
references interned in different order
```

Canonical encoded bytes must be identical.

## Focused gate

```sh
cargo test -p phalcom-compiler-artifact --test presentation_test
```

---

# 9. P1.3 — Compiler reference builder and semantic signature presenter

## Goal

Provide one compiler-owned projection from semantic types/names to structured presentation atoms, references, and groups.

## Primary files

Refactor:

```text
phalcom-semantic/src/api_surface.rs
```

Add:

```text
phalcom-semantic/src/api_surface/
  mod.rs or private modules under api_surface.rs
  references.rs
  signature_presenter.rs
  provenance.rs
```

Avoid leaving all new work in the already-large monolithic file.

---

# 10. P1.3 `ReferenceTableBuilder`

Introduce:

```rust
struct ReferenceTableBuilder {
    by_target: BTreeMap<
        PortableApiEntityRefV1,
        PortableApiReferenceV1,
    >,
}
```

Suggested API:

```rust
impl ReferenceTableBuilder {
    fn intern(
        &mut self,
        target: PortableApiEntityRefV1,
        display_name: impl Into<Box<str>>,
        qualified_name: impl Into<Box<str>>,
        kind: PortableApiReferenceKindV1,
    ) -> Result<PortableApiReferenceIndex, ApiSurfaceError>;

    fn finish(self)
        -> Vec<PortableApiReferenceV1>;
}
```

## Required behavior

- deterministic ordering by target;
- duplicate target with equivalent metadata deduplicates;
- duplicate target with conflicting canonical metadata is an internal projection error;
- display spelling is not part of identity;
- generic binders use source names while identity remains `(owner, index)`.

---

# 11. P1.3 semantic signature presenter

Introduce:

```rust
struct SemanticSignaturePresenter<'a> {
    snapshot: &'a SemanticSnapshot,
    refs: &'a mut ReferenceTableBuilder,
    binders: BinderScope,
}
```

Responsibilities:

```text
TypeId / KindId / TypeKnowledge / generic constraints
    ↓
semantic signature atoms
    ↓
reference indexes
    ↓
group/break stream
```

It does not own type semantics.

## Binder scope

Provide explicit binder tracking:

```rust
struct BinderScope {
    declarations: ...,
    callables: ...,
    type_parameters: ...,
}
```

A `TypeParameterId` must resolve to:

```text
PortableApiEntityRefV1::TypeParameter { owner, index }
```

and source name from the relevant generic signature.

## Exhaustiveness rule

The presenter must match semantic type forms exhaustively.

Do not use a catch-all fallback to:

```rust
format!("{:?}", ...)
```

or unstructured `store.format_type(...)` for interactive documentation.

A new `TypeData` form should require presenter work before compilation/tests succeed.

---

# 12. Associated type name resolution

When semantic type structure contains an associated requirement identity:

```text
AssociatedTypeRequirementId
```

resolve it through the owning trait's canonical header/surface to the **declared source-level name**.

Produce:

```text
<I as Iterator>::Item
```

not:

```text
<I as Iterator>::0
```

Target entity:

```rust
PortableApiEntityRefV1::AssociatedType {
    owner: stable_trait,
    name: "Item".into(),
}
```

Two traits with an `Item` requirement remain distinct by owner identity.

---

# 13. Foundation presentation

Map distinguished semantic concepts without fake declaration identities:

```text
Any      → Foundation::Any
Never    → Foundation::Never
Unit     → Foundation::Unit
Dynamic  → Foundation::Dynamic
Type     → Foundation::Type
```

These references may be:

- linked if the collection has an explanatory page;
- hoverable as foundation references;
- graph nodes.

They must not require runtime class identities.

---

# 14. Type provenance mapping

Add a single compiler function, e.g.:

```rust
fn portable_type_provenance(
    fact: &DeclaredTypeFact,
) -> PortableApiTypeProvenanceV1
```

Map from `DeclaredTypeFact` state/basis into:

```text
Declared
CompilerInferred
TrustedNative
Generated
Unknown
Dynamic
```

Audit and align terminology with:

```text
phalcom-semantic/src/metadata/export.rs
PublishedTypeAuthority
```

Do not let artifact metadata and documentation independently invent provenance vocabularies.

---

# 15. P1.3 tests

Add focused semantic presenter tests for:

```text
nominal type
generic application
type parameter
kind parameter
function/callable type if represented
Self type
associated type
Any
Never
Unit
Dynamic
Type
constraints
nested generic application
```

Assertions must inspect structured atoms/references, not flattened text only.

At least one test must prove:

```text
AssociatedTypeRequirementId(index=0)
```

renders with the declared name and typed entity rather than `"0"`.

---

# 16. P1.4 — Declaration projection

## Goal

Make top-level presentation symbols match current Telos language semantics.

## Primary file

```text
phalcom-semantic/src/api_surface.rs
```

Prefer split helper module:

```text
phalcom-semantic/src/api_surface/declarations.rs
```

---

# 17. Class projection

Use semantic authority from:

```text
snapshot.hierarchy
snapshot.declarations
snapshot.source_index
```

and source syntax only to determine superclass origin.

For each class emit:

```text
kind = Class
shape = Class { ... }
```

Header:

```telos
class MappedIterator<I: Type, U: Type> is Object
```

Requirements:

- declaration name is a semantic atom;
- generic parameters are semantic binder atoms;
- `Object` is a semantic reference;
- generic constraints use semantic group/break structure;
- implicit `Object` is always rendered.

## Superclass origin

Use semantic hierarchy for **which superclass**.

Use parsed/source structure only to determine:

```text
Explicit
ImplicitObject
Root
```

The origin bit never changes the visible declaration text.

---

# 18. Algebraic declaration projection

Current main still exposes an `Enum` symbol kind.

Replace user-facing projection:

```text
product:
  kind = Data
  shape = DataProduct

sum:
  kind = Data
  shape = DataSum
```

Internal tables named `enum_semantics` do not define user language terminology.

Remove all `PortableApiSymbolKind::Enum` production.

---

# 19. Trait projection

For each trait:

```text
kind = Trait
shape = Trait { refines = ... }
```

The declaration signature contains:

```telos
trait Name<...>
where ...
```

Trait refinement also exists as `Refines` relationships. Shape may hold bounded reference indexes required for local declaration structure, but graph navigation uses relationships as authority.

---

# 20. Type alias projection

Use canonical alias semantic authority and the semantic signature presenter.

No frontend parsing of alias RHS.

---

# 21. Module constants

Current language/source model has a real top-level constant category:

```text
SourceBindingKind::TopLevelConst
```

and top-level bindings receive canonical module-binding targets.

Project a top-level constant only when it satisfies the documentation retention/public/export policy.

Recommended entity:

```rust
PortableApiEntityRefV1::ModuleBinding {
    module,
    name,
}
```

Use semantic authority from:

```text
SourceScopeIndex.bindings
SourceBindingKind::TopLevelConst
SemanticTargetId::ModuleBinding
module interface/export authority
StaticConstantTable
ModuleStaticBindingIndex
```

Do not decide publicness from source position or docs presence alone.

---

# 22. No fake top-level function projection

Current AST/source-index model has no first-class module function statement:

```text
Statement::Function      # absent
SourceCallableKind::Function  # absent
```

Therefore P1 must not turn arbitrary callable-valued bindings into `Function`.

Retain `Function` as a reserved schema capability if desired, but emit none until the language has first-class module function declarations.

Add an explicit test:

```text
closure-valued top-level let
    ≠ Function API symbol
```

---

# 23. P1.4 declaration tests

Required focused fixtures:

## Implicit/explicit superclass

```telos
class Implicit {}

class Explicit is Object {}
```

Assert:

```text
both header signatures contain "is Object"
Implicit.origin == ImplicitObject
Explicit.origin == Explicit
```

## Object root

Assert:

```text
Object.origin == Root
Object.effective_superclass == None
```

## Algebraic product/sum

Assert:

```text
both symbol kind == Data
one shape == DataProduct
one shape == DataSum
no Enum symbol
```

## Top-level constant

Assert exposed `const` is a Constant symbol with module-binding identity.

## Callable-valued binding

Assert no Function symbol is synthesized.

---

# 24. P1.5 — Member projection

## Goal

Project every supported member category from canonical semantic products with no bundle-time semantic guessing.

## Primary files

Add/refactor:

```text
phalcom-semantic/src/api_surface/members.rs
phalcom-semantic/src/api_surface.rs
```

Recommended structure:

```rust
struct MemberProjector<'a> {
    snapshot: &'a SemanticSnapshot,
    retention: DocumentationRetentionV1,
    identity: &'a StableIdentityContext<'a>,
    refs: &'a mut ReferenceTableBuilder,
    signatures: &'a mut SignatureBuilder,
}
```

Entry:

```rust
fn project_declaration(
    &mut self,
    declaration: &DeclarationId,
    output: &mut PortableApiSymbol,
) -> Result<(), ApiSurfaceError>
```

---

# 25. Instance and class storage

Canonical source:

```rust
FieldSemanticSignature {
    field,
    owner,
    side,
    name,
    mutable,
    declared_type,
    source,
}
```

Enumerate using:

```rust
snapshot.field_signatures.iter_owner(declaration)
```

Do not enumerate only:

```text
surface.instance.fields_by_name
```

because that cannot represent class-side storage completely.

Mapping:

```rust
let kind = match field.side {
    DispatchSide::Instance =>
        PortableApiMemberKindV1::InstanceField,
    DispatchSide::Class =>
        PortableApiMemberKindV1::ClassField,
};

let mutability = if field.mutable {
    PortableApiMutabilityV1::Mutable
} else {
    PortableApiMutabilityV1::Immutable
};
```

## Signature syntax

Render storage as:

```telos
value: String
mut cursor: Int
```

Never:

```telos
let value: String
```

Instance fields must visually sit with the class declaration/member storage that owns them.

## Provenance

Populate `type_provenance` from the declared type fact.

---

# 26. Callable projection

Canonical source:

```rust
CallableSemanticSignature {
    callable,
    owner,
    side,
    selector,
    generics,
    parameters,
    declared_return,
    return_validation,
    inferred_return,
    source,
    implementation,
    native_id,
    effects,
    raises,
    flow,
    lifecycle,
}
```

Source classification:

```text
SourceScopeIndex.callable_sources
CallableSourceInfo.kind
SourceCallableKind
```

Map:

```text
Constructor
  ← SourceCallableKind::Constructor

Operator
  ← compiler selector semantics

Property
  ← Getter/Setter policy, if represented as property grouping

Method
  ← remaining callable
```

The compiler decides this once.

Do not infer `Operator` in `telos-doc-site` from punctuation characters.

## Dispatch side

Store:

```text
member.dispatch_side = Instance | Class
```

The signature text must not include `@class` merely to communicate side.

The signature must not fabricate a `Self.` prefix for class-side members.

---

# 27. Data components

Canonical source:

```text
snapshot.data_semantics
```

Project each product component as:

```text
kind = DataComponent
mutability = Immutable
```

Use stable data-component identity and declared type semantics.

---

# 28. Sum variants and variant fields

Canonical source:

```text
snapshot.enum_semantics
```

Presentation:

```text
DataSum
  ├── Variant
  └── VariantField
```

Add/use:

```text
PortableApiEntityRefV1::Variant
PortableApiEntityRefV1::VariantField
```

Variant-field parent must point at the owning Variant.

Source-level labels/names must be retained. Internal positional requirement ordinals must not leak into user-visible documentation.

---

# 29. Associated type members

For trait associated types:

```text
kind = AssociatedType
entity = AssociatedType { owner, source_name }
anchor = "<name>:assoc"
```

Use source-level declared name.

Attach Telosdoc documentation to the associated declaration as a whole.

---

# 30. Type members

Current semantic authority:

```text
SourceScopeIndex.type_member_sources
SemanticSnapshot.type_member_declarations
TypeMemberDeclarationProduct
```

Project:

```text
entity = PortableApiEntityRefV1::TypeMember(...)
kind = PortableApiMemberKindV1::TypeMember
```

Use the checked `TypeMemberSignature` from `TypeMemberDeclarationProduct`.

Do not reconstruct its type contract by reparsing source text.

---

# 31. Static cases

Project static-domain cases through the canonical stable static-domain identity and selector.

Use:

```text
PortableApiEntityRefV1::StaticCase { domain, selector }
PortableApiMemberKindV1::StaticCase
```

Do not encode a case solely by display string.

---

# 32. Member anchor contract

Anchors are deterministic and unique within a symbol page.

Recommended contract:

```text
callable:
  "<encoded-selector>:instance"
  "<encoded-selector>:class"

instance field:
  "<name>:field"

class field:
  "<name>:class-field"

component:
  "<name-or-position>:component"

variant:
  "<selector>:variant"

variant field:
  "<variant-anchor>.<field-or-index>"

associated type:
  "<name>:assoc"

type member:
  "<name>:type-member"

static case:
  "<selector>:static-case"
```

If a stable escaping/selector encoder already exists, reuse it. Do not invent another delimiter codec.

Tests must prove page-local uniqueness.

---

# 33. P1.5 tests

Use a fixture that actually exercises:

```text
immutable instance field
mutable instance field
class-side field
constructor
class-side ordinary method
operator
getter/setter
data component
variant
variant field
associated type
type member
static case
```

Do not mark a case covered merely because an enum variant has a unit test.

For storage, assert compiler → wire values directly.

For class-side methods, assert:

```text
dispatch_side == Class
signature contains no "@class"
```

For stored fields, assert:

```text
signature contains no "let "
```

---

# 34. P1.6 — Relationship graph closure

## Goal

Make compiler relationships complete enough for declaration pages and the type-system explorer.

## Primary files

```text
phalcom-semantic/src/api_surface/relationships.rs
phalcom-semantic/src/api_surface.rs
phalcom-core/tests/core/object_model/invariants.rs
```

Use one relationship projector.

---

# 35. Relationship projector

Suggested implementation:

```rust
struct RelationshipProjector<'a> {
    snapshot: &'a SemanticSnapshot,
    refs: &'a mut ReferenceTableBuilder,
}

impl RelationshipProjector<'_> {
    fn project_declaration(
        &mut self,
        declaration: &DeclarationId,
        out: &mut Vec<PortableApiRelationship>,
    ) -> Result<(), ApiSurfaceError>;

    fn project_foundations(
        &mut self,
        out: &mut Vec<PortableApiRelationship>,
    ) -> Result<(), ApiSurfaceError>;

    fn finish(
        self,
        out: Vec<PortableApiRelationship>,
    ) -> Result<Vec<PortableApiRelationship>, ApiSurfaceError>;
}
```

This module owns production of:

```text
Contains
Inherits
ConformsTo
Refines
Requires
Implements
Overrides
MetaclassOf
InstanceOf
Subtypes
```

No other projection layer should independently synthesize the same edge families.

---

# 36. Metaclass projection

Runtime authority:

```text
phalcom-core/src/vm/api.rs
VM::create_class
```

For class `X` with superclass `Y`:

```text
(X class).superclass == (Y class)
```

For root Object:

```text
(Object class).superclass == Class
```

For all class objects:

```text
(X class).class == Metaclass
```

## Emit for each Class `X`

Entity:

```text
Declaration(X)
Metaclass(X)
```

Edges for non-root class:

```text
X             --Inherits----> Y
X             --MetaclassOf-> X class
X class       --Inherits----> Y class
X class       --InstanceOf--> Metaclass
```

Root Object:

```text
Object        --MetaclassOf-> Object class
Object class  --Inherits----> Class
Object class  --InstanceOf--> Metaclass
```

Do not publish metaclass entities for Trait or Data.

## Metaclass symbol member invariant

The metaclass symbol's wire `members` list is empty.

Class-side members remain stored exactly once on the corresponding Class symbol with `dispatch_side = Class`.

The bundle later materializes the metaclass page view.

---

# 37. Runtime/presentation parity test

Strengthen:

```text
phalcom-core/tests/core/object_model/invariants.rs
presentation_metaclass_edges_equal_the_runtime_metaclass_chain
```

Replace stale `PortableApiTargetV1` matching with canonical entity matching.

Test must compare:

```text
runtime metaclass superclass chain
==
presentation Metaclass Inherits chain
```

The single-module parity fixture compares only the `Base` and `Derived` symbols
that it asks `build_api_surface` to project. Its semantic snapshot does not
contain the canonical `Object` source symbol, and the presentation validator
rejects relationship sources outside the selected API symbols. The root
`Object → Object class → Class` chain is therefore asserted by the fresh
full-Universe gate in P1.11, where `Object` is part of the published API.

Also assert:

```text
X → X class [MetaclassOf]
X class → Metaclass [InstanceOf]
```

Do not weaken this to string-name equality only when typed entity equality is available.

---

# 38. Subtype lattice

Add `Subtypes` edges for type-system explorer semantics.

Foundation behavior:

```text
Any      = lattice top
Never    = lattice bottom
Dynamic  = outside proper lattice
```

Do not add fake edges connecting `Dynamic` into the proper lattice.

Prefer immediate/covering edges rather than a full transitive closure.

Avoid an unconditional quadratic all-pairs subtype scan.

Use existing hierarchy/semantic relation authority where possible.

If non-nominal type lattice projection requires broader work than P1 can soundly implement, keep the explorer correct for the currently published canonical nodes and explicitly mark unsupported families rather than fabricating approximations.

---

# 39. P1.6 tests

Required graph tests:

```text
class inheritance
metaclass parallel inheritance
Object class → Class
metaclass InstanceOf
trait Refines
class/data ConformsTo
Requires
Implements
Overrides
foundation Any/Never/Dynamic placement
```

Graph edge production must be deterministic.

---

# 40. P1.7 — Bundle reclosure

## Goal

Turn the rich canonical `PRESENTATION` section into one deterministic `ApiDocBundle` without semantic reconstruction.

## Primary files

```text
telos-doc-site/src/bundle.rs
telos-doc-site/tests/acceptance.rs
```

Consider splitting `bundle.rs` if the patch materially increases it:

```text
telos-doc-site/src/bundle/
  mod.rs
  indexes.rs
  references.rs
  search.rs
  graph.rs
  symbols.rs
```

---

# 41. Add one `derive_indexes`

Create:

```rust
struct DerivedIndexes {
    by_entity: ...,

    relationships_from: ...,
    relationships_to: ...,

    superclass: ...,
    subclasses: ...,

    conformances: ...,
    conformers: ...,

    refines: ...,
    refined_by: ...,

    metaclass: ...,
    instance_class: ...,

    implementations: ...,
    overrides: ...,
}
```

Entry:

```rust
fn derive_indexes(
    symbols: &[PortableApiSymbol],
    relationships: &[PortableApiRelationship],
) -> Result<DerivedIndexes, SiteError>
```

All bundle page/index generation must use this.

Do not independently derive subclasses/conformers/metaclass links in separate functions.

---

# 42. Remove bundle-time member semantics guessing

Current function:

```text
member_group_and_kind_api(
    kind: PortableApiSymbolKind,
    side: Option<...>
)
```

should be replaced by direct semantic mapping from `PortableApiMemberKindV1`.

Example:

```rust
match member.kind {
    PortableApiMemberKindV1::InstanceField =>
        ("fields", "field"),

    PortableApiMemberKindV1::ClassField =>
        ("classFields", "field"),

    PortableApiMemberKindV1::Constructor =>
        ("constructors", "constructor"),

    PortableApiMemberKindV1::Operator =>
        ("operators", "operator"),

    ...
}
```

The bundle may decide which UI section a semantic kind belongs to, but it does not infer the semantic kind.

---

# 43. Reference-index generation

Emit deterministic `referenceIndex`.

Input union:

```text
local symbols
local members
presentation references
relationship endpoints
foundation entities
known collection/external entities
```

Bundle determines availability state:

```text
local
collection
external
```

Suggested JSON record:

```json
{
  "id": "...",
  "displayName": "Object",
  "qualifiedName": "object.object.Object",
  "kind": "class",
  "state": "local",
  "package": "universe",
  "summary": "...",
  "compactSignature": []
}
```

Known external targets remain focusable even without local page routes.

Do not drop them to plain text.

---

# 44. Search documents

Emit deterministic:

```text
searchDocuments
```

for:

- symbols;
- searchable members.

Fields:

```text
id
kind
displayName
qualifiedName
module
memberOf
summary
tokens
```

Normalize tokens deterministically.

Search must not scrape rendered HTML.

---

# 45. Metaclass page materialization

Given:

```text
Metaclass(X)
```

bundle logic:

1. resolve instance Class `X` via typed relation;
2. select `X.members` where `dispatch_side == Class`;
3. present those members on the `X class` page;
4. preserve original canonical member identity;
5. do not clone/re-key member semantic identity.

This keeps one entity per callable/field.

---

# 46. Graph bundle generation

Current `api_graph()` already has logic for:

```text
inherits
conformsTo
refines
metaclassOf
instanceOf
subtypes
```

Rework it to consume complete typed relationships.

Publish graph nodes with precomputed:

```text
id
identityKey
kind
displayName
qualifiedName
module
package
counts
headline
lattice
```

Foundation nodes:

```text
Any     lattice = top
Never   lattice = bottom
Dynamic lattice = outside
```

Layout coordinates remain absent from bundle.

---

# 47. P1.7 tests

Build a rich synthetic `PresentationSectionV1` fixture containing:

```text
Class
Metaclass
Trait
DataProduct
DataSum
TypeAlias
Constant

InstanceField
ClassField
DataComponent
Variant
VariantField
Constructor
Method
Operator
Property
AssociatedType
TypeMember
StaticCase
```

Assert:

```text
referenceIndex complete
searchDocuments deterministic
subclasses derived from edges
conformers derived from edges
metaclass page has class-side members
member identities are not duplicated
mutability preserved
type provenance preserved
associated names preserved
no internal ordinal leak
graph modes contain expected edges
```

Run bundle twice and assert byte-identical JSON.

Focused gate:

```sh
cargo test -p telos-doc-site
```

---

# 48. P1.8 — Frontend schema and semantic-token convergence

## Goal

Make the React app a strict consumer of the rich bundle and remove duplicate semantic rendering abstractions.

## Primary files

```text
apps/telos-docs/src/schema/api-docs.ts
apps/telos-docs/src/components/docs/semantic/semantic-signature.tsx
apps/telos-docs/src/components/docs/semantic/semantic-token.ts
apps/telos-docs/src/components/docs/reference-card.tsx
apps/telos-docs/src/components/docs/*
apps/telos-docs/tests/*
```

---

# 49. Tighten schema 2

After the generator is updated:

- remove legacy `enum` symbol kind;
- add explicit declaration shape;
- require semantic member kinds from the new compiler vocabulary;
- retain `mutability` and `typeProvenance`;
- validate relation kinds;
- validate reference index;
- validate foundation graph nodes.

Add `superRefine` rules:

```text
InstanceField/ClassField:
  mutability required

non-storage:
  mutability absent

Metaclass symbol:
  valid instanceClass relation/shape

Data:
  shape is DataProduct or DataSum

Class:
  shape is Class

Trait:
  shape is Trait
```

Stale/broken bundles should fail parsing rather than render partially.

---

# 50. Consolidate semantic token rendering

Current duplication:

```text
semantic-signature.tsx
  defines SemanticToken

semantic-token.ts
  defines another SemanticToken / token role map
```

Make one component authority.

Recommended:

```text
semantic-token.tsx
  TokenRole
  role→CSS mapping
  link/reference/hover behavior
  SemanticToken

semantic-signature.tsx
  group/break layout
  wrapping
  line rendering
  delegates every atom to SemanticToken
```

One token role → one style mapping.

This makes the syntax-token acceptance test meaningful.

---

# 51. Preserve current reference-card architecture

Current `reference-card.tsx` already supports:

```text
pointer hover
keyboard focus
Escape
aria-describedby
external/non-local references
compact signature
```

Do not replace it solely to satisfy a historical library preference.

Patch only correctness/accessibility gaps proven by tests.

---

# 52. Member page rendering

Renderer must consume semantic member metadata directly.

Examples:

```text
mutability
typeProvenance
dispatch side
kind
flags
deprecated
```

No string heuristics:

```text
signature.starts_with("mut ")
signature.contains("@class")
selector looks like punctuation
```

Empty member groups must not render a heading or TOC entry.

Undocumented member:

```text
show semantic signature
show no filler prose
```

Undocumented declaration:

```text
show exactly the designated declaration empty-state sentence
```

---

# 53. P1.9 — Graph loading and performance architecture

## Goal

Keep current explorer behavior while adding a measured large-graph path and isolating heavy dependencies from ordinary API routes.

Current useful code:

```text
apps/telos-docs/src/components/docs/type-system.tsx
apps/telos-docs/src/lib/graph.ts
apps/telos-docs/src/lib/graph-layout.ts
```

Preserve:

```text
object/lattice/traits/combined modes
edge filters
focus depth
search
pan/zoom
inspector
keyboard navigation
Dynamic outside-lattice treatment
```

---

# 54. Dual graph-layout path

Use:

```text
small graph
  → current deterministic layoutLayers(...)

large graph
  → lazy-loaded heavy graph/layout module
  → worker-based ELK layout
```

Add dependencies only if repository package policy permits:

```text
elkjs
optional graph rendering dependency if needed
```

A ReactFlow dependency is not mandatory if the current SVG renderer remains adequate. The acceptance requirement is isolation and scalable layout, not library brand.

Set the threshold from a real measurement.

Do not hardcode an arbitrary node count before measuring current Universe graph cost.

---

# 55. Chunk isolation

Acceptance:

- ordinary API page entry chunks do not include ELK/heavy graph code;
- `/type-system` or equivalent explorer route loads it lazily;
- worker code is separate;
- layout coordinates remain renderer-local.

If package policy blocks dependency addition, mark the performance gate `BLOCKED`, not `PASS`.

---

# 56. P1.10 — DOM-level tests

Current pure tests use Node's test runner and are valuable.

Do not replace them.

Add a minimal DOM test environment for actual React interaction.

Suitable choices:

```text
happy-dom or jsdom
@testing-library/react
@testing-library/user-event
```

Keep existing pure tests:

```text
graph.test.ts
module-tree.test.ts
relationships.test.ts
schema.test.ts
search.test.ts
sections.test.ts
symbol-routes.test.ts
syntax-tokens.test.ts
wrap.test.ts
```

Add focused component tests.

---

# 57. Required DOM tests

## Semantic signature

Assert:

- semantic type atom links independently;
- type argument atom links independently;
- external reference remains focusable without local route;
- signature wrapping changes according to groups/breaks;
- link identity comes from target data, not text parsing.

## Reference card

Assert:

```text
hover opens
focus opens
blur closes
Escape closes
aria-describedby is correct
external reference has no broken local href
```

## Storage row

Given bundle member:

```text
kind = field
mutability = mutable
typeProvenance = compilerInferred
```

assert DOM exposes the appropriate presentation without inspecting signature text.

## Type-system explorer

Assert:

```text
Tab reaches nodes
Arrow keys move
Enter/Space select
focus state is visible
```

---

# 58. P1.11 — Real Universe verification

## Goal

Prove the completed semantic pipeline on current Universe data, not only synthetic fixtures.

Rebuild/regenerate the current Universe artifact with the new presentation schema and generate the doc bundle.

Use real declarations where they exist.

Required categories:

```text
Object
Class
Metaclass
MappedIterator or equivalent generic class
Iterator or equivalent trait
generic declaration with bounds
data product
data sum
associated type
type member
mutable field
class-side callable
class-side field if Universe contains one
```

If a named example has changed, record the actual replacement fixture. Do not weaken the semantic assertion.

---

# 59. Real Universe assertions

At minimum:

```text
Object:
  Root origin
  no effective superclass

ordinary class:
  renders "is Object" when implicit

Object class:
  Inherits → Class

class metaclass:
  InstanceOf → Metaclass

class-side methods:
  appear on metaclass view
  retain original canonical member identity

associated types:
  source names visible
  no numeric requirement IDs

Any:
  foundation node, top

Never:
  foundation node, bottom

Dynamic:
  foundation node, outside lattice
  no fake subtype edge into proper lattice

algebraic sums:
  Data + DataSum
  no Enum page

stored fields:
  no "let "
  mutable storage explicitly marked

class-side signatures:
  no "@class"

local semantic reference:
  resolves to local page

known external reference:
  remains a typed external reference
```

---

# 60. P1.12 — Performance and determinism baselines

Record actual measurements; do not guess thresholds.

## Bundle size

Record:

```text
Universe api-docs.json bytes
reference index entry count
search document count
graph node count
graph edge count
```

Future growth threshold should be based on this baseline.

## Graph layout

Measure:

```text
small layout time
large/Universe layout time
worker startup overhead
main-thread blocking where measurable
```

Set the heavy-layout threshold from measured crossover/UX cost.

## JS chunk baseline

Record:

```text
entry chunk size
ordinary API route chunk size
type-system route chunk size
worker chunk size
```

Assert heavy graph implementation is absent from ordinary API page chunks.

---

# 61. Status and closeout documentation

Update:

```text
docs/implementation/ARTF006/PROGRAM.md
docs/implementation/ARTF006/STATUS.md
docs/implementation/ARTF006/C1/STATUS.md
docs/implementation/ARTF006/C1/CHECKPOINT.md
```

For each gate use explicit state:

```text
PASS
FAIL
BLOCKED
NOT RUN
```

Do not convert source inspection into a PASS claim.

Preserve historical pre-merge checkpoint data as historical context, with a reconciliation note explaining the canonical consolidated architecture.

---

# 62. Detailed acceptance-test matrix

## 62.1 Wire / presentation

| ID | Assertion |
|---|---|
| P1-WIRE-01 | Every documentable semantic entity has a canonical `PortableApiEntityRefV1`. |
| P1-WIRE-02 | Type-parameter identity does not include display name. |
| P1-WIRE-03 | Rich section encode→decode→encode is byte-identical. |
| P1-WIRE-04 | Unknown tags fail closed. |
| P1-WIRE-05 | Duplicate entity/reference/anchor/signature identifiers fail validation. |
| P1-WIRE-06 | Structured signature groups must balance. |
| P1-WIRE-07 | `Break` outside a group is rejected. |
| P1-WIRE-08 | Reference indexes must be in range. |
| P1-WIRE-09 | Old reduced intermediary layout is rejected. |
| P1-WIRE-10 | Input-order permutations encode identically. |

## 62.2 Class semantics

| ID | Assertion |
|---|---|
| P1-CLASS-01 | Implicit superclass renders `is Object`. |
| P1-CLASS-02 | Explicit `is Object` renders identically to implicit form. |
| P1-CLASS-03 | Origin remains `Explicit` vs `ImplicitObject`. |
| P1-CLASS-04 | Object is `Root` with no superclass. |
| P1-CLASS-05 | Every Class has exactly one Metaclass entity. |
| P1-CLASS-06 | Trait/Data have no Metaclass entity. |
| P1-CLASS-07 | Metaclass inheritance matches VM parallel rule. |
| P1-CLASS-08 | Object class directly inherits Class. |

## 62.3 Storage

| ID | Assertion |
|---|---|
| P1-STOR-01 | Immutable instance field is `InstanceField + Immutable`. |
| P1-STOR-02 | Mutable instance field is `InstanceField + Mutable`. |
| P1-STOR-03 | Class-side stored field is `ClassField + Class`. |
| P1-STOR-04 | Field signatures contain no `let`. |
| P1-STOR-05 | Mutability is explicit compiler metadata. |
| P1-STOR-06 | Type provenance survives compiler→wire→bundle→DOM. |

## 62.4 Callables

| ID | Assertion |
|---|---|
| P1-CALL-01 | Constructor kind derives from `SourceCallableKind::Constructor`. |
| P1-CALL-02 | Operator kind is compiler-derived, not bundle-guessed. |
| P1-CALL-03 | Class-side member carries Class dispatch metadata. |
| P1-CALL-04 | Stored class-side signature has no `@class`. |
| P1-CALL-05 | No fake `Self.` prefix is required to represent side. |
| P1-CALL-06 | Closure-valued top-level binding does not become Function. |

## 62.5 Data and associated semantics

| ID | Assertion |
|---|---|
| P1-DATA-01 | Product is `Data + DataProduct`. |
| P1-DATA-02 | Sum is `Data + DataSum`. |
| P1-DATA-03 | No `Enum` symbol kind is emitted. |
| P1-DATA-04 | Product components are immutable `DataComponent`s. |
| P1-DATA-05 | Variant fields have typed Variant parent. |
| P1-ASSOC-01 | Associated type target uses declared source name. |
| P1-ASSOC-02 | No numeric requirement ordinal leaks into signatures. |
| P1-ASSOC-03 | Same associated name in two traits produces distinct targets. |
| P1-TMEM-01 | Type member comes from checked `TypeMemberDeclarationProduct`. |

## 62.6 Constants

| ID | Assertion |
|---|---|
| P1-CONST-01 | Exposed `TopLevelConst` becomes Constant symbol. |
| P1-CONST-02 | Identity is canonical module binding. |
| P1-CONST-03 | Ordinary `let`/`let mut` do not become Constant. |

## 62.7 Graph

| ID | Assertion |
|---|---|
| P1-GRAPH-01 | `Inherits` emitted from semantic hierarchy. |
| P1-GRAPH-02 | `MetaclassOf` emitted for Class only. |
| P1-GRAPH-03 | `InstanceOf` points class objects to Metaclass. |
| P1-GRAPH-04 | Runtime and presentation metaclass chains agree. |
| P1-GRAPH-05 | `Refines`, `ConformsTo`, `Requires`, `Implements`, `Overrides` are compiler edges. |
| P1-GRAPH-06 | `Any` is top. |
| P1-GRAPH-07 | `Never` is bottom. |
| P1-GRAPH-08 | `Dynamic` is outside proper lattice. |
| P1-GRAPH-09 | Layout coordinates are absent from bundle. |

## 62.8 Bundle

| ID | Assertion |
|---|---|
| P1-BUNDLE-01 | One `derive_indexes` implementation drives reverse/forward indexes. |
| P1-BUNDLE-02 | `referenceIndex` is complete and deterministic. |
| P1-BUNDLE-03 | `searchDocuments` is deterministic. |
| P1-BUNDLE-04 | Metaclass page materializes class-side members without identity duplication. |
| P1-BUNDLE-05 | Bundle never infers mutability/dispatch/operator semantics from strings. |
| P1-BUNDLE-06 | Two builds from same section are byte-identical. |

## 62.9 UI

| ID | Assertion |
|---|---|
| P1-UI-01 | One semantic-token rendering authority exists. |
| P1-UI-02 | Empty member groups are omitted. |
| P1-UI-03 | Undocumented member shows signature without filler. |
| P1-UI-04 | Undocumented declaration uses one designated empty state. |
| P1-UI-05 | External refs remain focusable. |
| P1-UI-06 | Hover/focus/Escape behavior is DOM-tested. |
| P1-UI-07 | Graph keyboard navigation is DOM-tested. |
| P1-UI-08 | Renderer does not parse Telos semantic strings. |

## 62.10 Performance

| ID | Assertion |
|---|---|
| P1-PERF-01 | Heavy graph code absent from ordinary API route chunks. |
| P1-PERF-02 | Large graph layout uses worker path above measured threshold. |
| P1-PERF-03 | Threshold is based on measurement, not guess. |
| P1-PERF-04 | Universe bundle/reference/graph sizes are recorded as baseline. |

---

# 63. Focused verification sequence

Do not run the full repository after every change.

Use the following progression.

## Stage 1 — artifact wire

```sh
cargo test -p phalcom-compiler-artifact --test presentation_test
```

## Stage 2 — semantic projection

Confirm exact current filter names first, then run focused semantic tests, e.g.:

```sh
cargo test -p phalcom-semantic --test semantic documentation
cargo test -p phalcom-semantic --test semantic api_surface
```

If the current harness uses different filters, use the actual discovered target names and record them in closeout.

## Stage 3 — object-model parity

Run only the target/filter containing:

```text
presentation_metaclass_edges_equal_the_runtime_metaclass_chain
```

before running broader core tests.

## Stage 4 — bundle

```sh
cargo test -p telos-doc-site
```

## Stage 5 — Rust quality

After Rust implementation stabilizes:

```sh
cargo fmt --check

cargo clippy \
  -p phalcom-compiler-artifact \
  -p phalcom-semantic \
  -p telos-doc-site \
  -p telos-doc \
  --all-targets

RUSTDOCFLAGS="-D warnings" \
cargo doc -p telos-doc-site --no-deps
```

## Stage 6 — frontend

```sh
cd apps/telos-docs
pnpm test
pnpm typecheck
pnpm build
```

## Stage 7 — real Universe

```text
regenerate Universe artifact with new PRESENTATION
generate Universe docs bundle
validate schema
run real-Universe ARTF006 assertions
record bundle/chunk/layout baselines
```

Only then run any broader repository verification that project policy requires.

---

# 64. Implementation discipline for Luna

For every semantic feature, use this checklist:

```text
[ ] identify canonical semantic owner
[ ] identify stable semantic identity
[ ] extend portable entity only if necessary
[ ] add typed wire field/relationship
[ ] validate wire invariant
[ ] add compiler projection
[ ] add focused compiler test
[ ] derive bundle view/index
[ ] add bundle test
[ ] render directly from typed data
[ ] add DOM test if interactive
[ ] verify on real Universe when applicable
```

Do not implement a UI workaround before the compiler/wire path exists.

---

# 65. Explicit non-goals

P1 does **not** need to:

- redesign Telosdoc syntax;
- add first-class module functions to Telos;
- invent runtime representation for `Any`, `Never`, or `Dynamic`;
- redesign VM metaclass semantics;
- make Traits or Data runtime classes;
- create backwards-compatibility for intermediary unreleased presentation layouts;
- encode client graph coordinates in artifacts;
- replace the existing React app wholesale;
- replace the current semantic type graph;
- rebuild all Telos reflection architecture.

---

# 66. Risk register

## R1 — schema migration accidentally creates two identity systems

**Failure mode:** new metaclass/associated/foundation targets are implemented in a side table rather than `PortableApiEntityRefV1`.

**Mitigation:** P1.2 acceptance requires all interactive semantic entities to be variants of the canonical entity enum.

## R2 — declaration and relationship facts diverge

**Failure mode:** `symbol.superclass` survives beside `Inherits`.

**Mitigation:** remove duplicate authoritative fields during the same migration.

## R3 — associated types expose internal ordinals

**Failure mode:** presenter falls back to generic compiler formatter.

**Mitigation:** explicit associated-name resolution test and exhaustive semantic presenter.

## R4 — class-side fields remain invisible

**Failure mode:** projector enumerates only `surface.instance.fields_by_name`.

**Mitigation:** enumerate `FieldSignatureTable::iter_owner` and branch on `FieldSemanticSignature.side`.

## R5 — `enum` survives through compatibility code

**Failure mode:** frontend still displays historical category because schema accepts it.

**Mitigation:** remove producer support first, then tighten schema and add no-Enum acceptance gate.

## R6 — metaclass rule duplicates VM logic incorrectly

**Failure mode:** compiler projection and runtime drift.

**Mitigation:** preserve/strengthen the runtime-vs-presentation parity test.

## R7 — bundle reintroduces semantic inference

**Failure mode:** bundle guesses operators, storage, side, or relation from text.

**Mitigation:** compiler semantic kinds and explicit no-string-inference tests.

## R8 — graph performance work increases normal page bundle size

**Failure mode:** ELK/heavy graph code enters root chunk.

**Mitigation:** lazy route/module + worker + chunk inspection gate.

## R9 — current checkpoint misstates merged status

**Failure mode:** implementation agent assumes pre-merge PASS state still applies.

**Mitigation:** explicit reconciliation section and new P1 closeout matrix.

---

# 67. Recommended commit boundaries

Use commits narrow enough to bisect.

Suggested series:

```text
fix(artf005): reconcile presentation identity after semantic-docsite merge
feat(artf006): enrich canonical presentation entity and member wire
feat(artf006): add structured signature references and validation
feat(artf006): project declaration shapes and effective superclasses
feat(artf006): project storage callable data and associated members
feat(artf006): publish metaclass and type-system relationships
feat(artf006): derive semantic bundle indexes references and search
refactor(telos-docs): unify semantic token rendering
feat(telos-docs): consume rich semantic member and relation data
feat(telos-docs): add lazy large-graph worker layout
test(artf006): add DOM and real-Universe semantic docsite gates
docs(artf006): close C1.P1 with measured verification status
```

Exact commit count may differ, but do not combine the entire program into one unreviewable patch.

---

# 68. Final definition of done

ARTF006.C1.P1 is complete only when all conditions below are true:

1. No active source references the discarded `PortableApiTargetV1`.
2. `PortableApiEntityRefV1` represents every required documentable semantic entity.
3. Symbol kinds and member kinds are separate.
4. Algebraic sums are presented as `DataSum`, never `Enum`.
5. Classes always present effective superclass semantics.
6. Explicit and implicit `Object` render identically while retaining origin metadata.
7. Stored fields use Telos storage syntax and never `let`.
8. Instance and class-side stored fields are both represented.
9. Mutability is explicit semantic metadata.
10. Type provenance is explicit semantic metadata.
11. Class-side callable side is metadata, not `@class` syntax.
12. Associated types use source names rather than internal ordinals.
13. Type members are projected from checked semantic products.
14. Top-level constants use canonical module-binding identity.
15. Callable-valued bindings are not invented as top-level Function declarations.
16. `Any`, `Never`, `Unit`, `Dynamic`, and `Type` have presentation identities without fake runtime classes.
17. Every Class has the correct Metaclass presentation entity.
18. Trait/Data declarations do not acquire fake metaclasses.
19. Metaclass inheritance matches runtime semantics.
20. `Dynamic` remains outside the proper type lattice.
21. Relationships are the sole graph authority.
22. The bundle has one canonical derived-index implementation.
23. Reference index is complete and deterministic.
24. Search documents are compiler/bundle-derived, not DOM-scraped.
25. Metaclass pages reuse class-side member identities without duplication.
26. React performs no Telos semantic string parsing.
27. Semantic token rendering has one authority.
28. Hover/focus/reference behavior has DOM-level tests.
29. Graph keyboard behavior has DOM-level tests.
30. Heavy graph layout is isolated from ordinary API routes.
31. Large-graph threshold is based on measurement.
32. Artifact encoding is deterministic.
33. Bundle generation is deterministic.
34. The current Universe artifact/docsite passes the real-data semantic verification stage.
35. Status documents record actual PASS/FAIL/BLOCKED/NOT RUN state for every gate.

When these conditions hold, ARTF006.C1.P1 has established the intended contract:

> The Telos compiler publishes semantic documentation facts once, `.telosc` transports them with stable portable identity, `telos-doc-site` derives deterministic navigation/search/index views, and the React documentation app renders those facts without reconstructing the language from strings.
