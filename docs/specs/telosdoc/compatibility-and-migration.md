# Telosdoc Compatibility and Migration

**Status:** Proposed normative specification

Telosdoc is the successor documentation architecture to the historical **Phaldoc** design and to existing ad-hoc documentation behavior in the repository.

Compatibility exists to preserve current source and runtime behavior during migration.

Compatibility MUST NOT create two permanent documentation authorities.

---

## 1. Terminology

### Telosdoc

**Telosdoc** is the normative name for the compiler-owned Telos documentation/presentation system defined by this specification family.

### Phaldoc

**Phaldoc** is the historical project/design name used by earlier documentation work and tooling.

Existing Phaldoc design documents remain useful historical input, but Telosdoc specifications supersede conflicting assumptions.

A tool SHOULD prefer the term `Telosdoc` in new user-facing documentation.

Legacy diagnostic names, source tags, or internal symbols MAY remain temporarily during migration.

---

## 2. Existing source compatibility

Telosdoc v1 MUST support existing source forms already used by Telos packages.

Required compatibility includes:

```telos
/// Declaration documentation.
```

```telos
//! Module documentation.
```

and structured directives written without an em dash:

```telos
/// @typeparam U The type produced by the transformation.
/// @param f A callback that transforms the successful value.
/// @returns A transformed result.
```

Canonical formatting MAY produce:

```telos
/// @typeparam U — The type produced by the transformation.
/// @param f — A callback that transforms the successful value.
/// @returns — A transformed result.
```

The canonical formatter MUST NOT make the em dash a parser requirement.

---

## 3. `@typeparam` is v1

`@typeparam` is not a deferred extension.

It is part of Telosdoc v1 because existing source already uses it.

A migration that recognizes only:

```text
@param
@returns
```

while rejecting `@typeparam` is non-conforming.

---

## 4. Legacy directive aliases

A compatibility parser MAY accept older forms such as:

```text
@return
@throws
@param name: description
@param name - description
```

If accepted, tools SHOULD normalize them toward canonical Telosdoc forms:

```text
@returns
@raises
@param name — description
```

Tools MAY report a compatibility diagnostic.

Legacy aliases MUST NOT become additional permanent canonical directive names.

---

## 5. Legacy `phalcom` code fences

Historical documentation may contain:

````text
```phalcom
...
```
````

A Telosdoc parser MAY accept `phalcom` as a compatibility alias for:

````text
```telos
...
```
````

New documentation SHOULD use `telos`.

A formatter MAY rewrite the legacy language tag.

This compatibility alias does not define a separate Phaldoc/Telosdoc example language.

---

## 6. `//!` versus legacy `@!documentation(...)`

Existing source may use module metadata such as:

```telos
@!documentation("Module reflection and execution boundary object.")
```

Telosdoc introduces:

```telos
//! Module reflection and execution boundary object.
```

as the canonical human-authored module documentation form.

These forms MUST NOT remain equal permanent authorities.

The migration precedence is:

```text
//! Telosdoc
    ↓ if absent
legacy @!documentation(...)
    ↓ if absent
undocumented
```

When both exist:

```telos
//! Canonical human documentation.

@!documentation("Legacy metadata documentation")
```

the `//!` Telosdoc record is the human-documentation authority.

---

## 7. Staged migration for `@!documentation(...)`

The legacy metadata MUST NOT be removed mechanically while runtime/reflection/source-census consumers still depend on it.

Migration therefore occurs in stages.

### Phase 1 — coexistence

Introduce Telosdoc while retaining existing `@!documentation(...)`.

During this phase:

- `//!` is preferred for human documentation;
- legacy metadata remains available to compatibility consumers;
- tools MAY warn when legacy module documentation is shadowed.

### Phase 2 — consumer migration

Consumers that currently read legacy module documentation MUST migrate to the Telosdoc presentation model or to an explicitly defined compatibility adapter.

The migration MUST preserve existing runtime behavior unless a separate semantic/runtime change is intentionally specified.

### Phase 3 — source codemod/removal

Only after active compatibility consumers have migrated MAY source be converted from:

```telos
@!documentation("Foo.")
```

to:

```telos
//! Foo.
```

and the obsolete metadata removed.

The exact repository sequencing is an implementation concern.

---

## 8. Module metadata remains distinct

Legacy `@!documentation(...)` is syntactically module metadata.

Telosdoc MUST NOT redefine all module metadata as documentation.

Likewise, migration MUST NOT conflate Telosdoc with a general metadata facility.

The desired boundary is:

```text
module metadata
    = machine-consumed module metadata

Telosdoc
    = compiler-owned presentation documentation
```

Where historical metadata currently exposes documentation at runtime, that behavior must be migrated deliberately rather than generalized.

---

## 9. Native documentation compatibility

Native implementation declarations may already carry Rust/native documentation.

The normative precedence for public documentation is:

```text
Telos source Telosdoc
    ↓ if absent
native implementation documentation
    ↓ if absent
undocumented
```

Source Telosdoc is the primary public API documentation authority when a corresponding Telos declaration exists.

Native documentation is fallback or supplementary presentation.

Tools MUST NOT blindly concatenate both sources into one document without an explicit presentation policy.

If native documentation is parsed as Telosdoc, it SHOULD use the same directive/reference semantics as source Telosdoc rather than a second parser.

---

## 10. Phaldoc LSP behavior

Historical LSP behavior may scan raw source text to recover documentation.

That behavior is migration compatibility, not the target Telosdoc authority model.

Once compiler-owned Telosdoc presentation is available, user-visible documentation SHOULD come from the compiler-owned documentation product for both:

- source declarations;
- artifact-backed declarations.

A tool MUST NOT preserve heuristic raw-source rescanning as a permanent second documentation authority merely because it existed under Phaldoc.

The exact cutover mechanics belong to the implementation specification.

---

## 11. Class-inner `//!`

Historical Phaldoc material may describe `//!` inside a class or other nested declaration as inner documentation.

Telosdoc v1 does not preserve that behavior.

Normative v1 meaning is:

```text
//! = module/package documentation in the module preamble
```

Nested class/trait/body `//!` use SHOULD produce a documentation diagnostic.

This is an intentional compatibility break from stale design material, not an accidental omission.

---

## 12. Block-comment rationale

Historical Phaldoc material may state that documentation block comments are excluded because the language lacked ordinary block comments.

That rationale is obsolete.

Telosdoc v1 still excludes:

```text
/** ... */
```

but for current format-design reasons:

- one canonical notation;
- deterministic source mapping;
- consistent formatting;
- simpler tooling;
- no need for another documentation grammar.

The conclusion remains; the old rationale does not.

---

## 13. Documentation and semantic attributes

Migration MUST preserve the distinction:

```text
attributes/contracts
    = machine-semantic authority

Telosdoc
    = human-facing presentation
```

Historical documentation prose or tags MUST NOT become a fallback semantic source for:

- types;
- purity/effects;
- contracts;
- invariants;
- deprecation;
- visibility;
- conformance.

If an older Phaldoc design assigned a machine-semantic role to documentation that now has an authoritative Telos construct, the Telos construct wins.

---

## 14. Diagnostics during migration

Compatibility forms MAY produce diagnostics such as:

```text
telosdoc.legacy_directive
telosdoc.legacy_module_documentation
telosdoc.legacy_module_documentation_shadowed
telosdoc.legacy_language_tag
```

Required-compatible syntax MUST remain accepted even when diagnosed.

Diagnostics SHOULD help migrate toward canonical syntax without making current repository documentation unusable.

---

## 15. Formatting migration

A Telosdoc formatter MAY canonicalize:

```text
@param x description
```

to:

```text
@param x — description
```

and:

```text
@return description
```

to:

```text
@returns — description
```

and:

````text
```phalcom
````

to:

````text
```telos
````

Formatting SHOULD preserve meaning.

A formatter MUST NOT rewrite semantic names or references by guesswork.

---

## 16. Artifact compatibility

Artifacts without a Telosdoc `PRESENTATION` section remain valid according to their artifact-version contract.

The absence of presentation means documentation may be unavailable or stripped; it does not imply an invalid executable artifact.

Artifacts with retained presentation should support source-free documentation consumers.

A future Telosdoc schema version MUST preserve the principle that portable documentation owners use canonical stable semantic identities rather than display-name identity.

---

## 17. Runtime reflection is deferred

Existing runtime/module reflection behavior involving legacy documentation metadata is a migration constraint.

It is not a requirement that core Telosdoc v1 immediately expose runtime `Documentation` objects.

Runtime reflection SHOULD later consume the same presentation architecture rather than introduce a second documentation store.

Until that consumer exists, runtime compatibility behavior may continue through the legacy bridge.

---

## 18. Supersession policy for historical documentation

Historical files under paths such as:

```text
docs/implementation/DOCS003-phaldoc/
```

SHOULD remain as implementation history.

Where their design assumptions conflict with the normative Telosdoc specifications, they SHOULD later be marked:

```text
SUPERSEDED / REVISED
```

and point to:

```text
docs/specs/telosdoc/
docs/implementation-spec/telosdoc/
```

Historical documents SHOULD NOT be rewritten to pretend they always described the final Telosdoc architecture.

---

## 19. Compatibility does not weaken the core

Compatibility MAY accept legacy syntax and preserve legacy consumers temporarily.

Compatibility MUST NOT weaken these invariants:

1. Telosdoc is presentation authority, not semantic authority.
2. Documentation ownership is canonical semantic identity.
3. `@typeparam` is supported in v1.
4. Existing whitespace directive syntax is accepted.
5. `//!` is the canonical human-authored module documentation authority.
6. Native documentation is fallback/supplementary to Telos source documentation.
7. Raw-source Phaldoc rescanning is not a permanent second authority.
8. Artifact documentation remains optional presentation.
9. Stripping documentation cannot alter executable behavior.
