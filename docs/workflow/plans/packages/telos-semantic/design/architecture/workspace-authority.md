# Workspace authority architecture

## Purpose

telos-semantic must resolve dependency packages, implicit prelude names and special language types without manufacturing semantic identities from strings. Workspace authority is the boundary between external package/compiler policy and pure semantic analysis.

Authoritative flow:

    package/compiler adapter policy
      -> WorkspacePackageInput
      -> deterministic workspace indexing
      -> actual DeclarationId / ModuleId products
      -> WorkspaceAuthorityInput source locators
      -> WorkspaceAuthority
      -> visible-name resolution
      -> type elaboration / relations / later checking

A spelling such as Int or Any may be used by an adapter as a source locator or visible name. It is never sufficient to construct semantic identity.

## Package and import-root authority

WorkspacePackageInput records parsed source, canonical namespace, package kind, and dependency alias -> resolved PackageId. Absolute roots follow the compiler project model: universe resolves to the distinguished Universe package; the current namespace resolves to self; dependency aliases resolve to resolved package identity; unknown roots diagnose.

All packages in one workspace generation share semantic ID allocation. ModuleId is also required to be unique across that generation because module-valued SymbolTarget carries only ModuleId.

## Local products versus workspace overlays

Package-local module linking produces immutable local scope/surface products. External dependency imports are stored as ExternalModuleBindings overlays rather than mutating those products. C6 can therefore fingerprint local and workspace-dependent products independently.

## Binding provenance and precedence

Every ScopeBinding records BindingOrigin: Declared, Imported, or Prelude.

Visible resolution is:

    declared lexical/module binding
      > explicit local + external imports
      > prelude fallback

Identical imported canonical targets deduplicate. Distinct targets at one tier are ambiguous. A local declaration shadows an import instead of becoming spuriously ambiguous with it.

## Prelude authority

The prelude is curated policy, not all Universe exports. The current Rust compiler derives this policy from canonical Universe source identity plus explicit prelude metadata. The pure-Telos package instead accepts PreludeBindingInput values containing visible name, namespace, canonical Universe module path, and canonical declaration name.

buildWorkspaceAuthority resolves each locator against the already indexed Universe package and stores the resulting real DeclarationId. No synthetic prelude declaration and no hidden core module is created.

## Core declaration roles

Some declarations change type formation semantics. CoreDeclarationRole currently models Any, Never, Dynamic, TypeClassifier, Unit, Symbol, String, Int and Bool. CoreDeclarationInput maps each role to a canonical Universe source locator; CoreDeclarationAuthority contains actual DeclarationId values.

The role list is capability metadata, not a second identity system.

## Special types

Canonical type elaboration resolves a source name before special-type classification:

    bare Any
      -> resolveVisible
      -> canonical Universe DeclarationId
      -> CoreDeclarationRole::Any
      -> TypeStore.any

This preserves local shadowing, makes explicit-import and prelude references converge on one identity, and prevents unrelated declarations named Any from becoming top type.

## Workspace type query

elaborateWorkspaceType is the first query-shaped orchestration boundary. It receives workspace index, workspace authority, package/module identity, type store, generic parameters and parser TypeId. It locates the module input/index, composes local/external/prelude authority, uses the workspace-wide declaration table, and returns Analysis<SemanticTypeId>. Missing products become Blocked(MissingAuthority).

## Adapter contract

The eventual compiler/package adapter must assign deterministic package/module inputs, map dependency aliases to resolved package identities, designate the single canonical Universe package, translate curated prelude policy to PreludeBindingInput, translate canonical typing metadata to CoreDeclarationInput, and never generate semantic declaration identity from a spelling.

## Incremental requirements

C6 should cache/fingerprint package-local declaration/module indices, module surfaces, dependency-root maps, external binding overlays, prelude/core authority, and type elaboration results independently. Universe shallow indexing and authority must be reusable across normal user-source edits.

## Promotion gate

Before production promotion, executable tests must prove local > import > prelude shadowing, import-target deduplication, external identity preservation, prelude/import identity convergence, identity-based Any/Never/Dynamic formation, deterministic duplicate identity diagnostics, and absence of string-derived declaration identity.