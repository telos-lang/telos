# ARTF004.C1.P3 — Telosdoc Compiler-Backed Semantic API Documentation (In-Place Upgrade)

```yaml
---
id: ARTF004.C1.P3
category: documentation-system
program: ARTF004
checkpoint: ARTF004.C1
kind: implementation-plan
status: IN_PROGRESS
completion: PARTIAL
verification: FOCUSED_TESTED
depends_on:
  - ARTF004.C1.P1
follows: ARTF004.C1.P2
supersedes: null
---
```

## 0. Executor contract

This plan is designed for execution under constrained architectural authority on branch `main`.

The implementer:
- may adapt private mechanical details, internal helper names, and local file decomposition to the live repository;
- must preserve the architecture, semantic ownership boundaries, and invariants below;
- must not improvise material architecture or create duplicate semantic authorities;
- must follow the testing budget rather than testing reflexively;
- must classify and defer unrelated failures per the repository failure policy;
- must STOP AND CONSULT when an escalation trigger fires;
- must keep the shared checkpoint record current;
- must produce the required walkthrough and handoff upon completion.

> [!IMPORTANT]
> **In-Place Upgrade Contract**: `telos` is in active development with no external users. All schema modifications (`PRESENTATION` payload in `phalcom-compiler-artifact`, `ApiDocBundle` in `telos-doc-site`, and `apiDocBundleSchema` in `apps/telos-docs`) are **in-place upgrades**. Do not construct backward-compatibility v1/v2 fallback decoders, dual-schema migration shims, or parallel runtime version branches.

---

## 1. Goal

Transform `telosdoc` from a documentation-record renderer into a complete, compiler-backed API documentation system by deriving the API inventory directly from the semantic database, exporting rich typed signatures and relationship graphs, upgrading the artifact `PRESENTATION` and frontend `ApiDocBundle` schemas in-place, and establishing trusted built-in namespace authority for `packages/universe`.

---

## 2. Checkpoint acceptance objective

This plan advances and completes checkpoint `ARTF004.C1` by:
1. Resolving the fundamental structural limitation where undocumented declarations disappear from documentation.
2. Replacing placeholder display-name signatures (`json!([{ "kind": "identifier", "text": ... }])`) with compiler-derived typed signatures, generic parameters, bounds, and where clauses.
3. Modeling inheritance, conformances, and member origins as first-class semantic relationships.
4. Authorizing the built-in `universe` package manifest to resolve under Archon without weakening general namespace protection.
5. Providing default Universe standard library cross-package navigation without rebuilding Universe from source during user project documentation.
6. Supplying rich semantic token streams and type links to the static documentation web application.

This plan serves as **full checkpoint closure** for `ARTF004.C1` and supersedes remaining unstarted tasks in `ARTF004.C1.P2`.

---

## 3. Repository grounding

Prepared against:
- **Repository**: `phalcom-lang`
- **Branch**: `main`
- **Revision**: `bb4c37db0` (HEAD)
- **Predecessor Plans**: `ARTF004.C1.P1` (COMPLETE), `ARTF004.C1.P2` (PARTIAL, navigation complete, rest unstarted)

### Verified Repository Facts
- `phalcom-modules/src/manifest.rs#L35`: `const RESERVED_NAMESPACES: [&str; 3] = ["core", "universe", "std"];` unconditionally rejects `packages/universe/Archon.toml` during `Manifest::load`, causing `archon check --manifest-path packages/universe/Archon.toml` to fail with `invalid package.namespace: universe is a reserved import root`.
- `telos-doc-site/src/bundle.rs#L8-L10`: Explicitly notes `PRESENTATION records carry no type information... Documented implementation callables have no home in the schema yet`. Symbols are derived via `SiteModel::build(&input.section.records, ...)` which only inspects retained documentation comments.
- `telos-doc-site/src/bundle.rs#L217`: Symbol kind is hardcoded to `"declaration"`.
- `apps/telos-docs/src/schema/api-docs.ts#L4`: `SUPPORTED_SCHEMA = 1`, defines `spanSchema`, `memberSchema`, and `symbolSchema`.
- `phalcom-compiler-artifact/src/presentation.rs#L22`: `PRESENTATION_SCHEMA_V1 = 1`, payload holds `DocumentationPayload` with `records: Vec<PortableDocumentationRecordV1>`.
- `phalcom-core/src/modules/package_documentation.rs#L104`: `PackageDocumentation` only carries `section: PresentationSectionV1` and diagnostics.

---

## 4. Required reads before implementation

- `AGENTS.md`
- `docs/workflow/implementation-record-lifecycle-convention.md`
- `docs/workflow/luna-patch-grade-plan-schema.md`
- `docs/implementation/ARTF004-telosdoc-website/C1/CHECKPOINT.md`
- `docs/specs/telosdoc/README.md`
- `docs/specs/telosdoc/artifact-retention.md`
- `docs/specs/telosdoc/attachment-and-ownership.md`
- `docs/implementation-spec/telosdoc/presentation-artifact.md` (implementation reference)
- `phalcom-modules/src/manifest.rs`
- `phalcom-compiler-artifact/src/presentation.rs`
- `telos-doc-site/src/bundle.rs`
- `apps/telos-docs/src/schema/api-docs.ts`

---

## 5. Normative authority

| Authority | Document / Reference | Normative Requirement |
|---|---|---|
| Documentation retention | `docs/specs/telosdoc/artifact-retention.md` | PRESENTATION is optional, lazy-decoded presentation data. Retention must not alter executable or semantic authority. |
| Documentation ownership | `docs/specs/telosdoc/attachment-and-ownership.md` | Modules, declarations, members, and conformances attach to canonical semantic identities; display names are not identity. |
| Portable presentation implementation reference | `docs/implementation-spec/telosdoc/presentation-artifact.md` | Proposed wire design reuses existing stable artifact identities; it remains subordinate to normative Telosdoc ownership and retention rules. |
| Static Semantic Authority | `phalcom-semantic/src/` | Canonical type expressions, generic parameters, callable selectors, bounds, and conformances reside in the semantic layer. |
| Toolchain & Universe | `phalcom-modules/src/toolchain.rs` | Universe is compiler-owned built-in infrastructure, not an unprivileged user package. |
| Package Manifest | `phalcom-modules/src/manifest.rs` | Manifest syntax enforces single production module world; reserved namespaces must be protected against spoofing. |

---

## 6. Takeover state

### Stable Interface Map

| Concept | Current Symbol / Path | Owner | Invariant |
|---|---|---|---|
| Stable Declaration Identity | `StableDeclarationRef` | `phalcom-type-meta::identity` | Stable cross-module declaration identifier. |
| Stable Callable Identity | `StableCallableRef` | `phalcom-type-meta::identity` | Dispatches by selector, owner, and side. |
| Portable Documentation Owner | `PortableDocumentationOwnerV1` | `phalcom-compiler-artifact::presentation` | Wire representation of documentation target. |
| Documentation Record | `PortableDocumentationRecordV1` | `phalcom-compiler-artifact::presentation` | Wire storage for doc prose, summaries, directives. |
| Manifest File | `Manifest` / `ManifestFile` | `phalcom-modules::manifest` | Validated package declaration. |
| Site Generator Bundle | `generate_bundle` | `telos-doc-site::bundle` | Pure projection of documentation records to bundle JSON. |
| Web Application Schema | `ApiDocBundle` / `apiDocBundleSchema` | `apps/telos-docs/src/schema/api-docs.ts` | Zod schema validating input JSON for React viewer. |

---

## 7. Architecture

The upgrade replaces documentation-driven symbol derivation with an integrated semantic API model.

### Flow of Authority

```mermaid
flowchart TD
    subgraph Compiler Semantics ["phalcom-semantic"]
        SemDB["Semantic Database & AST"]
        DocIdx["DocumentationIndex (Authored Prose)"]
        ApiSur["ApiSurfaceIndex (Semantic Inventory & Signatures)"]
        RelIdx["ApiRelationshipIndex (Inheritance & Conformances)"]
        SemDB --> DocIdx
        SemDB --> ApiSur
        SemDB --> RelIdx
    end

    subgraph Compiler Artifact ["phalcom-compiler-artifact"]
        PresSec["PresentationSection (In-Place Upgrade)"]
        ApiSur --> PresSec
        DocIdx --> PresSec
        RelIdx --> PresSec
    end

    subgraph Site Projection ["telos-doc-site"]
        SiteBundle["generate_bundle()"]
        PresSec --> SiteBundle
        LinkIdx["Link & Target Resolver"]
        LinkIdx --> SiteBundle
    end

    subgraph Frontend Application ["apps/telos-docs"]
        ZodSchema["apiDocBundleSchema (In-Place Upgrade)"]
        SiteBundle -->|JSON| ZodSchema
        ReactApp["React Documentation Explorer"]
        ZodSchema --> ReactApp
        Shiki["Shiki Highlighting (Code Examples)"]
        SemanticTokens["Semantic Token Renderer (Signatures)"]
        ReactApp --> Shiki
        ReactApp --> SemanticTokens
    end
```

### Core Architecture Components

1. **Manifest Privilege (`phalcom-modules::manifest`)**:
   Introduce a `ManifestAuthority` parameter to `Manifest::from_str_with_authority` / `Manifest::load_with_authority`. The compiler and Archon development mode pass `ManifestAuthority::CompilerBuiltin` when loading the canonical repository `packages/universe`, permitting `namespace = "universe"` while keeping ordinary user manifests strictly constrained.

2. **Semantic API Surface (`phalcom-semantic::api_surface`)**:
   - `ApiSurfaceIndex`: Collects all eligible declarations (classes, traits, data types, enums, functions, type aliases, properties, associated types, variants) directly from the semantic database, regardless of whether doc comments are present.
   - `ApiSignature`: Rich structured signatures containing `ApiTypeExpr`, callable parameter labels, ownership modes, generic parameter kinds (including higher-kinded types), and constraint where clauses.
   - `ApiRelationshipIndex`: Explicit directed edges for `Inherits`, `ConformsTo`, `Refines`, `Overrides`, and `Implements`.

3. **In-Place PRESENTATION Section Upgrade (`phalcom-compiler-artifact::presentation`)**:
   Evolve `PresentationSection` in-place to contain:
   - `retention: DocumentationRetention`
   - `coverage: DocumentationCoverage` (denominator derived from `ApiSurfaceIndex`)
   - `symbols: Box<[PortableApiSymbol]>`
   - `signatures: Box<[PortableApiSignature]>`
   - `relationships: Box<[PortableApiRelationship]>`
   - `records: Box<[PortableDocumentationRecord]>`

4. **In-Place Bundle & Frontend Schema Upgrade (`telos-doc-site` & `apps/telos-docs`)**:
   - Replace generic `"declaration"` with true declaration kinds.
   - Export typed semantic tokens with linkable target references for signatures.
   - Render declaration inheritance ancestry, implemented trait witnesses, and member origins.
   - Separate Shiki lexical highlighting for Markdown examples from typed semantic-token rendering for signatures.

5. **Toolchain Universe Integration (`archon::doc`)**:
   - `archon doc` includes the toolchain's precompiled Universe documentation bundle by default.
   - Cross-package links automatically route between user packages and `/p/universe/<version>/...`.
   - `--no-universe` flag provides standalone isolation when explicitly requested.

---

## 8. Ownership boundaries

### Owns
- Canonical inventory of all eligible public/internal API declarations in `phalcom-semantic`.
- Compiler-derived structured signatures and type expressions.
- Portable binary wire format of API surface and documentation in `phalcom-compiler-artifact`.
- Projection of API surface, signatures, and relationships into JSON in `telos-doc-site`.
- In-place Zod validation and React component hierarchy in `apps/telos-docs`.
- Built-in manifest privilege validation in `phalcom-modules`.
- Toolchain-level default documentation bundling in `archon`.

### Does not own
- Executable bytecode lowering or VM execution semantics (PRESENTATION is inert).
- Lexical source styling outside of semantic tokens.
- Interactive backend runtime services (documentation site remains 100% static).
- Redefining the core type theory or solver rules.

---

## 9. Global invariants

- **INV-01 (API-I1: Enumeration Completeness)**: Every declaration eligible under the documentation retention policy appears in the API inventory, regardless of whether it has authored documentation comments.
- **INV-02 (API-I2: Semantic Authority)**: Declaration kinds, types, bounds, ownership, inheritance, and conformances derive strictly from compiler semantic analysis, never from Markdown text or name conventions.
- **INV-03 (API-I3: Stable Identities)**: Every linkable declaration, member, and conformance has a deterministic, canonical stable identity compatible with source-free artifact loading.
- **INV-04 (API-I4: In-Place Schema Evolution)**: All schema changes are performed in-place without dual-version backward-compatibility decoders or migration bridges.
- **INV-05 (API-I5: Complete Relationships)**: Every published relationship edge references valid stable identities, declares an explicit relationship kind, and maintains deterministic ordering.
- **INV-06 (API-I6: Presentation Isolation)**: Documentation and API presentation data are inert. Executable bytecode, type checking, and VM startup never decode or depend on `PRESENTATION`.
- **INV-07 (API-I7: Accurate Coverage)**: Documentation coverage denominator is the total count of eligible semantic declarations, not the count of retained comments.
- **INV-08 (API-I8: Output Determinism)**: Equivalent semantic inputs produce byte-identical bundle JSON output regardless of memory addresses or hash-map iteration orders.
- **INV-09 (API-I9: Built-in Namespace Security)**: Reserved namespaces (`core`, `universe`, `std`) can only be claimed by authorized built-in contexts; ordinary packages cannot spoof them.
- **INV-10 (API-I10: Universe Default Inclusion)**: User package documentation includes toolchain Universe API targets by default without recompiling Universe source.

---

## 10. Non-goals

- **No backward compatibility v1 decoders**: Because Telos has no external users, maintaining legacy v1 decoding in `phalcom-compiler-artifact` or `telos-doc-site` is prohibited.
- **No dynamic documentation backend**: The documentation viewer must remain an offline-capable, static web application. No live server execution or Node.js runtime required for browsing.
- **No speculative syntax highlighting in Shiki for signatures**: Signatures are rendered with typed React components from semantic tokens. Shiki is reserved for Markdown code examples.
- **No semantic compatibility diffing (breaking vs non-breaking)**: Structural API comparison (`archon doc diff`) is deferred until Telos formalizes semantic versioning compatibility rules.
- **No modification to executable bytecode or VM runtime**: The `PRESENTATION` artifact section remains strictly optional and lazy-decoded.

---

## 11. Tasks

Status as of 2026-10-27. Slice numbers refer to the Telosdoc 2.0 proposal;
see [ARTF004.C1.P3-walkthrough.md](ARTF004.C1.P3-walkthrough.md) for evidence.

- **T1: Trusted Universe authority and manifest validation** (FOCUSED PASS). Built-in authority is centralized in `manifest_authority_for`; ordinary package name `universe` with a distinct namespace passes manifest parsing, Archon graph loading, and a focused check. The authorized source root uses canonical Universe check/build at the Archon boundary. A fresh Archon build and `archon check packages/universe` pass.
- **T2: Compiler semantic API surface and signature projection** (PARTIAL). Undocumented declarations are enumerated; Public retention filters member visibility; overload anchors include complete selectors. Common applied, union, tuple, and callable types now emit component spans with stable targets. Parameter local/external labels and rest modes, generic superclass applications, and non-lambda alias RHS forms are projected. A dedicated `ApiTypeExpr`, complete source signature facts, generic-lambda alias bodies, full constraints, and the `--private` policy remain open.
- **T3: Relationship graph and first-class conformances** (PARTIAL). `Inherits` and `ConformsTo` edges and their inverse index are implemented. Relationship endpoints carry stable typed API refs. API member ordering is deterministic; presentation table counts are bounded before allocation; duplicate identities and signature references are validated during decode. Overrides, witnesses, member origins, full endpoint/owner validation, and remaining API entity families remain open.
- **T4: In-place PRESENTATION artifact section upgrade** (PARTIAL). Payload v1 carries stable refs on API symbols, members, relationship endpoints, and signature-token targets. Those project refs enter package closure. A fresh Universe artifact passes container verification. Cross-family validation and complete API coverage remain open.
- **T5: In-place bundle projection and frontend schema** (PARTIAL). Bundle schema 1 joins authored directives, examples, and semantic body links through stable API owners. The bundle emits stable target keys for signature and prose links; frontend routing covers package-qualified symbol, member, and module targets. `pnpm typecheck` and client/server production compilation pass; static prerender fails when its crawler cannot connect to the local server.
- **T6: React API explorer components** (PARTIAL). Subclass and implementer lists, signature links, directives, examples, and `@see` references render on symbol and member routes. Semantic links route by stable entity identity across the loaded package collection. Static prerender and browser review remain open; Shiki highlighting, signature wrapping, and the remaining Slice 4 review are also open.
- **T7: Archon integration and default Universe documentation** (PARTIAL). Default inclusion is implemented. A fresh Universe artifact passes `telos verify`, canonical `archon check packages/universe` passes, and the Rust-rendered site passes `check-site` with 382 files. The API bundle has 2,031 signature target keys and three resolved semantic body links. Record-based static rendering still emits authored-reference warnings.

---

## 12. Verification gates

- **G1, Universe manifest authority**: `cargo test -p phalcom-modules --test manifest_authority`. Passes, 7 tests, including spoofed-copy rejection.
- **G2, semantic API inventory**: focused historical tests passed before the current type-span, label/rest, superclass, and alias-header changes; no test command was run for this continuation. `cargo check -p phalcom-semantic` passes.
- **G3, presentation and bundle projection**: `cargo check -p phalcom-compiler-artifact -p phalcom-semantic -p telos-doc-site` passes. The fresh Universe artifact verifies; bundle generation reports 2,031 stable signature target keys and three stable semantic body references. No test command was run for this continuation. Frontend typechecking and client/server compilation pass; static prerender fails at its local crawler connection.
- **G4, source-free artifact equivalence**: `cargo test -p phalcom-core --test core package_documentation`. Re-run on 2026-10-26; result recorded in the walkthrough.
- **G5, end-to-end Archon documentation**: prior focused Archon tests passed. A fresh Archon build and canonical Universe source check pass. The regenerated artifact passes container verification and the 382-file Rust site passes path/anchor checks; React collection rendering is still open.

None of these gates covers the proposal's release gates (Section 16.5 of the proposal). Those remain open.

---

## Amendment — canonical Universe source route (2026-10-27)

The user selected a boundary route for the authorized `packages/universe` source
root. Archon must call the existing canonical Universe build/check path for that
manifest, rather than compile the root through the ordinary `ResolvedProjectId`
package plan. `ManifestAuthority::CompilerBuiltin` is the gate; package name or
namespace alone must never select this route. Ordinary packages named
`universe` continue through normal package planning. Universe documentation
from the source root must be projected from the canonical Universe artifact.

This keeps canonical identity authority in the existing Universe builder and
does not add path checks to semantic rules or remap ordinary package identity.

## Amendment — structured signature graph (2026-10-27)

Project a separately rooted `TypeGraphV1` into PRESENTATION. Structured
signature records map stable API owners and roles or ordinals to graph-local
IDs. Preserve declared state and basis separately from resolved or inferred
facts and their origins. Keep source binder names in the presentation record;
unresolved inference variables must not become portable IDs or fabricated
types. Use the existing stable identity context and include every project
referenced by the graph in the artifact's admitted closure.

Decode under the enclosing allocation budget and validate graph references,
cycles, binders, root IDs, and project admission before source-free rendering.
Do not rely on the existing count-only graph validation. The graph is owned by
PRESENTATION: changing retention must not change semantic or query products.
Add focused tests for these boundaries, including lambda, row, projection,
declared and inferred facts, and source-free bundle rendering. Update the
existing schema in place as required by this plan.
