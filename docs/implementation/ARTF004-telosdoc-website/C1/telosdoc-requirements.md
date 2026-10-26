# Telosdoc 2.0 — Architecture Audit and Upgrade Proposal

Telos Compiler · API Documentation · Semantic Metadata · Archon · Universe Integration

## 1. Executive assessment

Telosdoc needs to evolve from a documentation-record renderer into a complete, compiler-backed API documentation system.

The problems you identified share a common architectural cause: the current documentation pipeline primarily transports authored documentation, while a useful API documentation website must transport the complete, authoritative declaration surface of a package.

These are fundamentally different products.

A documentation comment describes a declaration. The compiler already knows what that declaration is, including its type, parameters, generic constraints, inheritance, conformance relationships, visibility, and canonical identity. Documentation generation should combine both sources of information without treating the comment as the source of semantic truth.

The target architecture should be:

```
                 Telos compiler
                       │
          ┌────────────┴────────────┐
          │                         │
    Semantic API model       DocumentationIndex
          │                         │
          │                  Authored Telosdoc
          │                  Resolved references
          │                  Examples / directives
          │                         │
          └────────────┬────────────┘
                       │
                ApiDocumentation
                       │
           Portable API presentation
                       │
         ┌─────────────┴──────────────┐
         │                            │
   Package .telosc               Source build
         │                            │
         └─────────────┬──────────────┘
                       │
               ApiDocBundle v2
                       │
              Documentation site
             React + TypeScript
             shadcn/ui + Tailwind
                       │
             Package-wide browsing
             Signatures / type links
             Inheritance / traits
             Search / cross-references
             Universe / dependencies
```

The core design decision is:

> Every eligible API declaration must exist independently of whether it has a documentation comment. Telosdoc enriches the semantic API; it does not decide whether the API exists.

This single rule resolves the largest structural weakness and prevents future features from becoming collections of renderer-specific exceptions.

## 2. Audit scope and verified findings

I inspected the current GitHub `main` code paths for artifact presentation, package documentation, API bundle generation, the React-side schema, Archon documentation commands, and manifest validation.

The code search resolved to commit `bb4c37db0a4bac74c90a359b5e5ad9221477652d`. This is an inspection of that remote tree, not a local build or executed end-to-end test. In particular, I cannot claim the following fixes have been implemented or validated at runtime.

The repository also contains an ARTF004 implementation status document identifying several site and Archon workflow items as partial or in progress; its branch status should not be interpreted as a guarantee that all the documented work remains unmerged.

### 2.1 Confirmed gap inventory

| Area                        | Current implementation                                           | Required change                                                   | Priority |
| --------------------------- | ---------------------------------------------------------------- | ----------------------------------------------------------------- | -------- |
| Undocumented declarations   | Bundle derives symbols from retained documentation records       | Generate API inventory independently from comments                | P0       |
| Declaration kinds           | Exporter writes generic `kind: "declaration"`                    | Preserve class, trait, data, enum, alias and other actual kinds   | P0       |
| Signatures                  | Mostly one identifier span                                       | Full compiler-derived typed signatures                            | P0       |
| Parameters and return types | Documentation directives provide prose, not authoritative types  | Export semantic parameter/return information                      | P0       |
| Generic bounds              | Not represented in current bundle projection                     | Export higher-kinded parameters, constraints and where clauses    | P0       |
| Conformances                | Implementation callables explicitly omitted from existing bundle | First-class conformance identities, witnesses and relationships   | P0       |
| Inheritance                 | No superclass/subclass relationship in emitted symbols           | Canonical relationships and inverse index                         | P0       |
| Parent/child ownership      | Partial placement from documentation records                     | Complete semantic ownership tree                                  | P0       |
| Signature highlighting      | Schema supports spans, exporter supplies identifiers only        | Semantic token stream and renderable signature model              | P0       |
| Semantic type links         | No compiler-derived type references exported                     | Cross-package stable targets for each referenced type             | P0       |
| Universe documentation      | Not automatically included by default                            | Built-in documentation bundle and cross-package resolution        | P0       |
| Universe manifest           | Reserved-root validation rejects its own manifest                | Privileged built-in package identity                              | P0       |
| Package collection          | Explicit `--dependencies` support exists                         | Automatic Universe inclusion and consistent multi-package routing | P1       |
| React website               | Data schema and app infrastructure exist                         | Rich declaration renderer and relationship navigation             | P1       |
| Search                      | Existing site search infrastructure                              | Typed, member-aware, package-aware API index                      | P1       |
| Documentation completeness  | Coverage counters exist                                          | Accurate coverage using semantic API inventory                    | P1       |
| Source-free parity          | Documentation loading exists                                     | Verify semantic API metadata is retained and reconstructed        | P0       |

### 2.2 The principal evidence

The clearest issue appears in:

[`telos-doc-site/src/bundle.rs`](https://github.com/aureat/phalcom-lang/blob/main/telos-doc-site/src/bundle.rs?utm_source=chatgpt.com)

The current implementation explicitly acknowledges that `PRESENTATION` records carry no type information and that documented implementation callables cannot yet be placed in the bundle schema.

The exporter currently constructs signatures resembling:

```
fn identifier(text: &str) -> Value {
    json!([{
        "kind": "identifier",
        "text": text
    }])
}
```

A declaration is then projected using effectively:

```
json!({
    "id": id,
    "name": path.join("."),
    "kind": "declaration",
    "signature": identifier(&path.join(".")),
    "members": members
})
```

This cannot produce a rich API declaration even if the React renderer is perfect. It has already lost the declaration's kind, generic constraints, callable parameters, return types, and semantic relationships.

Likewise, the current bundle model is constructed from:

```
SiteModel::build(&input.section.records, ...)
```

Consequently, API enumeration depends on retained documentation records. This is the structural reason undocumented declarations disappear.

A second important finding is in:

[`apps/telos-docs/src/schema/api-docs.ts`](https://github.com/aureat/phalcom-lang/blob/main/apps/telos-docs/src/schema/api-docs.ts?utm_source=chatgpt.com)

The Zod schema already anticipates richer symbols, signature spans, declaration kinds, and conformance groups. However, these fields are not being populated with sufficient compiler information. The frontend contract is ahead of the actual exporter, yet still lacks the semantic relationship model needed for the proposed site.

A third finding is:

[`phalcom-compiler-artifact/src/presentation.rs`](https://github.com/aureat/phalcom-lang/blob/main/phalcom-compiler-artifact/src/presentation.rs?utm_source=chatgpt.com)

Its retained records are keyed by canonical stable documentation owners and carry authored documentation. That is valuable infrastructure worth preserving, but it is insufficient as the complete API documentation representation.

Conclusion: The primary fix belongs in the compiler-to-documentation export boundary, not in React components or syntax-highlighting libraries.

## 3. Architectural requirements

### 3.1 Separate API inventory, documentation content, and site projection

The existing compiler-owned `DocumentationIndex` should remain responsible for authored documentation, attachment, semantic references, and documentation diagnostics.

It should not become the authoritative inventory of all declarations.

Introduce a separate, immutable `ApiSurfaceIndex`, sourced from the compiler's canonical semantic products.

Conceptually:

```
pub struct ApiDocumentation {
    pub package: ApiPackageIdentity,
    pub surface: Arc<ApiSurfaceIndex>,
    pub documentation: Arc<DocumentationIndex>,
    pub relationships: Arc<ApiRelationshipIndex>,
}
```

These structures have different responsibilities.

| Product                | Authority                       | Contents                                                                            |
| ---------------------- | ------------------------------- | ----------------------------------------------------------------------------------- |
| `ApiSurfaceIndex`      | Compiler semantics              | Declarations, signatures, generic types, callable parameters, visibility, ownership |
| `DocumentationIndex`   | Telosdoc pipeline               | Summaries, prose, examples, directives, resolved prose references                   |
| `ApiRelationshipIndex` | Compiler semantic relationships | Inheritance, conformances, overrides, implementations, references                   |
| `ApiDocumentation`     | Composition                     | Immutable, complete API documentation view                                          |
| `ApiDocBundle`         | Site projection                 | Versioned, portable frontend data                                                   |

This is a logical interface design, not a requirement that every proposed Rust type receive its own concrete allocation. Interning and indexed tables may be preferable where existing compiler representations already provide these capabilities.

The important boundaries are that site generation does not independently interpret Telos semantics, and documentation records do not determine which declarations exist.

### 3.2 Required invariants

The implementation should enforce the following:

API-I1 — Enumeration completeness. Every declaration eligible under the documentation visibility policy appears exactly once in the API inventory, regardless of whether it has authored documentation.

API-I2 — Semantic authority. Declaration kinds, types, bounds, ownership, inheritance, and conformances come from compiler semantic authority, never from Markdown or display-text inference.

API-I3 — Stable identities. Every linkable declaration and member has a stable identity compatible with source-free artifact loading. Display names are never sufficient as identity.

API-I4 — Source/artifact equivalence. The same compiled package produces semantically equivalent API documentation from source or a compatible `.telosc` artifact.

API-I5 — Complete relationships. Every published semantic relationship has valid endpoints, an explicit relationship kind, and a deterministic representation.

API-I6 — Presentation isolation. API documentation is not executable semantic authority. Ordinary compiler and runtime paths do not depend on or eagerly decode it.

API-I7 — Link correctness. Every internal API hyperlink resolves to a documented target or produces an explicit unresolved/external-link state. No silent first-match selection is permitted.

API-I8 — Determinism. Equivalent semantic inputs produce byte-identical normalized bundles regardless of traversal order or hash-map iteration.

API-I9 — Toolchain integration. Universe is a compiler-owned package dependency and documentation target, not an ordinary user package claiming a reserved namespace.

API-I10 — Incremental isolation. Editing a documentation comment must not invalidate semantic type checking or code generation when the executable source is unchanged.

These should become normative architectural requirements rather than incidental acceptance expectations.

## 4. Complete declaration discovery

### 4.1 Replace documentation-driven enumeration

The current effective pipeline is:

```
Source / artifact
       │
Documentation records
       │
SiteModel
       │
Rendered declarations
```

Replace it with:

```
Compiler semantic inventory
       │
       ├── Modules
       ├── Nominal declarations
       ├── Functions and methods
       ├── Properties and fields
       ├── Type members
       ├── Associated types
       ├── Variants and cases
       └── Conformances
       │
       ▼
Eligible API inventory
       │
       ├── join optional DocumentationIndex
       ├── join signatures / constraints
       └── join relationship index
       │
       ▼
Complete API documentation
```

A module page must exist when the module is part of the eligible API surface, even if the module has neither a `//!` comment nor a documented declaration.

Similarly, each class, trait, data declaration, method, property, and other documentable item should be included independently of its Telosdoc status.

### 4.2 Documentation visibility and selection policy

There is an important ambiguity in the term exported: it can mean exported by the language module system or included in the generated documentation.

These must be kept separate.

I recommend the following policy:

| API category                               | Default site                      | `--private`                      |
| ------------------------------------------ | --------------------------------- | -------------------------------- |
| Public exported declarations               | Included                          | Included                         |
| Public exported members                    | Included                          | Included                         |
| Public members inherited from dependencies | Navigable                         | Navigable                        |
| Non-exported/internal declarations         | Excluded                          | Included                         |
| Local implementation details               | Excluded                          | Included where supported         |
| Synthetic compiler declarations            | Only if part of usable public API | Explicit compiler-defined policy |
| Native API declarations exposed to Telos   | Included                          | Included                         |
| Undocumented public declarations           | Included                          | Included                         |

Example:

```
//! Persistent collections.

class Buffer<T> {
    /// Appends an element.
    append(_ value: T) -> Self {
        ...
    }

    clear() {
        ...
    }
}
```

Both `append` and `clear` must appear on the `Buffer<T>` page.

The frontend should not invent an empty documentation paragraph for `clear`. It can display the real signature and an unobtrusive documentation status.

Do not hide such declarations or change the executable export graph.

### 4.3 Coverage must be derived from the same inventory

Coverage should follow this basic definition:

\\[ \operatorname{Coverage} = \frac{\text{eligible API items with accepted documentation}} {\text{all eligible API items}} \\]

The denominator must not depend on how many documentation records were created.

Coverage should support two views:

- Public API coverage, which is the default quality metric.
- All-declaration coverage, for internal documentation audits.

The report should distinguish type-level, member-level, and module-level documentation. It should also distinguish authored documentation from inherited or synthesized documentation, so a method cannot receive misleading coverage credit merely because an interface declaration has a comment.

## 5. Full semantic signatures

This is the most technically important part of the upgrade after API enumeration.

A signature must be a compiler-authored semantic representation that is also renderable as Telos source.

It should not simply be a highlighted copy of some arbitrary source range, and it should not be reconstructed from a declaration's display name.

### 5.1 Required signature information

For each applicable declaration, export:

- Actual declaration kind and relevant modifiers.
- Canonical declaration or callable identity.
- Authored identifier or full method selector.
- Generic parameters, parameter kinds, defaults if supported, and bounds.
- Higher-kinded type parameter arity and kind.
- Callable parameters, external labels, internal names, ownership modes, and types.
- Return type, including an explicitly distinguished missing/inferred return representation.
- Trait and type constraints, including `where` clauses.
- Superclass or inherited nominal type.
- Required and provided associated types.
- Type aliases and their target expressions.
- Variadic, static/class-side, mutability, constructor, operator, or other relevant modifiers.
- Source-order information where presentation requires it.

For example, the declaration:

```
trait Applicative<F: Type -> Type>
    where Self |= Functor<F>
{
    @class pure<A>(_ value: A) -> F<A>
}
```

should produce a header that can reproduce its meaning precisely.

The site must know that `F` is a higher-kinded parameter, `Type -> Type` is a kind expression, `Functor` is a referenced trait, `Self |= Functor<F>` is a conformance constraint, and `pure` is a class-side callable whose return type is `F<A>`.

### 5.2 Structured semantic signature model

Use structured types for semantic information, paired with a normalized display token sequence.

A proposed design:

```
pub struct ApiSignature {
    pub form: ApiSignatureForm,
    pub tokens: Box<[ApiSignatureToken]>,
    pub format_version: u32,
}

pub enum ApiSignatureForm {
    Nominal(ApiNominalSignature),
    Trait(ApiTraitSignature),
    Callable(ApiCallableSignature),
    Field(ApiFieldSignature),
    TypeAlias(ApiTypeAliasSignature),
    AssociatedType(ApiAssociatedTypeSignature),
    Conformance(ApiConformanceSignature),
    // Other supported forms
}

pub struct ApiCallableSignature {
    pub selector: StableCallableRef,
    pub side: StableDispatchSide,
    pub generic_parameters: Box<[ApiGenericParameter]>,
    pub parameters: Box<[ApiParameter]>,
    pub return_type: Option<ApiTypeExpr>,
    pub constraints: Box<[ApiConstraint]>,
}
```

The actual implementation should reuse existing compiler type identities and metadata where available. These are conceptual DTO boundaries; introducing parallel semantic type ownership would be a mistake.

### 5.3 Export a type-expression tree

Strings alone cannot support accurate semantic linking.

Proposed portable type expression model:

```
pub enum ApiTypeExpr {
    Named {
        target: ApiSymbolRef,
        arguments: Box<[ApiTypeExpr]>,
    },

    TypeParameter {
        parameter: ApiGenericParameterRef,
    },

    SelfType,

    Function {
        parameters: Box<[ApiTypeExpr]>,
        result: Box<ApiTypeExpr>,
    },

    Tuple(Box<[ApiTypeExpr]>),

    Applied {
        constructor: Box<ApiTypeExpr>,
        arguments: Box<[ApiTypeExpr]>,
    },

    Projection {
        base: Box<ApiTypeExpr>,
        member: ApiSymbolRef,
    },

    Kind {
        expression: ApiKindExpr,
    },

    // Additional variants matching actual Telos semantics.
}
```

The exact variants should be determined by auditing Telos's canonical type algebra. Do not add constructs that the language doesn't have, and do not silently flatten constructs that it does have.

An essential detail is that type parameters and associated types must have their own linkable identities. They are not always globally navigable page symbols, but they are meaningful local anchors or semantic references.

For example:

```
fn transform<T: Serializable>(
    _ value: T
) -> Result<String, Error>
```

The renderer should distinguish `T` from `Serializable`, `Result`, `String`, and `Error`. The latter references should navigate to the appropriate declarations. `T` should link or point to its type parameter definition within the current signature.

### 5.4 Handle omitted and inferred type annotations correctly

The source signature and the compiler-resolved type are not necessarily identical.

If the source omits a return annotation, the documentation generator should not silently rewrite the declaration as though the developer had authored an explicit one.

Use both representations where relevant:

```
pub struct ApiTypeAnnotation {
    pub authored: Option<ApiTypeExpr>,
    pub resolved: ApiTypeExpr,
    pub origin: ApiTypeOrigin,
}

pub enum ApiTypeOrigin {
    Explicit,
    Inferred,
    Synthesized,
}
```

This permits an accurate source-like signature alongside an optional resolved-type hint.

Do not expose unstable inference variables or inference-debug strings.

## 6. Rich signature highlighting and linking

The frontend already defines signature spans with kinds such as `keyword`, `identifier`, `punctuation`, `type`, and `text`. Keep that general approach, but enrich it.

### 6.1 Proposed signature token contract

```
type SignatureTokenKind =
  | "keyword"
  | "declaration"
  | "method"
  | "operator"
  | "type"
  | "typeParameter"
  | "parameter"
  | "constraint"
  | "modifier"
  | "punctuation"
  | "literal"
  | "whitespace";

interface SignatureToken {
  text: string;
  kind: SignatureTokenKind;
  target?: ApiSymbolRef;
  role?: "definition" | "reference";
  breakBefore?: "never" | "soft" | "hard";
  indentLevel?: number;
}
```

This should preserve authored method selectors and labels, including punctuation and arity. Do not treat the method base name alone as a complete method identifier.

The display-token stream is for rendering, copying, and syntax emphasis. The separate structured signature representation is for filtering, type-aware search, relationship analysis, and future integrations.

### 6.2 Proposed presentation

Trait

universe.functional.higher_kinded

trait Applicative< F: Type ->  Type>

&#x20;   where Self |= Functor< F >

&#x20;Inherits Functor contract

&#x20;Semantic type references

Class-side requirements

@class pure< A>(\_ value: A) -> F< A>

Illustrative site appearance. In the implementation, compiler-resolved type references become hyperlinks; token colors are theme-controlled.

For large signatures, soft wrapping should occur at semantic boundaries such as a parameter list, generic parameter separator, or `where` clause—not arbitrary character positions.

### 6.3 Use separate renderers for signatures and code examples

There are two different highlighting use cases:

Declaration signatures are structured semantic data. Render them with React components over typed compiler-provided spans.

Code examples and fenced Telos code are source text. Highlight them with a maintained Telos grammar, preferably using Shiki and a TextMate grammar compatible with existing editor highlighting. Shiki supports custom grammars and highlighting transformations.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://shiki.style\&sz=32)

Shiki

+1



The same color taxonomy should be used by both systems, but the source example highlighter should not be responsible for discovering declaration identities.

For rich documentation snippets, add optional semantic annotation of examples where a compiler-produced token map is available. An uncompiled Markdown code fence should still highlight lexically, without pretending its references have been semantically resolved.

## 7. Inheritance, conformances, and ownership

### 7.1 Model relationships as first-class documentation data

Do not add ad hoc `superclassName`, `implementsNames`, and `subclassesNames` strings to individual pages.

Use canonical relationship edges between stable symbols.

```
pub enum ApiRelationshipKind {
    Contains,
    Inherits,
    ConformsTo,
    Refines,
    Requires,
    Implements,
    Overrides,
    Specializes,
    References,
    Reexports,
}

pub struct ApiRelationship {
    pub source: ApiSymbolRef,
    pub target: ApiSymbolRef,
    pub kind: ApiRelationshipKind,
    pub context: Option<ApiRelationshipContext>,
}
```

This enum is a proposed documentation vocabulary. Each emitted edge must correspond to an actual Telos semantic fact; not every relationship is necessarily supported for every declaration kind.

Important distinctions:

- Inheritance is not trait conformance.
- Trait refinement is not nominal superclass inheritance.
- Conformance implementation is not ordinary declaration containment.
- Method override is not equivalent to a same-named member.
- Re-export is a new exposure path, not ownership transfer.

Preserving these distinctions avoids incorrect navigation and false type hierarchies.

### 7.2 First-class conformance records

Trait conformance is one of the most important missing API concepts.

The current portable owner enum can identify callables whose owner is a conformance, but it has no top-level `Conformance` documentation owner variant. Consequently, implementation-owned callables are difficult to place as normal API entities.

Introduce a stable conformance documentation identity, using Telos's existing conformance identity mechanism.

A conformance's documentation representation should include:

```
pub struct ApiConformance {
    pub id: ApiConformanceRef,
    pub implementing_type: ApiTypeExpr,
    pub trait_type: ApiTypeExpr,
    pub generic_parameters: Box<[ApiGenericParameter]>,
    pub constraints: Box<[ApiConstraint]>,
    pub members: Box<[ApiSymbolRef]>,
    pub origin: ApiConformanceOrigin,
}
```

`ApiConformanceRef` must be backed by canonical stable conformance identity. It must not be derived from a `Debug` representation or merely the rendered pair of type and trait names.

This matters for conditional and generic conformances, imported conformances, and implementations whose distinguishing identity includes more than a displayed target pair.

For example, the UI should be able to show a declaration's conformance to `Functor<F>`, link to the trait, display its constraints, and show which implementation methods satisfy each requirement.

Also distinguish an explicit declared conformance from a conformance established through the language's other supported mechanisms. The site must not label every proven conformance as though it were explicitly written in source.

### 7.3 Superclasses and subclasses

Every class page should expose:

- Direct superclass.
- Transitive ancestor chain.
- Direct subclasses within the documentation collection.
- Transitive descendants, optionally expanded.
- Inherited members.
- Overridden and overriding members.
- Implemented traits and their methods, where relevant.

The compiler exports the direct relationship. The site index computes the inverse relationship for `subclasses`.

This prevents every class record from containing redundant copies of all descendants.

Example:

Inheritance

Class

Object

universe

Collection

Current declaration

Sequence

Direct subclass

Set

Direct subclass

Illustrative hierarchy; these names and relationships are not asserted to be the actual Universe class hierarchy.

The interface should offer a compact ancestry view by default, with the full hierarchy available on demand. Large hierarchies must not become enormous diagrams or force expensive client-side graph layouts.

### 7.4 Preserve ownership and method origin

A method may be declared on a class, inherited from another class, supplied by a conformance, or satisfy an interface requirement.

The website must show those distinctions.

For instance, an inherited member should not be misrepresented as locally declared. Render its name and signature while retaining a link to the defining owner.

The same principle applies to type members, variant members, associated types, nested declarations, and members introduced by other supported language constructs.

A site navigation node should have both:

```
interface ApiNavigationNode {
  symbol: ApiSymbolRef;
  canonicalOwner?: ApiSymbolRef;
  displayParent?: ApiSymbolRef;
}
```

The display hierarchy may differ from canonical ownership—for example, an inherited method may appear on a derived class page while retaining the base class as its declaring owner.

## 8. Artifact and bundle schema upgrade

### 8.1 Keep artifact presentation separate from runtime semantic authority

The existing Telosdoc specifications establish a sound boundary: `PRESENTATION` is optional, presentation-only data, while executable semantics remain in the compiler's canonical products.

Preserve this.

The upgrade should add an API surface projection to the presentation format without moving documentation into `QUERY_IMAGE`, contaminating semantic fingerprints, or making VM startup decode documentation.

I recommend a logical schema resembling:

```
pub struct ApiPresentationV2 {
    pub metadata: ApiPresentationMetadata,
    pub symbols: Box<[PortableApiSymbol]>,
    pub signatures: Box<[PortableApiSignature]>,
    pub relationships: Box<[PortableApiRelationship]>,
    pub documentation: Box<[PortableDocumentationRecordV1]>,
    pub coverage: ApiCoverage,
}
```

The existing documentation record representation should be reused wherever feasible. `PortableDocumentationRecordV1` already captures important content and identity infrastructure and need not be redesigned merely because the enclosing artifact evolves.

### 8.2 Separate two version numbers

Avoid using one number as both the artifact representation schema and the frontend JSON schema.

I recommend:

```
PRESENTATION payload schema: 2
ApiDocBundle JSON schema:    2
```

These happen to start with the same number but are independently versioned.

A future React layout change should not force `.telosc` artifact migration. Likewise, a binary encoding optimization should not necessarily change the frontend API contract.

### 8.3 Compatibility and migration

The new implementation must support realistic existing artifacts.

| Artifact input                          | Expected behavior                                                                                                    |
| --------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Schema v2 with API inventory            | Full documentation site                                                                                              |
| Schema v1 with documentation records    | Legacy documentation-only site with explicit limited-capability state                                                |
| No `PRESENTATION` section               | Try compatible semantic API projection where supported; otherwise explain that documentation metadata is unavailable |
| Malformed presentation                  | Typed validation failure                                                                                             |
| Incompatible future presentation schema | Clear unsupported-version diagnostic                                                                                 |
| Source package                          | Full API projection when semantic compilation succeeds                                                               |

Do not synthesize undocumented declarations from the v1 records and then claim the resulting site is complete.

If a v1 artifact has enough independently retained semantic metadata to recover an API inventory, it may be possible to upgrade the documentation view. This must be verified against the actual artifact authority and stable identity mappings.

Do not assume the entire compiler's semantic universe can be reconstructed from an arbitrary old `.telosc` just because a runtime can execute it.

### 8.4 Stable symbol references

The present React schema uses strings such as module-qualified symbol names. Those are useful for display but are not sufficient for versioned, cross-package linking.

A portable reference should include package identity and a stable symbol identity.

Conceptually:

```
interface ApiSymbolRef {
  package: {
    name: string;
    version: string;
    identity?: string;
  };

  symbol: string;
  member?: string;
}
```

The strings in this example must encode stable portable identities, not transient session IDs, arbitrary memory identifiers, or merely display names.

Prefer referencing the repository's existing stable project, declaration, and callable reference types when implementing the Rust representation.

Critical concern: Two packages can have the same name and version in distinct local or registry identities. Routing and reference resolution must not automatically treat them as the same package unless package identity rules establish that equivalence.

The public URL may remain human-readable, but the internal link graph requires stronger identity.

### 8.5 Bundle JSON v2 example

An illustrative abbreviated representation:

```
{
  "schema": 2,
  "package": {
    "name": "universe",
    "version": "0.1.0"
  },
  "symbols": [
    {
      "id": "stable:applicative",
      "kind": "trait",
      "name": "Applicative",
      "module": [
        "functional",
        "higher_kinded"
      ],
      "visibility": "public",
      "documented": false,
      "signature": "signature:applicative",
      "relationships": [
        "relationship:applicative-functor"
      ],
      "members": [
        "stable:applicative-pure"
      ]
    }
  ],
  "relationships": [
    {
      "id": "relationship:applicative-functor",
      "kind": "requires",
      "source": "stable:applicative",
      "target": {
        "package": "universe",
        "symbol": "stable:functor"
      }
    }
  ]
}
```

The `stable:*` strings above are placeholders demonstrating data relationships, not proposed literal stable-ID generation algorithms.

For the production schema, keep signatures in structured tables or records and reference them from symbols. This minimizes repeated storage when multiple pages refer to inherited declarations.

## 9. Universe must become a default documentation dependency

### 9.1 Expected user experience

From an ordinary Telos package:

```
archon doc
archon doc serve
```

The generated site should show the current package and its standard Universe dependency.

A declaration such as:

```
fn parse(_ value: String) -> Result<Int, Error>
```

should allow navigation to `String`, `Result`, `Int`, and `Error` if they have canonical documentation targets.

A package author should not have to run `archon doc --dependencies` merely to get working links to the language's standard types.

### 9.2 Distinguish the default Universe from ordinary dependencies

I propose three documentation inclusion levels:

| Level        | Included packages                              | Default                                       |
| ------------ | ---------------------------------------------- | --------------------------------------------- |
| Core         | Current package + toolchain Universe           | Yes                                           |
| Dependencies | Core + resolved direct/transitive dependencies | `--dependencies`                              |
| Standalone   | Current package only                           | Explicit `--no-universe`, if genuinely needed |

The Universe inclusion is a toolchain policy. Its identity must come from the selected toolchain, not a filesystem guess or an ordinary dependency declaration.

This ensures the documentation refers to the same Universe version against which the package was compiled.

### 9.3 Where Universe documentation lives

There are two separate outputs:

The Universe documentation source of truth lives in the compiler-accessible API presentation attached to the Universe artifact or a companion artifact validated against the same toolchain identity.

The website output lives in Archon's standard generated documentation directory.

Recommended layout:

```
toolchain/
├── toolchain.toml
├── artifacts/
│   └── universe.telosc
└── share/
    └── telos/
        └── docsite/
            ├── index.html
            └── assets/
```

For a repository development toolchain, the existing `toolchain.toml` points its documentation renderer to `apps/telos-docs`; that is a development arrangement, while a published toolchain should carry the prepared renderer assets.

The Universe API bundle should normally be generated or cached independently of each user project:

```
toolchain cache/
└── docs/
    └── <universe-artifact-identity>/
        └── api-docs.json
```

The path is illustrative; reuse an established cache/root policy if the toolchain system has one. The key must be based on validated artifact and schema identity.

The generated package site can include or reference an appropriately staged copy.

### 9.4 Do not regenerate Universe for every documentation command

This is a particularly important performance requirement given Telos's ongoing incremental compilation work.

The normal execution path should be:

```
Selected toolchain
      │
      ├── Existing universe.telosc
      │        │
      │        └── Read retained API documentation
      │
      └── Current package
               │
               └── Incrementally compile / project
                          │
                          ▼
                     Combined site
```

Documentation generation must not recompile the entire Universe source package simply to obtain its declaration metadata.

If the installed Universe artifact lacks the new API presentation, the toolchain should have an explicit compatibility path. For a new v2-capable toolchain, publishing should guarantee the required Universe metadata is available.

### 9.5 Cross-package navigation requirements

When clicking a Universe type, the system should resolve the target within the currently selected documentation collection.

Proposed URL structure:

```
/p/universe/0.1.0/type/functional.higher_kinded.Applicative
/p/universe/0.1.0/type/functional.higher_kinded.Functor

/p/my-package/1.0.0/type/collections.MyCollection
```

The exact URL slug scheme must be collision-safe and should not become the canonical identity of the declaration.

When the target package is in the current collection, navigate locally. When it is not included but has a configured trusted documentation location, offer an external link. When neither is available, retain the typed identifier without generating a misleading URL.

## 10. Fix `archon` inside `packages/universe`

This issue is independently confirmed and should be fixed in the first implementation slice.

### 10.1 Root cause

The package manifest declares:

```
[package]
name = "universe"
namespace = "universe"
version = "0.1.0"

[lib]
```

In [`phalcom-modules/src/manifest.rs`](https://github.com/aureat/phalcom-lang/blob/main/phalcom-modules/src/manifest.rs?utm_source=chatgpt.com), the shared manifest validator declares:

```
const RESERVED_NAMESPACES: [&str; 3] =
    ["core", "universe", "std"];
```

The validator rejects any package namespace in that set.

This is correct for ordinary user packages but incorrect when loading the genuine compiler-owned Universe source project.

Moreover, the error arises before a normal Archon session can finish opening the package graph. Merely special-casing `archon doc` would leave `archon check`, `archon build`, and the shared project-loading consumers broken.

### 10.2 Reject the tempting shortcuts

Do not implement:

```
if namespace == "universe" {
    return Ok(namespace);
}
```

That would allow arbitrary packages to claim the compiler-owned import root.

Do not allow it based on the directory name either:

```
path.ends_with("packages/universe")
```

Path names are mutable and spoofable.

Likewise, neither `package.name = "universe"` nor a new editable manifest flag such as `builtin = true` should grant privileged namespace authority by itself.

### 10.3 Recommended solution: trusted built-in package identity

The manifest parser needs to distinguish:

1. Syntactic validation of the manifest.
2. Privileged namespace ownership policy.
3. Compiler/project-loader authorization for a built-in package.

A suggested design:

```
pub enum ManifestAuthority<'a> {
    Ordinary,
    CompilerBuiltin {
        identity: &'a TrustedBuiltinIdentity,
    },
}
```

`TrustedBuiltinIdentity` must be constructed by a trusted resolver/toolchain context and not deserialized from `Archon.toml`.

The manifest can be parsed independently of privilege, but accepting its reserved namespace as the active compiler-owned Universe root requires a matching trusted identity.

### 10.4 How to authorize the physical Universe project

For the repository's real `packages/universe` development package, the authorization should be supplied by an explicit trusted compiler/repository build context.

Conceptually:

```
let project = ProjectLoadContext::for_builtin_universe(
    validated_universe_source_identity,
);

let manifest = Manifest::load_with_context(path, &project)?;
```

The important requirements are:

- Trusted identity is established outside the manifest text.
- Ordinary packages cannot claim a reserved root.
- A permitted Universe manifest must resolve to the expected built-in source/project identity.
- Conflicting imports and dependency aliases remain prohibited.
- Other reserved roots such as `core` and `std` are not implicitly authorized.
- The same policy is used by Archon, compiler project loading, and LSP.
- The privilege must not be inferred from a filename or working directory alone.

The exact authority can be established through an existing trusted built-in project marker or an explicitly validated repository development context. Before introducing a new privileged identity format, audit existing `phalcom-modules` built-in loading and toolchain source identity handling to reuse their authority.

### 10.5 Built-in development mode vs normal user mode

There should be two clearly distinguished workflows.

For an ordinary user package:

```
archon check
archon build
archon doc
```

The toolchain's Universe is an external compiler-owned dependency.

For Universe development itself:

```
cd packages/universe

archon check
archon doc
archon doc serve
```

The root project is the trusted physical Universe source package.

In the latter case, the compiler should not load the existing toolchain Universe and then treat the local source project as a second, conflicting `universe` package. It needs a deliberate built-in-source overlay or development-root policy.

This policy must define exactly how source declarations supersede the precompiled Universe while retaining whatever bootstrap primitives and native authority the compiler requires.

Do not solve it by blindly removing the precompiled Universe from the loader: doing so may break the compiler's bootstrap dependencies.

### 10.6 Required security and correctness tests

At minimum:

| Test                                                        | Expected result                         |
| ----------------------------------------------------------- | --------------------------------------- |
| Ordinary package uses `namespace = "universe"`              | Rejected                                |
| Ordinary package named `universe` claims reserved namespace | Rejected                                |
| Spoofed `packages/universe` path                            | Rejected                                |
| Trusted physical Universe source with matching identity     | Accepted                                |
| Trusted context with mismatched manifest                    | Rejected                                |
| Ordinary package uses `namespace = "core"`                  | Rejected                                |
| Ordinary package uses `namespace = "std"`                   | Rejected                                |
| Universe project loaded through Archon                      | Succeeds                                |
| Universe project loaded through compiler project loader     | Succeeds                                |
| Universe source and precompiled bootstrap artifact coexist  | No identity collision                   |
| `archon doc` from Universe source root                      | Generates actual Universe documentation |

Fix this in the shared manifest/project authority layers before continuing with the site work.

## 11. Documentation website: modern API explorer

### 11.1 Keep React, shadcn/ui, and the existing application location

The current repository already has the appropriate application boundary:

```
apps/telos-docs/
```

Keep it there. Do not move a separate React application into every package or under `packages/universe`.

The generator and the frontend should remain independent components:

```
telos-doc-site/      Rust API bundle projection
apps/telos-docs/     React documentation website
archon/              orchestration, serving, packaging
```

The frontend should remain a static, toolchain-packaged application that consumes versioned data bundles. A local server should be optional for reading generated output, not a required backend for rendering API pages.

### 11.2 Recommended technology stack

| Layer               | Recommendation                                              |
| ------------------- | ----------------------------------------------------------- |
| UI                  | React + TypeScript                                          |
| Build               | Vite                                                        |
| Components          | shadcn/ui + Radix primitives                                |
| Styling             | Tailwind CSS                                                |
| Routing             | Lightweight client router with static-hosting compatibility |
| Signature rendering | Typed React semantic-token components                       |
| Code highlighting   | Shiki with Telos grammar                                    |
| Markdown            | Sanitized compiled Markdown/HTML                            |
| Search              | Client-side prebuilt symbol index                           |
| Validation          | Zod at bundle ingress                                       |
| Icons               | Lucide                                                      |
| Data                | Precomputed versioned JSON, loaded by route                 |
| Hosting             | Static directory, packaged into toolchain                   |

There is no compelling reason to introduce a mandatory Node.js backend, runtime compiler service, or database for the normal documentation website.

### 11.3 Proposed interface hierarchy

Telos API

universe / 0.1.0

NAVIGATION

functional

higher_kinded

Applicative

Functor

Monad

Built-in packages

universe

universe / functional / higher_kinded

# Applicative

Trait

Public

Generic

trait Applicative\<F: Type -> Type>

&#x20; where Self |= Functor\<F>

Requirements

pure\<A>(\_ value: A) -> F\<A>

Class-side requirement

Relationships

Refines Functor\<F> · Used by Monad\<F>

Compact conceptual layout. Desktop should use a three-column layout when space permits: navigation, content, and on-this-page outline.

The visual target should be closer to ScalaDoc's rich declaration-oriented experience than a generic Markdown documentation theme.

The important features are dense, navigable declarations; immediate hierarchy information; well-structured member tables; and compact signatures that look like real Telos.

### 11.4 Declaration page information architecture

A nominal declaration page should use this hierarchy:

| Section                 | Purpose                                                       |
| ----------------------- | ------------------------------------------------------------- |
| Breadcrumbs             | Package, module, enclosing type                               |
| Title and badges        | Name, actual declaration kind, visibility, relevant modifiers |
| Signature               | Full highlighted declaration header                           |
| Summary                 | Concise authored description                                  |
| Inheritance/constraints | Parent, trait refinement, type constraints                    |
| Overview                | Full Telosdoc body                                            |
| Type parameters         | Parameter kinds, bounds, documented meaning                   |
| Constructors            | Available construction API                                    |
| Fields/properties       | Types, accessors, mutability where relevant                   |
| Methods/operators       | Grouped by instance/class side                                |
| Conformances            | Traits implemented, with conditions and witnesses             |
| Inherited members       | Grouped by defining owner                                     |
| Subclasses              | Direct and optionally transitive descendants                  |
| Examples                | Highlighted Telos code                                        |
| Related symbols         | Semantic references, associated APIs                          |
| Source                  | Safe source-location link where available                     |

Conditional sections should disappear when irrelevant. Empty documentation prose should not generate large blocks of wasted space.

### 11.5 Method presentation

A method card must display the entire callable signature immediately, rather than making users open a detail view just to discover a parameter type.

Example:

```
@clashable
map<B>(
    _ transform: (Element) -> B
) -> Vector<B>
```

Underneath:

- Brief summary.
- Parameter documentation.
- Return documentation.
- Generic constraints if applicable.
- Defining owner.
- Override or trait requirement origin.
- Full documentation expandable or directly visible.

One important usability detail is overloaded or same-base methods. The page must distinguish their actual selectors using Telos's canonical callable identity rather than the human-readable name `map` alone.

### 11.6 Semantic navigation

Every reference that denotes an API symbol should navigate correctly, including references inside:

- Signatures.
- Type arguments.
- Generic bounds.
- `where` clauses.
- Superclass declarations.
- Conformance declarations.
- Type aliases.
- Associated types.
- Callable return types.
- Parameter types.
- Inherited member groups.
- Telosdoc prose references.
- Search results.

This should use one common symbol-resolution and routing service, not separate link-building logic in each React component.

A `SymbolLink` component should accept a canonical resolved target object. It should not be given a name string and expected to guess which declaration the name denotes.

### 11.7 Cross-reference actions

Additional useful affordances:

- Copy fully qualified declaration name.
- Copy complete signature as valid Telos text.
- Copy stable documentation permalink.
- Navigate to parent declaration.
- Navigate to overridden or implemented requirement.
- Jump to source location.
- Switch package/version.
- Reveal symbol in the navigation tree.
- Search within members of the current declaration.

Keyboard navigation, accessible focus states, responsive layouts, and reduced-motion support should be part of the implementation, not deferred polish.

## 12. Additional gaps not explicitly listed

These should be incorporated now, because they influence the data model and cannot all be added cleanly as frontend-only follow-ups.

### 12.1 Re-exports and aliases

An API symbol can be defined in one module and exposed from another.

The documentation system needs to distinguish the canonical declaration identity from its public exposure paths.

A re-export should be discoverable under the module that exposes it, while its documentation and semantic identity continue to point to the original declaration.

Without this distinction, module navigation and search can incorrectly imply that a declaration belongs to multiple modules.

### 12.2 Generic and conditional conformance display

Do not only show a trait name. Display the applicable generic arguments and conditions.

A conditional conformance may be meaningful only under additional constraints. Those constraints must remain visible and clickable.

### 12.3 Inherited documentation

A callable implementing a documented trait requirement may reasonably display that requirement's documentation as inherited content when it has no authored documentation of its own.

This should be an explicit presentation policy.

Retain both the effective text and its provenance so the UI can say where it came from. Do not silently convert inherited documentation into authored documentation.

### 12.4 Native members and compiler-supplied declarations

Universe includes compiler-backed or native-supplied functionality. All public native-facing Telos APIs must be represented even when their executable implementation lives in Rust.

The source language declaration interface should be the primary documentation owner where one exists. Native documentation should remain a fallback according to the existing Telosdoc ownership policy.

### 12.5 Source links and privacy

Expose repository-relative paths and line ranges only when source-location information is available and allowed.

Never serialize absolute developer paths such as `/Users/...` into published documentation.

Source URLs should be constructed from validated repository metadata or trusted source-link configuration, with revision anchors where possible.

### 12.6 API change detection

Once stable API inventories exist, Telosdoc can support:

```
archon doc diff --against <previous-version>
```

This should eventually distinguish:

- Added and removed declarations.
- Changed callable signatures.
- Changed visibility or constraints.
- Added or removed conformances.
- Changed superclass relationships.
- Documentation-only changes.

Do not implement compatibility classification until Telos has defined the necessary semantic compatibility rules. An API diff can identify structural changes before it can reliably classify every change as breaking or non-breaking.

### 12.7 Version-aware search

Search results should contain at least symbol kind, package/version, qualified name, member selector, signature summary, and search keywords.

Do not index only authored documentation. Undocumented declarations must remain searchable.

Use compiler-derived canonical names and member identities, with optional authored summaries for ranking.

### 12.8 Documentation diagnostics

Introduce explicit diagnostics for presentation defects such as:

```
doc.api.missing_target
doc.api.invalid_signature
doc.api.unresolved_relationship
doc.api.duplicate_symbol
doc.api.unknown_package
doc.api.incomplete_artifact
doc.api.unsupported_schema
doc.api.invalid_visibility
```

Prefer diagnosis at the compiler/export boundary. The frontend should validate its received schema and render gracefully, not repair inconsistent compiler facts.

### 12.9 API generation failure policy

A documentation generator must not publish a site that silently omits valid declarations because a serializer lacks support for their kind.

Define two distinct outcomes:

- A declaration kind is genuinely unsupported in the language/documentation contract: fail or report a clearly declared capability limitation.
- A supported declaration cannot be serialized: implementation correctness failure.

Do not treat silently omitted implementation members as successful export.

### 12.10 Documentation comments on conformances

The Telosdoc ownership and attachment specification should explicitly define documentation comments before conformance blocks and how they attach.

Where the language supports such blocks, the documentation model should distinguish documentation of the conformance itself from documentation of individual implementation methods.

### 12.11 Documentation of type families and variants

Extend the inventory beyond nominal types to cover associated type requirements, static domains and cases, variant families, variant fields, and nested type declarations.

The current portable documentation owner enum already contains several of these categories. The problem is that owning a documentation record does not yet guarantee the corresponding entity is represented in a complete API surface.

### 12.12 Frontend performance and distribution

Generate route-specific or module-specific JSON shards for large API collections. Avoid hydrating the entire Universe and all transitive dependencies merely to open one type page.

Precompute search indexes and relationship inverses. Serve compressed static assets with content hashes.

A client-only router also needs static-host compatibility: either emit route entry files, use a known fallback server configuration, or choose a routing strategy that works from `file://` where offline direct opening is a supported goal.

These are distribution requirements, not merely frontend implementation details.

## 13. Reference architecture from existing documentation systems

Three established systems provide useful architectural precedents.

| System   | Relevant feature                                                                                 | Telosdoc application                                                        |
| -------- | ------------------------------------------------------------------------------------------------ | --------------------------------------------------------------------------- |
| rustdoc  | Compiler-aware API pages, cross-linked types, implementor sections, anchor navigation and search | Full API inventory, trait implementation browsing, stable declaration links |
| Scaladoc | Rich language-aware signatures, declaration relationships, type-centric browsing                 | Visual design, generics, inheritance and conformance presentation           |
| TypeDoc  | Structured reflection tree with declarations, parents, children and signature nodes              | Explicit ownership hierarchy and frontend-independent documentation graph   |

Rustdoc's documentation navigation already treats fields, variants, and other declaration details as deep-linkable entities, and supports path-aware search.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://doc.rust-lang.org\&sz=32)

The rustdoc book

+1



TypeDoc's reflection model explicitly includes declaration, container, parameter, signature, and type-parameter representations, with parent/child traversal.&#x20;

[image](https://www.google.com/s2/favicons?domain=https://typedoc.org\&sz=32)

TypeDoc API - v0.28.20



The most important lesson is to adopt these systems' semantic modeling strategy, not merely their visual layout.

Telosdoc should have its own compiler-derived declaration model while using ScalaDoc-like typography and interactive presentation.

## 14. Implementation roadmap

I recommend six incremental slices, with correctness gates at each boundary.

Slice 1 — Built-in Universe authority and manifest repair

Fix shared manifest namespace authorization, establish trusted Universe development identity, and verify Archon project loading. Cover `archon check`, `archon build`, and `archon doc` command entry paths.

Gate: Genuine Universe accepted; forged reserved-root packages rejected. No dependency-identity collisions.

Slice 2 — Complete semantic API surface and signatures

Implement `ApiSurfaceIndex`, declaration-kind projection, parent ownership, full callable signatures, type expressions, generic bounds, and visibility filtering. Use synthetic compiler fixtures first.

Gate: All eligible declarations, documented or otherwise, appear with correct semantic signatures.

Slice 3 — Relationship graph and artifact schema

Add first-class conformances, inheritance, overrides, member origin, stable cross-package references, `PRESENTATION` v2, and source-free reconstruction.

Gate: Source and artifact API views are semantically equivalent; every relationship endpoint validates.

Slice 4 — API bundle v2 and semantic renderer

Upgrade the JSON projection and Zod schema together. Implement structured Telos signature rendering, type links, detailed member cards, hierarchy views, and Telos code highlighting.

Gate: Every declared type reference links correctly; copied signatures reproduce valid source-like text.

Slice 5 — Universe and multi-package site integration

Package the Universe documentation with the toolchain, include it by default, implement collection-wide link resolution, package/version navigation, and stable route generation.

Gate: An ordinary package can navigate to Universe types and back without rebuilding Universe source.

Slice 6 — Completeness, performance, regression validation

Finalize search, coverage, inherited documentation, accessibility, source-free compatibility, deterministic output and incremental invalidation. Run focused integration gates and bounded performance measurements.

Gate: Full correctness matrix passes, with no silent omissions, unresolved internal links or unnecessary semantic recompilation.

### 14.1 Parallelization

Slices 1 and 2 can largely proceed independently after agreeing on the stable identity and built-in project authority contracts.

The frontend team can work on schema-v2 fixtures and component rendering while Slice 2 builds the compiler producer. However, the bundle schema must be frozen before the frontend and exporter develop divergent interpretations.

Slice 3 should precede the final source-free and multi-package integration.

I would not spend an advanced implementation agent's main effort on visual CSS polish before the API surface is complete. The serialization, stable identity, conformance, and type-projection work carries the highest architectural risk.

## 15. Concrete repository changes

Proposed file organization, retaining existing modules where possible:

```
phalcom-semantic/
└── src/
    ├── documentation/             # Existing authored docs
    └── api_surface/               # New semantic API projection
        ├── mod.rs
        ├── inventory.rs
        ├── signatures.rs
        ├── type_expr.rs
        ├── ownership.rs
        └── relationships.rs

phalcom-compiler-artifact/
└── src/
    └── presentation/
        ├── mod.rs
        ├── v1.rs                  # Existing compatibility
        ├── v2.rs
        └── validation.rs

phalcom-core/
└── src/modules/
    ├── package_documentation.rs
    └── api_documentation.rs       # Composition/projection

telos-doc-site/
└── src/
    ├── bundle.rs                 # Version-aware projection
    ├── bundle_v2.rs
    ├── links.rs
    ├── search.rs
    └── relationships.rs

apps/telos-docs/
└── src/
    ├── schema/
    │   ├── api-docs.ts
    │   └── api-docs-v2.ts
    ├── components/
    │   └── api/
    │       ├── signature.tsx
    │       ├── type-link.tsx
    │       ├── member-card.tsx
    │       ├── hierarchy.tsx
    │       ├── conformances.tsx
    │       └── type-parameters.tsx
    ├── features/
    │   ├── navigation/
    │   ├── search/
    │   └── api-relations/
    └── lib/
        ├── api-index.ts
        └── symbol-routing.ts

phalcom-modules/
└── src/
    └── manifest.rs               # Trusted built-in authority

archon/
└── src/
    ├── build.rs
    ├── cli.rs
    └── toolchain.rs
```

This is a proposed organizational map, not a claim that the listed new files already exist. A directory split should only be performed where it improves module boundaries; avoiding unnecessary file churn is preferable.

### 15.1 Archon command contract

Retain the existing command family:

```
archon doc
archon doc build
archon doc serve
archon doc clean
```

Retain:

```
archon doc --dependencies
archon doc --open
archon doc serve --port 4000
archon doc serve --no-watch
```

Recommended additions:

```
# Include private/internal declarations.
archon doc build --private

# Strict validation of API links and serialization.
archon doc build --strict

# Generate JSON data without website assets.
archon doc build --format json

# Explicitly include all dependency packages.
archon doc build --dependencies

# Later: compare two API documentation surfaces.
archon doc diff --against <version>
```

These are proposed additions; the existing inspected CLI does not implement all of them.

The default output directory should remain:

```
<package>/.telos/doc/
├── bundles/
└── site/
```

`archon doc clean` should remove documentation outputs only. It must not remove the compiler's incremental semantic caches.

### 15.2 Incremental rebuild behavior

Different changes should invalidate different products.

| Change                                    | Recompute                                            |
| ----------------------------------------- | ---------------------------------------------------- |
| Documentation prose only                  | Documentation record + affected Markdown/site routes |
| Parameter type                            | Affected semantic API signature and references       |
| Generic bound                             | Signature + relevant relation edges                  |
| Class superclass                          | Inheritance edges + inverse hierarchy views          |
| Trait conformance                         | Conformance + method witness/index views             |
| Module export                             | Public API inventory and navigation                  |
| Source file order without semantic change | No semantic API change                               |
| CSS/theme                                 | Frontend assets only                                 |
| Universe artifact revision                | Universe API cache and affected collection links     |
| React application build                   | Renderer assets, not package compiler semantics      |

Do not recompute the entire declaration inventory merely because a documentation comment changes.

Use separate fingerprints for semantic API content and authored documentation. This fits Telos's broader incremental-compilation direction while preventing documentation edits from contaminating executable artifact fingerprints.

## 16. Testing and verification requirements

The new testing strategy needs to distinguish isolated projection correctness from end-to-end compiler correctness.

### 16.1 Fast unit and component gates

These should be the primary development loop.

| Test group           | Assertions                                                          |
| -------------------- | ------------------------------------------------------------------- |
| Inventory            | Complete enumeration, visibility, kinds, deduplication              |
| Signatures           | Parameters, returns, generic bounds, higher-kinded types            |
| References           | Stable identity, local/external targets, ambiguous target rejection |
| Relationships        | Inheritance, overrides, conformances, deterministic inverse index   |
| Bundle serialization | Schema validation, deterministic ordering, roundtrip                |
| Frontend             | Token styling, semantic links, responsive wrapping, copy behavior   |
| Manifest authority   | Genuine built-in accepted, spoofed roots rejected                   |
| Source-free decoding | Bounded decode and validation of v1/v2 fixtures                     |

Keep these tests small and synthetic. There is no reason a signature-rendering regression should require rebuilding the whole Universe.

### 16.2 Critical acceptance fixture

The representative source fixture should include an undocumented class, a documented trait, generic and higher-kinded bounds, a class-side method, an inheritance edge, a conformance, and a member with an overload-sensitive selector.

A useful core fixture starts with:

```
trait Functor<F: Type -> Type> {
    @class map<A, B>(
        _ value: F<A>,
        _ transform: (A) -> B
    ) -> F<B>
}

/// An applicative effect abstraction.
trait Applicative<F: Type -> Type>
    where Self |= Functor<F>
{
    @class pure<A>(_ value: A) -> F<A>
}
```

These declarations should appear with complete signatures even when a particular method has no Telosdoc comment.

The test must then verify that the `Functor` reference in the `Applicative` constraint navigates to the correct trait identity, while the local `F` is recognized as the higher-kinded parameter.

Add separate fixtures using the repository's real class inheritance and conformance syntax rather than introducing test-only language features.

### 16.3 Source-free parity gate

For a fixed source fixture:

```
Compile source
     │
     ├── Project API documentation
     │
     └── Publish .telosc
              │
              └── Remove source from loading path
                       │
                       └── Load API documentation
```

Compare normalized semantic content, not raw timestamps or machine-local paths.

Require equivalence for:

- Symbol identities and declaration kinds.
- Public visibility and module ownership.
- Full signatures.
- Type references and generic constraints.
- Inheritance and conformance edges.
- Documentation content and example metadata.
- Internal navigation targets.

When source-only metadata is legitimately omitted from a portable artifact, define that exception explicitly. Do not broadly exempt signatures or relationships from parity.

### 16.4 Universe vertical integration gate

The final required behavior is:

```
cd packages/universe
archon doc build
archon doc serve
```

And for an ordinary package:

```
cd packages/example
archon doc build
archon doc serve
```

Required outcomes:

1. Both commands can load their manifests correctly.
2. The Universe documentation exists and includes undocumented eligible API declarations.
3. Trait and class signatures retain generic type information.
4. Inheritance and conformance navigation works.
5. The ordinary package site includes Universe documentation by default.
6. Links to Universe types resolve to the correct matching toolchain Universe.
7. The commands do not trigger an unnecessary Universe source rebuild.

### 16.5 Release gates

I would require these conditions before treating Telosdoc 2.0 as complete:

| Gate                   | Required outcome                                  |
| ---------------------- | ------------------------------------------------- |
| API inventory          | Zero omitted eligible declarations                |
| Signature fidelity     | Zero dropped supported type/constraint constructs |
| Relationship integrity | All internal endpoints validated                  |
| Internal links         | 100% resolvable in emitted collection             |
| Artifact parity        | Equal normalized API projections                  |
| Determinism            | Identical output for equivalent input             |
| Manifest security      | Reserved roots cannot be spoofed                  |
| Frontend accessibility | Keyboard navigation and link focus functional     |
| Bundle safety          | Invalid/unbounded payloads rejected               |
| Incrementality         | Doc-only edits avoid semantic recomputation       |
| Site distribution      | Works with packaged toolchain assets              |
| Universe integration   | Default cross-package type navigation succeeds    |

For performance, establish measured baselines for cold generation, warm generation, documentation-only edits, site asset size, and memory usage. Avoid inventing numerical targets before obtaining representative measurements from the current compiler and Universe artifact.

## 17. Specification documentation to update

Existing specifications should not be replaced wholesale. Their architectural commitments—compiler-owned documentation authority, portable stable identities, lazy artifact presentation, and source-free support—remain valuable.

Extend the following documentation families:

```
docs/specs/telosdoc/
├── README.md
├── api-surface.md                 # New
├── signature-presentation.md     # New
├── declaration-relationships.md  # New
├── documentation-visibility.md   # New
├── cross-package-links.md        # New
└── compatibility-and-migration.md

docs/implementation-spec/telosdoc/
├── architecture.md               # Extend
├── api-surface-projection.md      # New
├── semantic-signature-model.md   # New
├── relationship-index.md          # New
├── presentation-artifact.md       # Extend
├── bundle-schema-v2.md           # New
├── documentation-site.md         # New
├── universe-integration.md       # New
├── incremental-compilation.md    # New
└── validation-and-testing.md     # New
```

The built-in Universe manifest repair also belongs in the toolchain and project-manifest specifications, not solely Telosdoc documentation.

The specs should distinguish normative language behavior from implementation data structures. For example, type references in generated signatures must resolve canonically is a normative requirement, while the exact `ApiTypeExpr` Rust enum and JSON serialization format are implementation decisions.

## 18. Final architectural decision

The existing `telos-doc-site` implementation should be upgraded rather than discarded. It already has useful infrastructure: portable documentation owners, bounded artifact decoding, semantic documentation links, deterministic site generation tests, Archon command orchestration, and a React frontend schema.

However, polishing that implementation without extending the data model would produce an attractive website that is still incomplete and often semantically misleading.

The recommended architectural direction is:

Compiler semantic API surface → portable API presentation → structured documentation bundle → rich React documentation explorer.

The four highest-impact decisions are:

1. Make the compiler's API inventory authoritative. Every eligible declaration exists regardless of its documentation status.
2. Export complete semantic signatures and relationships. No name-only substitute is acceptable for types, bounds, inheritance, or conformances.
3. Treat Universe as a privileged, toolchain-owned API package. Fix its reserved-root manifest handling and include its documentation by default without recompiling its source.
4. Make the React website a pure, rich presentation consumer. Use semantic tokens and stable references for signatures, and conventional syntax highlighting for source examples.

I would execute the Universe authority repair and the API inventory/signature architecture first. Those establish the correctness foundation. Conformance and relationship export follow naturally, and only then should the final ScalaDoc-style site be integrated against real, complete compiler data.

This gives Telosdoc the right long-term position: not merely a documentation website generator, but a portable, searchable, source-free representation of the complete public Telos API.