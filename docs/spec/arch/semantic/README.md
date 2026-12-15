# Semantic engine architecture

This subtree documents established semantic mechanisms at a smaller granularity
than the cross-layer architecture overviews. See the [architecture index](../README.md)
for the evidence and promotion policy. Language semantics remain owned by the
language specifications.

| Mechanism | Architecture | Qualification |
|---|---|---|
| Identity and identity domains | [Semantic identity](foundations/semantic-identity.md) | Focused fresh-build tests and strict Rustdoc passed |
| Canonical type storage and interning | [Type-store interning](foundations/type-store-interning.md) | Focused fresh-build tests and strict Rustdoc passed |
| Semantic dependency observation | [Dependency observation](queries/dependency-observation.md) | Focused fresh-build tests and strict Rustdoc passed |
| Query authority and publication | [Query publication](queries/query-publication.md) | 35 focused fresh-build tests passed; strict Rustdoc passed |
| Type knowledge and evidence | [Type knowledge and evidence](foundations/type-knowledge-and-evidence.md) | 62 focused debug tests passed; strict Rustdoc passed |
| Relation outcomes and authority | [Relation outcomes](foundations/relation-outcomes.md) | 53 focused debug tests passed; strict Rustdoc passed |

Each mechanism records its source baseline, authority boundaries, implementation
owners, regression witnesses and known limitations. The
[qualification ledger](qualification.md) separates initial executable
receipts from reconciliation changes and fresh-build evidence.

The three initial mechanisms share a final 54/54 regression receipt. This
qualifies the selected scope, not the full semantic test suite or all future
artifact and provider authority mechanisms.

All six initial mechanisms are documented and focused-test-qualified.
The qualification ledger and relation specification identify the remaining
authority and enforcement investigations; these receipts are not a full-suite
certification.
