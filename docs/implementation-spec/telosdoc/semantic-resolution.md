# Telosdoc Semantic Resolution

**Status:** Proposed implementation contract

This document defines the semantic-resolution phase that converts parsed Telosdoc syntax into canonical documentation presentation.

The syntax parser must remain independent of semantic IDs.

---

## 1. Input/output boundary

Input:

```rust
DocDocumentSyntax
DocumentationOwnerId
owner source scope/context
SourceScopeIndex
semantic tables/resolvers
```

Output:

```rust
DocumentationRecord
Vec<TelosDocDiagnostic>
```

The resolver validates documentation against existing semantic facts.

It does not create semantic facts.

---

## 2. Owner attachment

The lexical/attachment pass determines the source declaration region.

The semantic attachment pass maps that region to an exact canonical owner using `SourceScopeIndex` and other canonical source tables.

Never map by:

```text
declaration name
selector base name
first matching declaration
display string
```

If no exact documentable owner exists, emit a Telosdoc diagnostic or defer support.

---

## 3. `@param`

Current `CallableSourceInfo` provides:

```rust
parameter_sites: BTreeMap<CallableParameterId, SourceSiteId>
```

Use the callable's canonical parameter identities and source bindings to resolve authored names.

Recommended resolved shape:

```rust
pub struct ResolvedParameterDocumentation {
    pub parameter: CallableParameterId,
    pub authored_name: Box<str>,
    pub description: Box<str>,
}
```

The authored name remains presentation/source information.

The canonical parameter identity is `CallableParameterId`.

Diagnostics:

```text
telosdoc.unknown_parameter
telosdoc.duplicate_param
```

A stale `@param` must not synthesize a parameter.

---

## 4. `@typeparam`

Resolve against the documented declaration/callable's canonical generic parameter table.

Recommended resolved record:

```rust
pub struct ResolvedTypeParameterDocumentation {
    pub parameter: TypeParameterId, // or live equivalent
    pub authored_name: Box<str>,
    pub description: Box<str>,
}
```

Use the repository's actual canonical type-parameter identity.

Diagnostics:

```text
telosdoc.unknown_typeparam
telosdoc.duplicate_typeparam
```

`@typeparam` is mandatory v1 support.

---

## 5. `@returns`

`@returns` is valid only on owners with callable result semantics.

Resolution records presentation text only.

It must not duplicate or replace the semantic return type.

Conceptually:

```rust
pub struct ResolvedReturnsDocumentation {
    pub description: Box<str>,
}
```

The renderer later combines:

```text
semantic signature
+
documentation meaning
```

Diagnostics should cover invalid owner/context and duplicates.

---

## 6. `@raises`

Two cases:

### Machine-readable raises/effect authority exists

Resolve the target semantically and cross-check against the semantic contract.

A mismatch may produce:

```text
telosdoc.raises_not_declared
```

The documentation does not modify the contract.

### No machine-readable raises authority exists

Still resolve the named target if possible.

Store the description as advisory presentation.

Do not invent an executable effect.

---

## 7. Semantic link syntax

The parser provides unresolved reference syntax such as:

```rust
pub enum DocReferenceSyntax {
    LexicalDeclaration { path: Box<str> },

    Member {
        owner: Option<Box<str>>,
        side: DocMemberSide,
        selector: Box<str>,
    },

    ExternalUrl {
        label: Box<str>,
        url: Box<str>,
    },
}
```

The semantic layer converts semantic references into canonical targets.

---

## 8. Name resolution

Reuse compiler-owned source/member resolution.

`SourceScopeIndex` already owns source-order lexical name resolution.

Conceptual path:

```text
DocReferenceSyntax
    ↓
owner's SourceScopeId / source offset
    ↓
SourceScopeIndex::resolve_name(...)
    ↓
SemanticTargetId / module
    ↓
exact member resolver if needed
    ↓
DocumentationOwnerId-compatible target
```

Do not build a documentation-specific global symbol table.

---

## 9. Member resolution

References such as:

```text
Object#foo(_)
Object::foo(_)
#at(_)
::new(_)
```

must preserve:

```text
owner
member side
full selector identity
arity/keyword structure
```

Do not resolve by base selector name alone.

Ambiguity produces:

```text
telosdoc.ambiguous_reference
```

not arbitrary selection.

---

## 10. Reference targets

Resolved references should distinguish:

```rust
pub enum ResolvedDocReferenceTarget {
    Semantic(DocumentationOwnerId),
    ExternalUrl(Box<str>),
}
```

If some legitimate semantic targets are not documentation owners, introduce an explicit restricted presentation target type rather than falling back to strings.

Portable encoding later maps semantic targets to stable artifact references.

---

## 11. Source context requirement

Source-authored semantic references are resolved using the documented owner's lexical/module context.

Artifact records do not rerun source lexical resolution.

Artifact `PRESENTATION` must already contain stable resolved targets where resolution succeeded at publication.

---

## 12. Diagnostics

Semantic resolution should produce dedicated Telosdoc diagnostics.

At minimum:

```text
unknown_parameter
duplicate_param
unknown_typeparam
duplicate_typeparam
invalid_returns
unresolved_reference
ambiguous_reference
raises_not_declared
```

Syntax diagnostics remain owned by the Telosdoc parser.

The two diagnostic streams may be merged into one documentation diagnostic collection before publication.

---

## 13. Partial success

One invalid directive/reference should not require discarding the entire document.

Prefer:

```text
retain valid summary/body
retain valid resolved directives
retain authored invalid syntax where useful
publish diagnostics
```

The exact recovery representation may vary.

Never turn recovery into guessed semantic identity.

---

## 14. Native docs

If native documentation supports directives/semantic links, feed it through the same syntax parser and semantic resolver where a corresponding Telos semantic owner exists.

Do not implement a second native-only directive resolver.

Native source locations may have different provenance, but semantic target resolution should converge.

---

## 15. Legacy module metadata

During migration:

```text
//! Telosdoc
    ↓ primary
legacy @!documentation(...)
    ↓ fallback
```

Legacy metadata can produce a `DocumentationOrigin::LegacyModuleMetadata` record when no canonical Telosdoc module record exists.

If both exist, retain Telosdoc as primary and optionally emit a shadowing diagnostic.

---

## 16. Fast tests

Focused tests should cover:

```text
valid @param resolution
stale @param
duplicate @param
valid @typeparam
unknown @typeparam
valid @returns
invalid @returns context
resolvable declaration link
unresolved link
ambiguous link
instance/class-side distinction
selector overload distinction
raises cross-check
```

Use small semantic fixtures rather than workspace-scale builds.
