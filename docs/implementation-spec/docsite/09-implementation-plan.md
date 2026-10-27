# 09 — Implementation plan

The work is five slices that land in order. The order is the point: a graph built before the
presentation data is complete becomes one more layer reverse-engineering incomplete data
(the brief's reasoning). Slices A–E are all tasks of a single plan,
[ARTF005.C1.P1](../../implementation/ARTF005-telosdoc-semantic-docsite/C1-semantic-docsite/ARTF005.C1.P1-semantic-docsite-implementation.md),
which carries the task-level status; this document is the technical decomposition it
executes against.

Sizes are relative effort (S ≤ a focused session, M ≈ a few, L = multi-session), not dates.

## 1. Slice A — semantic fidelity (compiler, wire, bundle producer)

Goal: every semantic fact in [02](02-semantic-presentation-model.md) is explicit and
reaches a schema-2 bundle. No visual work.

| Task | Work | Files (primary) | Size |
|---|---|---|---|
| **A1** | Wire foundations: `PortableApiTargetV1`, `PortableApiReferenceV1` and the section `references` table, `PortableApiMemberKindV1`, `PortableApiMutabilityV1`, `PortableApiSuperclassOriginV1`, `PortableApiTypeProvenanceV1`, shape enum, element/role/group enums, validation rules W4, limits W3, `collect_external_projects` W5. Resolve OQ-1 (in place vs bump) by testing whether the producer fingerprint rejects stale artifacts (AT-PRES-5). Confirm the exact `phalcom-semantic` test-target name. | `phalcom-compiler-artifact/src/presentation.rs`, `…/tests/presentation_test.rs` | L |
| **A2** | `SemanticTypePresenter` module with exhaustive `TypeData` matching (no wildcard), `BinderScope`, `ReferenceTableBuilder`, `SignaturePresentationReport`. Unit tests per `TypeData` form against the coverage table (03 §2.3). | `phalcom-semantic/src/presentation/` (new), `lib.rs` | L |
| **A3** | Associated names: resolve `AssociatedTypeRequirementId` → declared name via the trait header; build `AssociatedType` targets; settle which of `Any`/`Never`/`Unit`/`Type` are `Declaration`s vs `Foundation` (T4) and record the answer in 02. | `phalcom-semantic/src/traits.rs` (read), presenter | M |
| **A4** | Declaration headers: always-present effective superclass, `superclass_origin`, `Root` for `Object`, generic parameter groups, `where` via presenter; shapes for class, data product/sum, trait, alias, function, constant, module. | `phalcom-semantic/src/api_surface.rs` | M |
| **A5** | Members: kind split; `mutability` from `FieldSemanticSignature::mutable`; storage and component signatures (`mut`/bare); `ClassField` enumeration; variant fields; `Constructor` from `SourceCallableKind`; `Operator`; flags and `deprecated`; provenance mapping from `DeclaredTypeBasis`. | `api_surface.rs`, `signature.rs` (read) | L |
| **A6** | Callables: one context-free `callable_signature` for requirements and implementations; `dispatch_side`; delete `@class` emission. | `api_surface.rs` | M |
| **A7** | Relationships: typed endpoints; delete `PortableApiSymbol::superclass`/`conformances`; add `MetaclassOf`/`InstanceOf` kinds to the enum (emission in D2); add `Subtypes` kind to the enum (emission in D3). | `presentation.rs`, `api_surface.rs` | M |
| **A8** | Bundle producer schema 2: doc ids, `referenceIndex` with three resolution states, `derive_indexes`, `searchDocuments`, `shape`, member projection without `group`, removal of the `resolvable` filter; deterministic ordering; limits. Record-only fallback emits the same element schema. | `telos-doc-site/src/bundle.rs`, `limits.rs`, `links.rs` | L |
| **A9** | Keep the static HTML site green: adapt `page.rs`/`generate.rs` readers of the changed types; no feature work. Verify `telos doc --format site` on a fixture. | `telos-doc-site/src/*` | S |
| **A10** | Rebuild `artifacts/universe.telosc` with `PRESENTATION` (incremental artifacts, one heavy build at a time) and run the real-Universe gate (08 §13) for slice-A assertions. | `artifacts/`, `phalcom-core` artifact store | M |

**Slice A exit gate.** AT-CLASS-1/3/4/5/6, AT-STOR-1 (compiler, wire, bundle layers),
AT-STOR-2/4/5, AT-ASSOC-1…5, AT-SIDE-1/5, AT-REF-3/5/6 (bundle), AT-DATA-1/2/3/5
(compiler and bundle layers), AT-GRAPH-5/6, AT-PRES-1…8, AT-DET-1…4 pass; static site
builds. The React app is unchanged and still passes its own tests against its own fixtures
(the app reads fixtures, not live bundles, so the Rust slice does not break it); end-to-end
`archon doc` is expected to be broken between A8 and B1 and is **not** claimed working until
B1.

## 2. Slice B — declaration renderer (frontend core)

Goal: the ordinary API page is substantially finished.

| Task | Work | Size |
|---|---|---|
| **B1** | zod schema 2 (04 §4–§5), `parseBundle`/`parseCollection` with `referenceIndex` rules (no silent link deletion), fixtures regenerated from the Rust producer, `SUPPORTED_SCHEMA = 2`. Restores end-to-end `archon doc`. | M |
| **B2** | `--syntax-*` CSS tokens in both themes; `text-syntax-*` utilities; role→class map; migrate old `--api-*` uses. AT-UI-2/3/4. | S |
| **B3** | `wrap.ts` pure layout + golden tests (AT-UI-1). Independent of A; can start immediately against a hand-written element stream. | M |
| **B4** | HoverCard primitive (shadcn Hover Card; add `@radix-ui/react-hover-card`), `SemanticReference`, `symbol-hover-card.tsx`, `hrefFor`. **Blocked by the release-age policy until it permits the install (OQ-8).** | M |
| **B5** | `SemanticSignature`, `SemanticToken`; delete `api-signature.tsx`. Binder-scroll behaviour. | M |
| **B6** | `DeclarationShell` with class storage, product shape, sum shape, variant elision; context-sensitive `Self.` injection. | L |

**Slice B exit gate.** AT-CLASS-2, AT-STOR-1 (DOM), AT-STOR-3, AT-SIDE-2/4, AT-REF-1/2,
AT-DATA-1/3/4 (rendered), AT-UI-1…4 pass on the fixture package; the `MappedIterator`-shaped
page matches 05 §14. Browser verification in the built-in browser if `pnpm` can run.

## 3. Slice C — page information architecture

| Task | Work | Size |
|---|---|---|
| **C1** | `SymbolPage` extraction; both routes become adapters (AT-UI-7); `DocumentationView`. | M |
| **C2** | Relationship strip; remove `Extends:`, badges, unconditional `Undocumented.`; density tightening (AT-SIDE-6, AT-UI-6). | M |
| **C3** | Member sections (nonempty only), shape-aware TOC (AT-UI-5). | M |
| **C4** | Module tree sidebar: collapsible, active-branch expansion, filter, kind icons; virtualisation threshold measured on the Universe bundle (AT-UI-8). | M |
| **C5** | Search: `searchDocuments`, query grammar, preview reuse. | M |

**Slice C exit gate.** AT-CLASS-2, AT-SIDE-6, AT-UI-5…8 pass; both routes are adapters; no
`Extends:` or filler `Undocumented.` remains.

## 4. Slice D — hierarchy and metaclasses

| Task | Work | Size |
|---|---|---|
| **D1** | Read `VM::create_class` (`phalcom-core/src/vm/api.rs`) and the runtime invariant tests (`phalcom-core/tests/core/object_model/invariants.rs`) to state the metaclass rule precisely: which declarations get a class object, whether the top of the chain is `Class` or goes through `Behavior`, what `InstanceOf` would name. Decide where the AT-GRAPH-3 runtime-conformance test lives (it needs both the semantic projection and the VM). Settle OQ-5 and OQ-11; record findings in 02 and the OQ file. | S |
| **D2** | Compiler emits `Metaclass` symbols, shapes, `MetaclassOf`/`InstanceOf`/metaclass `Inherits` edges, class-side `ClassField` members already from A5. AT-GRAPH-1/2/3/7. | L |
| **D3** | Compiler emits `Subtypes` covering edges for the finite universe, `Any`/`Never` flags, `Dynamic` outside; `lattice` flags (OQ-4). AT-GRAPH-4. | M |
| **D4** | Bundle: metaclass pages materialised from class-side members; node `counts`/`headline`; graph section (or sibling file decision deferred to E1). | M |
| **D5** | UI: metaclass page and header; `Metaclass` row in the relationship strip; local hierarchy (SVG/CSS) with metaclass lane; plain nested-list fallback for the static HTML site. | L |

**Slice D exit gate.** AT-GRAPH-1…7, AT-REF-1 (`MappedIterator class` atom), AT-SIDE-3
pass; a class page links its metaclass page which renders `new(…)` without `Self.`.

## 5. Slice E — Type System explorer

| Task | Work | Size |
|---|---|---|
| **E1** | Decide graph data placement from measured Universe graph size (inline vs `graph.json`); route skeleton and lazy chunk; verify AT-PERF-1. **Blocked on the release-age policy for `@xyflow/react`/`elkjs`.** | M |
| **E2** | React Flow scaffold: nodes, custom node/edge types, controls, minimap. | M |
| **E3** | ELK layered layout with ports and lane alignment; worker above threshold; `sessionStorage` layout cache; fixed seed. AT-PERF-3 measured. | L |
| **E4** | Legend, per-relation toggles, mode switch, inspector sheet with on-demand symbol load. | M |
| **E5** | Search/recenter, filters, ancestors/descendants/isolate-path, URL state, keyboard navigation. | L |
| **E6** | Final acceptance: full Universe real-source stage, perf baselines recorded, documentation of the finished surface, ARTF005 status flipped. | M |

**Slice E exit gate.** AT-PERF-1…3, AT-GRAPH-4 rendered (lattice mode shows `Never`
bottom, `Any` top, `Dynamic` outside), URL state round-trips, no graph library in the entry
chunk.

## 6. Dependencies and parallelism

```mermaid
flowchart LR
  A1 --> A2 --> A3 --> A4 --> A5 --> A6 --> A7 --> A8 --> A9 --> A10
  A8 --> B1 --> B5 --> B6
  B2 --> B5
  B3 --> B5
  B4 --> B5
  B6 --> C1 --> C2 --> C3
  C1 --> C4
  C1 --> C5
  A7 --> D2
  D1 --> D2 --> D4 --> D5
  D3 --> D4
  C2 --> D5
  D5 --> E1 --> E2 --> E3 --> E4 --> E5 --> E6
  A10 --> E6
```

- **Truly independent early work:** B2 (CSS tokens), B3 (`wrap.ts`), D1 (read-only
  re-derivation), and the OQ-1/OQ-8 owner decisions can start before A is done.
- **Strictly serial:** A1→A8 (each builds on the previous wire/presenter shape), and
  everything frontend after B1 (needs real schema-2 fixtures).
- **Do not parallelise two writers on `api_surface.rs` or `bundle.rs`.** One slice A writer
  at a time; the repository's concurrent-session hazard applies (narrow paths, never
  `git add -A`, no `checkout -b` against a shared tree).

## 7. Risks

| Risk | Mitigation |
|---|---|
| **R1: concurrent ARTF004.C1.P3 work edits the same files** (`api_surface.rs`, `bundle.rs`, `canonical_artifact.rs`); the main checkout has uncommitted artifact-store edits [V]. | Rebase this program's A-tasks on whatever P3 has landed; do not touch the uncommitted artifact-store files; coordinate through the checkpoint ledger before A7/A8. |
| **R2: `TypeData` breadth** — exhaustive matching forces a decision for ~30 forms. | Group forms in the presenter; unsupported-but-reachable forms render a defined spelling and bump the fallback counter; AT-ASSOC-5 makes regressions loud. |
| **R3: in-place wire change** makes stale V1 artifacts fail structurally. | A1 tests fingerprint rejection; falls back to a version bump (OQ-1). |
| **R4: release-age policy** blocks `@xyflow/react`, `elkjs`, hover card. | Do not bypass. B4/E1 are the only blocked tasks; compiler and bundle work proceed; B3's pure logic is testable without the install. |
| **R5: memory ceiling** (previous heavy builds hit the 8.59 GB cgroup limit). | One heavy build at a time; incremental artifacts; A10 is the only full Universe rebuild per slice. |
| **R6: metaclasses are runtime-only.** The semantic snapshot has no metaclass data [V]; the tower is maintained by `VM::create_class`, the object-model document is absent, and the VM spec defers the tower's full semantics. Which declaration kinds have a class object, and whether `Object class` reaches `Class` directly or via `Behavior`, are unknown to the compiler. | D1 reads `create_class` and the runtime tests first and writes down the rule; D2 implements it as one function `metaclass_projection`; AT-GRAPH-3 cross-checks it against the VM; C4 permits omitting `InstanceOf`; OQ-5/OQ-11. If the rule cannot be stated without a runtime query, Slice D narrows to class-side presentation without metaclass entities rather than inventing edges. |
| **R7: Universe lacks real shapes** for `Interval`/`IntervalRelation`. | Fixture package stands in; 08 §13 records the stand-in rather than weakening gates. |
| **R8: scope** — one plan carries five slices. | Slice exit gates are checkpoints; any corrective work discovered becomes ARTF005.C1.P2 under the same checkpoint rather than being folded in silently. |

## 8. Rollout

No feature flag and no compatibility mode: the schema version changes and the old renderer
path is deleted (the brief's "no compatibility adapters"). Because the app and the bundle
producer ship together from this repository, they are merged together. Intermediate
commits compile and pass their own crate's tests, but the integrated app is only claimed
working at the end of B1 (slice A→B boundary).

## 9. Definition of done

1. Every AT in [08](08-acceptance-tests.md) passes or is explicitly recorded as unrun with
   its blocker (never as passed).
2. The real-Universe stage (08 §13) ran against a rebuilt Universe artifact.
3. `docs/implementation-spec/docsite/` reflects what was built (open questions closed,
   deviations noted), and `docs/implementation/INDEX.md` and the ARTF005 STATUS files are
   updated in the same pass.
4. Rustdoc is complete on every public item added or changed
   ([guidelines](../../workflow/rust-documentation-guidelines.md)).
