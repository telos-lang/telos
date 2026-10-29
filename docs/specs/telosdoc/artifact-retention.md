# Telosdoc Artifact Retention

**Status:** Proposed normative specification

This document defines how Telosdoc documentation is retained, filtered, stripped, and consumed from compiled `.telosc` artifacts.

The central rule is:

> **Documentation retention is a presentation/distribution policy. It is not executable or semantic authority.**

---

## 1. Existing `.telosc` presentation capability

Portable Telosdoc documentation MUST use the existing `.telosc` `PRESENTATION` capability/section.

A Telosdoc implementation MUST NOT invent a second top-level documentation section when the existing presentation section is available for this purpose.

The exact wire schema is an implementation specification.

Normatively:

```text
PRESENTATION present
    → artifact carries presentation/documentation data

PRESENTATION absent
    → artifact does not carry retained Telosdoc presentation
```

---

## 2. Retention levels

Telosdoc defines the following normative retention policy:

```text
None
Public
All
```

A toolchain MAY expose these through command-line flags, manifests, publication profiles, or API settings.

The exact configuration spelling is implementation-defined.

---

## 3. `None`

`None` means:

- no Telosdoc presentation records are retained in the artifact;
- the artifact MUST remain executable/semantically usable to the same extent as an otherwise equivalent artifact with documentation retained;
- consumers MUST NOT require presentation decoding for compiler-only use;
- documentation tooling may report documentation as stripped or unavailable.

Stripping documentation MUST NOT alter:

- bytecode/executable behavior;
- types;
- contracts;
- dispatch;
- visibility;
- conformance;
- semantic/query authority.

---

## 4. `Public`

`Public` retains documentation for the package's publishable public API.

Public documentation filtering MUST NOT be defined as:

```text
visibility == Public
```

alone.

The publication decision MUST account for:

```text
package/module export reachability
+
declaration/member visibility
+
artifact/package ownership
```

A public declaration inside a non-exported or otherwise unreachable module is not automatically part of the artifact's public documentation surface.

`Public` retention MUST NOT unintentionally publish private source comments by default.

---

## 5. `All`

`All` retains all eligible package-owned Telosdoc documentation representable by the artifact's documentation model.

This mode is suitable for development artifacts, internal tooling, or environments where private documentation retention is intentional.

`All` MUST still respect artifact ownership.

It MUST NOT copy dependency-owned documentation into the current package as if it were locally owned.

---

## 6. Package ownership

An artifact may retain documentation only for owners belonging to the artifact/package projection being published.

Dependency documentation MUST remain dependency-owned.

If locally owned documentation contains a semantic link to a dependency declaration, the artifact may retain that cross-reference, but MUST NOT duplicate the dependency's documentation record as a local record.

Conceptually:

```text
package A docs
    owner: A.Foo
    link: B.Bar
```

is valid.

This does not imply:

```text
package A PRESENTATION
    owns documentation record for B.Bar
```

---

## 7. Source-free documentation guarantee

When documentation is retained, a conforming artifact consumer MUST be able to obtain that retained documentation without access to the original source files.

The intended acceptance property is:

```text
compile package source with Telosdoc
        ↓
emit package.telosc with PRESENTATION
        ↓
original package source becomes unavailable
        ↓
fresh process loads artifact
        ↓
canonical declaration is resolved
        ↓
retained documentation is available
```

A source-free consumer MUST NOT need to re-scan the original `.telos` source to reconstruct documentation that was retained in the artifact.

---

## 8. Source-free dependency documentation

An editor or documentation tool operating on:

```text
workspace source
+
precompiled dependency artifacts
```

MUST be able to present retained dependency documentation from those artifacts without dependency source.

Source documentation and artifact documentation should therefore be observationally compatible from the consumer's perspective.

The implementation may preserve provenance, but a consumer should not need separate documentation query semantics for source versus artifact origin.

---

## 9. Optional presentation decoding

Compiler-only artifact use MUST NOT be required to decode presentation data.

A consumer that does not request documentation MAY ignore the `PRESENTATION` section.

A consumer that requests documentation MAY decode it.

This is a normative performance and architecture property:

> **The presence of retained documentation in an artifact must not force ordinary compiler/runtime-minimal workflows to pay documentation parsing/decoding cost.**

---

## 10. Documentation availability

Tooling SHOULD distinguish at least these conceptual states:

```text
Available
Undocumented
Stripped
Inaccessible
```

Their meanings are:

| State | Meaning |
|---|---|
| `Available` | A documentation record is available |
| `Undocumented` | Documentation was available in principle, but this owner has no record |
| `Stripped` | Artifact/distribution policy omitted documentation |
| `Inaccessible` | Documentation exists or may exist but is not available to this consumer |

User-facing APIs MAY collapse these distinctions where appropriate, but tooling SHOULD preserve them when useful.

---

## 11. Public/private leakage

`Public` retention MUST filter records before serialization.

A conforming publisher MUST NOT rely on a consumer to hide private documentation after it has already been embedded in a public artifact.

The publication boundary itself is responsible for excluding non-publishable documentation.

This rule exists to prevent private/internal source comments from becoming durable public artifact content.

---

## 12. Semantic links and external projects

Retained Telosdoc may contain semantic links to declarations outside the current package.

Such links are presentation references.

A portable artifact MUST retain enough stable identity to reconstruct valid documentation navigation to admitted external projects.

This MUST NOT turn a Telosdoc link into an executable import or semantic dependency edge.

If artifact identity closure must account for the external stable project identity used by a retained presentation link, that is a presentation portability requirement.

---

## 13. Digest behavior

A documentation-only edit MUST NOT change semantic fingerprints merely because Telosdoc became semantic input.

In particular, when no semantic Telos syntax changes, a documentation-only edit SHOULD preserve semantic products such as:

```text
declaration semantic structure
semantic-world digest
query-image digest
executable semantic fingerprint
```

subject to the repository's actual semantic fingerprint contract.

When documentation is retained, the edit SHOULD change presentation/content products such as:

```text
PRESENTATION digest
whole artifact/content digest
source digest
```

A package/artifact identity that includes source/content digests MAY also change under the current package identity ABI.

The invariant is not “documentation edits never change artifact identity.”

The invariant is:

> **Documentation edits do not change semantic/query identity by becoming semantic input.**

---

## 14. Capability consistency

An artifact declaring presentation capability MUST carry the corresponding presentation section required by its artifact format.

An artifact without presentation capability MUST NOT require presentation decoding.

Capability/section disagreement is invalid artifact structure.

Exact validation behavior belongs to the `.telosc` implementation specification.

---

## 15. Stripping invariant

Given two otherwise equivalent executable artifacts:

```text
artifact A: documentation retained
artifact B: documentation stripped
```

their executable behavior MUST be equivalent.

The VM/runtime MUST NOT depend on Telosdoc `PRESENTATION` data for ordinary execution semantics.

This invariant applies even if runtime documentation reflection is introduced later.

Runtime reflection must remain optional and must not make stripped documentation necessary for ordinary program execution.

---

## 16. Native documentation

Native implementation documentation may be projected into the same presentation model when used as fallback/supplementary documentation.

Its retention MUST follow the same artifact publication policy.

Native documentation MUST NOT bypass public/private filtering or artifact ownership rules.

---

## 17. Deferred areas

This specification does not require:

- runtime `Documentation` objects;
- executable doctests;
- inherited documentation expansion;
- a summary-only retention mode.

A future retention mode such as:

```text
Summary
```

MAY be added without weakening `None`, `Public`, or `All`.

---

## 18. Non-goals

Artifact retention does not make Telosdoc:

- semantic authority;
- query-image authority;
- runtime-required metadata;
- executable code;
- a replacement for source maps.

Presentation-local offsets and stable semantic targets belong in presentation data.

Machine-local source paths do not become portable semantic identity.
