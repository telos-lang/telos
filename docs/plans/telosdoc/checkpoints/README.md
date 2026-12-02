# Checkpoints

## C0 — Content ownership and syntax ratification

- Confirm P0/P1/P2 first-wave declaration scope.
- Remove `intrinsic type Any` and make the root `primitive abstract base class Any` the sole public declaration/documentation owner for `Any`.
- Ratify `@since` as Telosdoc metadata.
- Ratify deprecation as a declaration attribute.
- Fix version grammar and legal deprecation targets.
- Confirm no `@experimental` addition.

Exit: one unambiguous documentation owner for foundational concepts and one source-of-truth model for each metadata concept.

## C1 — Language-model foundations

- Transfer P0 comments from `source/foundations` into the live Universe declarations.
- Preserve the reviewed `Any`/`AnyForm`/`Type`, `Meta`/`Class`/`Metaclass`, and `Object`/`Value` distinctions.
- Validate all declaration references.
- Compile or explicitly classify every Telos source example through the Telosdoc example pipeline.
- Keep implementation notes out of public Telosdoc.

Exit: P0 declarations are self-contained, reference-clean, example-checked, and render correctly in generated documentation.

## C2 — Everyday semantic foundations

- Transfer P1 comments for `Option`, `Result`, `Iter`, `Iterate`, `Eq`, `Hash`, `KeyEq`, `PartialOrd`, `Ord`, `Ordering`, `Error`, `Unit`, and `Bool`.
- Audit high-value member comments without expanding obvious accessors/combinators into boilerplate.
- Preserve the no-repeatability promise for `Iterate`, sticky exhaustion for `Iter`, and the distinction among `==`, `===`, and canonical key equivalence.

Exit: core daily-use abstractions provide decision guidance and law/behavior contracts without documentation bloat.

## C3 — Developer-surface foundations

- Migrate callables/dispatch from `source/dispatch`.
- Migrate runtime type reflection from `source/reflection`.
- Migrate structural products from `source/structural`.
- Migrate core collection selection/semantics from `source/collections`.
- Migrate future/fiber semantics from `source/concurrency`.
- Follow `analysis/migration-map.md` as the production-file checklist.
- Revise module `//!` comments in the same files when they currently expose implementation invariants or contradict the new entry-point docs.

Exit: a developer can move from language concepts to dispatch, reflection, products, collections, and async APIs without encountering an undocumented category boundary.

## C4 — Documentation quality gate

- Run Telosdoc parser/reference/example checks over all migrated files.
- Render generated API pages and inspect summaries/hover excerpts.
- Check for unsupported directives, duplicate summaries, broken links, stale implementation terminology, and accidental unverified complexity promises.
- Review cross-comment repetition and remove duplicated tutorials while preserving critical contrasts.
- Verify first-wave coverage against `analysis/migration-map.md`.

Exit: first-wave production Telosdoc meets the content/style guide and passes mechanical checks.

## C5 — `@since` structured documentation pipeline

- Add parser/directive representation.
- Add duplicate/malformed-version diagnostics.
- Carry normalized value through resolved/portable artifacts.
- Render in generated documentation.
- Preserve old documents/artifacts where compatibility policy requires it.

Exit: `@since` round-trips source -> artifact -> docs with focused tests.

## C6 — Deprecation declaration metadata

- Implement/standardize the declaration attribute.
- Validate arguments and target declarations.
- Propagate semantic metadata through artifacts/tooling.
- Emit use-site diagnostics.
- Render deprecated state in generated docs and symbol presentation.

Exit: one declaration attribute drives all deprecation behavior without Telosdoc duplication.

## C7 — Universe metadata adoption

- Add `@since` only where release provenance is known and trustworthy.
- Migrate genuinely deprecated APIs to the declaration attribute.
- Do not fabricate historical versions.
- Update Telosdoc examples and contributor guidance after production support lands.

Exit: Universe usage demonstrates the metadata system without speculative history.

## C8 — Deferred P3 planning

Only after C1–C7 are stable, open a second documentation wave for detailed reflection metadata, attributes, numeric/algebraic protocols, text/indexing, ranges/slices, specialized collections, resources/I/O, and other domain APIs.

Exit: second-wave scope is based on gaps observed in real generated documentation rather than arbitrary completeness pressure.