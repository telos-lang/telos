# Decisions

## D001 - Package identity
Use `packages/telos-semantic`, package name `telos-semantic`, namespace `telos_semantic`.

## D002 - No Rust transliteration
The Rust crate is authority/reference, not a file layout to port. Extract semantic boundaries in dependency order.

## D003 - Separate syntax and semantic ownership
`telos-parser` syntax is immutable input. Semantic identities and products are separate and retain provenance.

## D004 - Strong identity domains
Package, module, declaration, scope, callable, semantic type, row, type parameter and inference variable IDs remain nominally distinct.

## D005 - Canonical types are store-owned
Closed semantic types receive canonical `SemanticTypeId` values. Recursive shapes refer through IDs. Normalize at formation boundaries.

## D006 - Inference terms are solver-local
Inference variables and symbolic terms are never canonical semantic types. Preserve the invariant `InferVarId != TypeId`.

## D007 - Relations are not Boolean
Relation queries distinguish proven, refuted and blocked. Budget exhaustion, cancellation, unsupported forms and missing authority are not refutations.

## D008 - Query-oriented from the beginning
Major semantic products have explicit keys and dependency boundaries before memoization is implemented.

## D009 - Diagnostics are products
Malformed user source is normal analyzer input. Expected semantic failures become diagnostics/results, not exceptions.

## D010 - Differential testing is support-aware
Compare only shared supported semantics. Record equal, unsupported, blocked and disagreement separately.

## D011 - No premature native acceleration
Begin in Telos. Native acceleration is permitted only for measured hot mechanisms while source contracts remain authoritative.

## D012 - Stage source in this plan through C0
Promote to `packages/telos-semantic` only after the source skeleton and first implementation slice are accepted together.


## D013 — Parsed modules are the semantic source boundary

C1 consumes `telos_parser.ParseOutput<List<ItemId>>` through `ModuleInput`. Semantic analysis does not reparse source and does not copy the parser AST into a second syntax tree.

## D014 — Module paths follow compiler identity semantics

Semantic module paths are project-relative component lists. The root path is empty. A relative import with N dots ascends N-1 levels; ordinary modules resolve from their parent while package modules resolve from themselves.

## D015 — Declaration provenance retains declaration and wrapper anchors

Attributed declarations keep both the exact inner declaration `ItemId` and the outer source item carrying attributes. Later semantic passes must not have to peel syntax wrappers again to recover declaration structure.

## D016 — Module surfaces are a monotone fixpoint

Direct declaration exports seed module surfaces. Local imports, explicit exports, reexports and exposed child modules propagate through a bounded monotone fixpoint. Lexical scope and published module surface remain distinct products.

## D017 — Scope bindings may target declarations or modules

`SymbolTarget` is `Declaration | Module`. Whole-module imports are not modeled as synthetic declarations.

## D018 — Lexical visibility and declaration metadata are separate authorities

Name resolution occurs in a module-local scope. Once a binding resolves to a `DeclarationId`, declaration metadata is looked up in the package/workspace-wide declaration table. This permits imported names without duplicating declaration heads.

## D019 — Semantic identity allocation is workspace-generation owned

Standalone package indexing may use a fresh allocator, but `SemanticWorkspace.indexAll` shares one `SemanticIdAllocator` across package indexes so semantic IDs cannot collide within a generation.

## D020 — Type and row canonicalization use structural keys

`TypeStore` and canonical row storage use allocation-independent structural keys. Commutative type members and record fields are canonicalized independently of allocation/source order.

## D021 — Structural canonicalization precedes relation-aware normalization

C2 handles representation-safe laws such as flattening, idempotence, deterministic order and `Any`/`Never` identities. Subtype-redundant union/intersection absorption belongs to the relation-aware C3 layer.

## D022 — Missing core authority blocks rather than fabricates identities

The self-hosted package does not create special declaration IDs from names such as `Int`, `String`, `List`, `Option`, `Unit` or `FieldKey`. Operations requiring those canonical declarations stay blocked until dependency/core authority supplies them.


## D023 — Binding provenance defines visibility precedence

Every scope binding records whether it is declared, imported or prelude-provided. Resolution precedence is declared binding > explicit local/external import > prelude fallback. Equal canonical targets at one tier deduplicate; distinct targets are ambiguous.

## D024 — External imports remain workspace overlays

Package-local scopes and module surfaces remain independently reusable. Dependency-package imports are stored as workspace overlays rather than mutating package-local semantic products.

## D025 — Prelude policy is adapter-fed and source-resolved

The pure-Telos semantic package does not own native prelude policy. The compiler/package adapter supplies canonical Universe source locators and visible names; telos-semantic resolves those locators to actual indexed DeclarationId values.

## D026 — Core roles annotate real declarations

Any, Never, Dynamic, TypeClassifier, Unit and other core roles are capability metadata over canonical Universe declarations. A role never creates a second semantic identity.

## D027 — Special-type classification follows name resolution

Any/Never/Dynamic become special TypeStore nodes only after visible-name resolution yields the declaration assigned to the corresponding core role. Spelling alone is insufficient.

## D028 — ModuleId is workspace-generation unique

Because SymbolTarget::Module carries ModuleId without a package wrapper, ModuleId values must be globally unique within one workspace generation. Workspace indexing validates this until a stronger stable/composite module identity model is chosen.

## D029 — Workspace type elaboration is query-shaped

Canonical type elaboration is orchestrated from immutable WorkspaceIndex + WorkspaceAuthority products. Missing package/module products block with MissingAuthority rather than causing synthetic fallback or invariant crashes.

## D030 — Dense semantic IDs are not persistence keys

Dense PackageId/ModuleId/DeclarationId values are efficient generation-local identities. C6 persistent/incremental fingerprints must use stable source-derived keys rather than raw dense IDs.


## D031 — Semantic substitution is one shared canonical traversal

Alias specialization, generic superclass instantiation and later inference consume one bounded substitution mechanism over canonical semantic types. Parser syntax is never rewritten per specialization.

## D032 — Alias source identity is separate from alias templates

Type-alias indexing publishes source-backed definitions without expansion. A bounded monotone template query elaborates acyclic bodies into canonical semantic types; recursive components remain Blocked.

## D033 — Unit is the structural empty tuple

Source `Unit` is an alias policy over `Tuple<>`; empty tuple syntax forms the structural empty tuple directly. No nominal Unit semantic node is created.

## D034 — Owned members are semantic declarations, not module bindings

Trait/class/implementation members receive real DeclarationId values and owner links in child scopes. They are not flattened into module scope, and same-name members are not diagnosed as duplicate module declarations.

## D035 — Callable signature formation is shared

Module functions and behavior members use one callable-signature former for parameter labels, rest modes, annotation elaboration, result formation and source diagnostics.

## D036 — Constraint source formation does not imply proof

Declaration `where` clauses are retained as owner/source-backed obligation products when callable signatures are formed. Conformance/subtype proof is a separate semantic authority.

## D037 — Corpus stress is layered

The first `packages/telos-parser` stress gate is whole-package indexing, followed by declaration-signature formation. Body checking and proof completion are later gates; they must not block C1/C2 corpus evidence.
