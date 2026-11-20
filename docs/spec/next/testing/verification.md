# Verification record

Status: **informative verification record for the candidate Telos NEXT testing specification**, revised 2026-11-20.

## 1. Audited repository revision

The package was re-audited against:

```text
repository: telos-lang/telos
branch:     next
commit:     81cb1be47021d3bda9ced95a9b4d7fa596e92560
```

## 2. Live sources checked

The review included:

```text
docs/specs/associated-types.md
docs/specs/iterator.md
docs/spec/next/attributes/README.md
docs/spec/next/attributes/model.md
docs/spec/next/attributes/developer-api.md
docs/spec/next/attributes/case-metadata-registration.md
docs/spec/lang/dispatch/interception.md
docs/spec/lang/dispatch/proxies.md
docs/spec/lang/dispatch/callable-reflection.md

packages/testkit/src/.telos
packages/testkit/src/suite.telos
packages/testkit/src/harness.telos

packages/hypothesis/README.md
packages/hypothesis/docs/public-api.md
packages/hypothesis/src/choices/span.telos
packages/hypothesis/src/choices/example.telos
packages/hypothesis/src/core/statistics.telos
packages/hypothesis/src/core/failure.telos
packages/hypothesis/src/core/status.telos
packages/hypothesis/src/property/specification.telos
packages/hypothesis/src/property/search.telos
packages/hypothesis/src/engine/complexity.telos
packages/hypothesis/src/engine/shrink-pass.telos

archon/src/cli.rs
archon/src/harness.rs
```

## 3. Corrections made in this revision

The second audit corrected several problems from the earlier draft:

1. **Associated-type syntax.** `Arbitrary` now uses Telos's real
   `type Strategy` declaration/binding model and a trait `where` constraint,
   rather than the earlier invented associated-type spelling.
2. **Pack/value level.** Runtime collections use `List<T>` rather than
   `PositionalPack<T>`, because Telos pack classifiers describe static pack
   values rather than ordinary runtime collections.
3. **Catalog authority.** Public `TestDescriptor` values are separated from a
   private artifact `TestEntry` execution table, preventing reflection/catalog
   enumeration from becoming invocation authority.
4. **Compile-fail categorization.** Compile/source tests are discovered before
   compilation and are not incorrectly modeled as entries in an artifact that
   cannot exist when compilation is expected to fail.
5. **Policy ergonomics.** Bare `@test`/`@property` are primary registration
   markers; optional test settings are separate typed contributions.
6. **Current Archon behavior.** The specification explicitly records that
   current filtering occurs during report aggregation after execution and
   treats pre-run filtering as implementation work.
7. **Hypothesis accounting.** Target semantics distinguish attempted, valid,
   and discarded examples instead of overloading the current
   `generatedExamples` counter.
8. **Explicit examples.** Explicit user regression examples are specified as
   fixed cases and are not silently mutated by shrink search.
9. **Span model.** Structural span invariants are now defined in terms of the
   current `Span(start,end,depth)` scaffold and a compatible extension path.
10. **Current-versus-proposed boundary.** Developer API documents identify
    source that is current syntax versus candidate library/compiler API.

## 4. Generated-package checks

The ZIP generator verifies:

- exact top-level `testing/` root;
- nested `testing/hypothesis/`;
- every Markdown file has a status header;
- non-empty documents;
- balanced fenced code blocks;
- all packaged Markdown links resolve;
- normative invariant IDs are unique;
- no obsolete invented associated-type declaration spelling remains;
- no static pack classifier is used as an ordinary runtime test/tag collection;
- no examples use labeled outer attribute argument syntax;
- all required core/Hypothesis documents are present;
- ZIP CRC integrity;
- SHA-256 manifest entries for every Markdown file.

See `MANIFEST.json` for the machine-readable verification summary.
