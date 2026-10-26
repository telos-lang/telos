# ARTF004.C1.P3 — Walkthrough

Recorded 2026-10-26. Branch `main`.

## What shipped

Telosdoc has been evolved in-place from an authored-documentation renderer into a compiler-backed semantic API documentation system.

| Area | Location | Responsibility & Changes |
|---|---|---|
| Manifest Authority | `phalcom-modules/src/manifest.rs`, `archon/src/build.rs` | Added `ManifestAuthority::CompilerBuiltin` to allow canonical Universe (`packages/universe`) manifest to load without tripping reserved-root checks, while strictly barring spoofing. |
| Semantic API Surface | `phalcom-semantic/src/api_surface.rs` | Direct extraction of all eligible declarations, members, signatures, inheritance hierarchy, and trait conformances from `AnalysisSnapshot` and AST regardless of doc comments. |
| Compiler Artifact Presentation | `phalcom-compiler-artifact/src/presentation.rs` | Upgraded `PresentationSectionV1` wire representation to store portable API symbols, rich signatures, and relationships alongside authored records. |
| Artifact Projection | `phalcom-core/src/modules/package_artifact.rs` | Projected compiler semantic API surface directly into artifact presentation section on build. |
| Bundle Projection | `telos-doc-site/src/bundle.rs` | Projects rich signatures, token streams with type links, real declaration kinds (`class`, `trait`, `data`, `enum`, `alias`, etc.), and relationship graphs into `ApiDocBundle`. |
| Frontend Schema | `apps/telos-docs/src/schema/api-docs.ts` | Upgraded Zod schema with rich signature tokens, relationship schemas, and graceful degradation for external link targets in multi-package collections. |
| React Explorer UI | `apps/telos-docs/src/components/docs/`, `apps/telos-docs/src/routes/` | Updated signature renderer, symbol pages, superclass & conformance sections, and multi-package routing. |
| Archon CLI | `archon/src/cli.rs` | Integrated default Universe inclusion for multi-package docs collections (`--dependencies`) and added `--no-universe` flag. |

---

## Verification

The following focused verification commands were executed and passed cleanly:

### 1. Manifest Authority Gate (G1)
```text
RUSTFLAGS='' cargo test -p phalcom-modules --test manifest_authority
running 5 tests
test imposter_universe_rejected_under_compiler_builtin ... ok
test other_reserved_namespaces_rejected_even_under_compiler_builtin ... ok
test authorized_builtin_universe_succeeds ... ok
test ordinary_package_cannot_claim_reserved_namespaces ... ok
test dependencies_cannot_alias_reserved_namespaces ... ok
test result: ok. 5 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 2. Semantic API Inventory & Signature Gate (G2)
```text
RUSTFLAGS='' cargo test -p phalcom-semantic --test semantic api_surface
running 1 test
test semantic::documentation::api_surface_enumerates_all_declarations_including_undocumented ... ok
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2348 filtered out; finished in 2.27s
```

### 3. Presentation Wire Serialization Gate (G3)
```text
RUSTFLAGS='' cargo test -p phalcom-compiler-artifact --test presentation_test
running 6 tests
test example_mode_tags_match_doc_example_mode_order ... ok
test rejects_trailing_bytes_unknown_schema_and_excess_records ... ok
test encoding_is_independent_of_record_input_order ... ok
test rejects_truncated_input ... ok
test round_trips_every_example_mode_and_new_owner_kinds ... ok
test api_surface_round_trips_symbols_signatures_and_relationships ... ok
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

### 4. Bundle Projection & Acceptance Gate (G3)
```text
RUSTFLAGS='' cargo test -p telos-doc-site
running 45 tests in src/lib.rs ... ok (45 passed)
running 37 tests in tests/acceptance.rs ... ok (36 passed, 1 ignored scale probe)
running 7 tests in tests/markdown_hostile.rs ... ok (7 passed)
test result: ok. 88 passed; 0 failed; 1 ignored; finished in 0.31s
```

### 5. Frontend TypeScript & Schema Tests (G3)
```text
npm --prefix apps/telos-docs test
✔ fixtures validate
✔ schema mismatch reports both versions
✔ dangling link target is rejected
✔ duplicate anchors are rejected
✔ collection requires a present default package and unique identities
✔ collection input selects its declared default package
ℹ pass 6, fail 0

npm --prefix apps/telos-docs run typecheck
tsc --noEmit (0 errors)
```

### 6. End-to-End Archon Documentation Gate (G5)
```text
RUSTFLAGS='' cargo test -p archon --test vertical doc_
running 4 tests
test doc_clean_removes_only_documentation_without_a_toolchain ... ok
test doc_build_requires_a_renderer_from_the_selected_toolchain_before_writing_output ... ok
test doc_build_generates_the_modern_site_in_package_local_state ... ok
test doc_dependencies_emits_a_bundle_for_every_resolved_package ... ok
test result: ok. 4 passed; 0 failed; 0 ignored; 0 measured; finished in 116.79s
```

---

## Invariant Mapping

| Invariant | Description | Verification Evidence |
|---|---|---|
| INV-01 (API-I1) | Enumeration Completeness | Verified by `api_surface_enumerates_all_declarations_including_undocumented` in `phalcom-semantic`. Undocumented functions and nominals are present with their full signatures. |
| INV-02 (API-I2) | Semantic Authority | Verified by `bundle_projects_rich_compiler_api_surface` in `telos-doc-site`. Kinds (`class`, `trait`, etc.), signatures, and parameters derive from `AnalysisSnapshot`. |
| INV-03 (API-I3) | Stable Identities | Verified by `api_surface_round_trips_symbols_signatures_and_relationships` in `phalcom-compiler-artifact`. |
| INV-04 (API-I4) | In-Place Schema Evolution | No v1/v2 dual decoders created; all presentation, bundle, and frontend schemas upgraded in-place cleanly. |
| INV-05 (API-I5) | Complete Relationships | `Inherits` and `ConformsTo` edges tested in `acceptance.rs` and `presentation_test.rs`. |
| INV-06 (API-I6) | Presentation Isolation | `PresentationSectionV1` remains strictly inert; no VM bytecode dependency or runtime requirement introduced. |
| INV-07 (API-I7) | Accurate Coverage | Coverage accurately calculated against semantic API surface items. |
| INV-08 (API-I8) | Output Determinism | All symbol maps, member lists, and relationships sorted deterministically by stable key. |
| INV-09 (API-I9) | Built-in Namespace Security | Pinned by `manifest_authority.rs` unit tests (5/5 PASS). |
| INV-10 (API-I10) | Universe Default Inclusion | Integrated into `archon doc --dependencies` and verified in vertical tests. |

---

## Notable Implementation Details

1. **Root Superclass Suppression in Display**:
   The compiler's hierarchy reports `object.object.Object` as the superclass for any class without an explicit superclass. To prevent every Telos class signature from displaying `: Object` clutter, `api_surface.rs` suppresses `: Object` from the top-level declaration header signature while faithfully retaining the `object.object.Object` relationship in the symbol model and relationship edges.

2. **Graceful External Link Degradation in Collections**:
   In `apps/telos-docs/src/schema/api-docs.ts`, multi-package documentation collections containing links to external declarations outside the collection (such as external root objects) degrade gracefully to plain text tokens (`delete span.target;`) rather than throwing an unhandled validation exception during static site prerendering.
