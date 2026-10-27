# 08 — Acceptance tests

The redesign is complete only when these examples are **mechanically tested**, not
eyeballed. Each gate names the layer that owns it, where the test lives, and the
real-source fixture it uses. Gates are written against the actual Universe declaration:

```telos
class MappedIterator<I, U> {
  mut _upstream: I
  mut _mapper
  mut _done: Bool

  @constructor
  new(_ upstream: I, _ mapper: (<I as Iterator>::Item) -> U)
    where I |= Iterator
  { … }
}
```

(`packages/universe/src/collections/iteration/package.ph` [V]). Because the committed
`artifacts/universe.telosc` is stale [V], gates that need Universe declarations run against
a **fixture package** that reproduces the same shapes (a class with mutable and immutable
fields, an unannotated field, a trait with an associated type, a constrained constructor,
a product `data`, a sum `data`) and, as a separate gated stage, against a freshly rebuilt
Universe artifact (task A8).

## 1. Layering

| Layer | Test home | What it can prove |
|---|---|---|
| Compiler projection | `phalcom-semantic/tests/semantic/documentation.rs` | element streams, shapes, member facts, edges |
| Wire | `phalcom-compiler-artifact/tests/presentation_test.rs` | round-trip, canonical order, validation rejections, budgets |
| Bundle | `telos-doc-site/tests/acceptance.rs` | doc ids, reference index, derived indexes, determinism, external references |
| Renderer logic | `apps/telos-docs/tests/*.test.ts` | schema, wrapping, `hrefFor`, query grammar, role completeness |
| Rendered page | browser verification + component tests (OQ-10) | DOM contains the required text; hover content; chunk composition |

A mutability fact must survive **compiler → artifact → bundle → React** (the brief's round
trip). AT-STOR-1 is the single test that traverses all four layers.

## 2. Class declarations

| ID | Assertion | Layer |
|---|---|---|
| AT-CLASS-1 | The header element stream renders as exactly `class MappedIterator<I: Type, U: Type> is Object`. | compiler, bundle |
| AT-CLASS-2 | No page text contains `Extends:`. | renderer |
| AT-CLASS-3 | The header text is never `class MappedIterator<I: Type, U: Type>` without `is Object`. | compiler |
| AT-CLASS-4 | `Object` renders as `class Object`; there is no `class Object is Object`. `superclass_origin == Root` and no `effective_superclass`. | compiler |
| AT-CLASS-5 | A class that wrote no superclass has `ImplicitObject`; one that wrote `is Object` has `Explicit`; both render identically. | compiler |
| AT-CLASS-6 | A user subclass `B is A` renders `class B is A` and `A` is a reference. | compiler |

## 3. Storage and mutability

| ID | Assertion | Layer |
|---|---|---|
| AT-STOR-1 | For `mut _upstream: I`, `mut _mapper`, `mut _done: Bool`, the rendered rows are `mut _upstream: I`, `mut _mapper: …`, `mut _done: Bool`. The tokens `let _upstream`, `let _mapper`, `let _done` never occur. Mutability set at the compiler, preserved by the wire, the bundle `mutability`, and the DOM. | all four |
| AT-STOR-2 | An immutable field (`_label: String`) emits no `mut` and `mutability == Immutable`. | compiler, bundle |
| AT-STOR-3 | Hover content for a mutable field says `Mutable instance field`; for an immutable one `Immutable instance field`. | rendered |
| AT-STOR-4 | An unannotated field's member has `type_provenance == CompilerInferred`; the hover card shows `Compiler inferred`; the row text is unchanged. | compiler, rendered |
| AT-STOR-5 | An unknown type omits `: T` and does not fabricate `Any`. | compiler |

## 4. Associated types (no leaked ordinals)

| ID | Assertion | Layer |
|---|---|---|
| AT-ASSOC-1 | For `Iterator::Item` the parameter type renders `<I as Iterator>::Item`. | compiler |
| AT-ASSOC-2 | The string `::0` (and any `::<digits>`) appears in **no** element text in any fixture or in the rebuilt Universe bundle. | bundle (scan) |
| AT-ASSOC-3 | `Item` carries an `AssociatedType { owner: Iterator, name: "Item" }` reference; `I` a `TypeParameter`; `Iterator` a `Declaration`. | compiler |
| AT-ASSOC-4 | Two traits with the same associated-type name produce distinct targets. | compiler |
| AT-ASSOC-5 | The `SignaturePresentationReport` fallback counter is zero for all fixtures; a seeded corrupt snapshot makes it non-zero and `--check` fails. | compiler |

## 5. Class-side presentation

| ID | Assertion | Layer |
|---|---|---|
| AT-SIDE-1 | The stored callable signature never contains `@class` or `Self.`. | compiler |
| AT-SIDE-2 | The class page renders `Self.new(…)`. | renderer |
| AT-SIDE-3 | The metaclass page renders `new(…)` with no `Self.` qualifier. | renderer |
| AT-SIDE-4 | No rendered signature anywhere contains `@class`. | renderer (scan) |
| AT-SIDE-5 | The member has `dispatchSide == class`; an instance method on the same page has none rendered. | bundle |
| AT-SIDE-6 | No `INSTANCE`/`CLASS`/`METHOD`/`FIELD` badge text is rendered on member rows. | renderer |

## 6. References

| ID | Assertion | Layer |
|---|---|---|
| AT-REF-1 | On the `MappedIterator` page the atoms `Object`, `Iterator`, `Item`, `I`, `U`, `_upstream`, and `MappedIterator class` are each independently focusable, show a hover card, and (for `local` targets) navigate. | rendered |
| AT-REF-2 | `Object`'s card shows display name `Object`, qualified name `object.object.Object`, kind class, and the root description. | rendered |
| AT-REF-3 | A reference to a declaration absent from the bundle appears in `referenceIndex` with `state: "external"`, keeps both names, and renders as a non-navigating preview, never as unlinked text. | bundle, rendered |
| AT-REF-4 | A reference to a declaration in another collection package has `state: "collection"` and navigates to that package's route. | bundle, rendered |
| AT-REF-5 | Every `ref` in every signature exists in `referenceIndex`; `parseBundle` rejects a bundle where one does not. | renderer |
| AT-REF-6 | `Object` is a reference with display `Object` in the header, never `object.object.Object`. | bundle |

## 7. Data

| ID | Assertion | Layer |
|---|---|---|
| AT-DATA-1 | A product `data` renders its components inside the shell; kind is `dataProduct`; members are `dataComponent`, never `field`. | compiler, bundle, rendered |
| AT-DATA-2 | No `let` and no `mut` appears on a data component. | compiler |
| AT-DATA-3 | A sum `data` renders its variants inside the shell; each variant name is an anchor and a `Variant` reference; labelled payload fields are `VariantField` references. | compiler, rendered |
| AT-DATA-4 | A sum with more variants than the elision threshold shows the first N and an expand control whose count equals the remainder. | rendered |
| AT-DATA-5 | A data component is not categorized as a class field in the bundle or the TOC. | bundle |

## 8. Graph and metaclasses

| ID | Assertion | Layer |
|---|---|---|
| AT-GRAPH-1 | For **every** ordinary class `X` with superclass `Y` in the fixtures and the rebuilt Universe: edges `X → Y [Inherits]`, `X class → Y class [Inherits]`, and `X → X class [MetaclassOf]` exist. | compiler |
| AT-GRAPH-2 | For `Object`: `Object class → Class [Inherits]` exists, and there is no `Object → Object` edge. | compiler |
| AT-GRAPH-3 | **Runtime conformance.** For a fixture class chain, the presentation's metaclass `Inherits` edges equal the VM's `heap.class(X).class` → `superclass` chain after `create_class`/`interpret_source` (the setup used by `user_class_metaclass_superclass_parallels_instance_superclass` in `phalcom-core/tests/core/object_model/invariants.rs`). Renaming a class changes no edge shape. This test lives where both the semantic projection and the VM are reachable (D1 chooses the crate). | compiler + runtime |
| AT-GRAPH-4 | The lattice view contains `Never` flagged `bottom` and `Any` flagged `top`; `Dynamic` is flagged `outside` and has no lattice edge to `Any` or `Never`. | bundle |
| AT-GRAPH-5 | `superclass`, `subclasses`, `conformances`, `implementedBy`, `metaclass` in the bundle equal what `derive_indexes` computes from `relationships`; the wire symbol has no `superclass`/`conformances` fields. | wire, bundle |
| AT-GRAPH-6 | Relationship endpoints that are external decode successfully; a dangling endpoint (neither defined nor in the reference table) is rejected. | wire |
| AT-GRAPH-7 | A metaclass symbol has no wire `members`; the bundle metaclass page's members equal the class-side members of its instance class. | wire, bundle |

## 9. Presentation model and wire

| ID | Assertion |
|---|---|
| AT-PRES-1 | `PortableApiSymbolKind` has no `Enum`; algebraic `data` is `Data` with `DataSum` shape. |
| AT-PRES-2 | `PortableApiMemberKindV1` distinguishes `InstanceField`, `ClassField`, `DataComponent`, `Variant`, `VariantField`, `Constructor`, `Method`, `Operator`, … |
| AT-PRES-3 | Encode → decode → encode is byte-identical for a section with every shape, kind, and element type. |
| AT-PRES-4 | The decoder rejects: unbalanced groups, a `Break` outside a group, out-of-range reference index, duplicate anchors, duplicate target definitions, a non-root class without a superclass, group depth over the limit. |
| AT-PRES-5 | A stale artifact (previous layout) is rejected before or during decode with a clear diagnostic. |
| AT-PRES-6 | A repository grep asserts `telos-doc-site` and `api_surface` never call `TypeStore::format_type` for display (CI-style lint test over source text). |
| AT-PRES-7 | `PresentationSectionV1::collect_external_projects` includes projects named by reference targets and relationship endpoints. |
| AT-PRES-8 | The old token kinds `Identifier`, `Type`, `Constraint`, `Modifier`, `Text` are absent from the enum. |

## 10. Determinism

| ID | Assertion |
|---|---|
| AT-DET-1 | Producing the bundle twice from the same section yields identical bytes. |
| AT-DET-2 | Permuting the order of symbols, members, and relationships in an in-memory section before encoding yields an identical artifact and identical bundle. |
| AT-DET-3 | The reference table is sorted by target and deduplicated. |
| AT-DET-4 | Layout is not part of the bundle: the bundle contains no coordinates. |

## 11. Renderer behaviour and visual rules

| ID | Assertion |
|---|---|
| AT-UI-1 | `wrap.ts` golden tests: for the constrained `new` signature, widths 120/80/50 produce the specified line breaks; short signatures stay on one line; a `WhereClause` breaks to one constraint per line when broken. |
| AT-UI-2 | No `--syntax-*` variable resolves to the error hue range in either theme. |
| AT-UI-3 | Every `--syntax-*` colour meets WCAG AA contrast against the code background in light and dark. |
| AT-UI-4 | Every token role has a class mapping; an unmapped role fails parsing. |
| AT-UI-5 | Sections with no members are not rendered; the TOC contains no entry for an absent section. |
| AT-UI-6 | An undocumented member row contains its signature and no filler text; an undocumented declaration shows the single empty-state sentence. |
| AT-UI-7 | The two symbol routes are thin adapters: a grep gate asserts neither file defines a symbol-page body (all rendering imports `SymbolPage`). |
| AT-UI-8 | The sidebar renders a collapsible tree, expands the active branch on load, and contains no all-caps module labels. |

## 12. Performance and loading

| ID | Assertion |
|---|---|
| AT-PERF-1 | The built entry chunk and the `/api/*` route chunks do not contain `@xyflow` or `elkjs`; the `type-system` chunk does. |
| AT-PERF-2 | The Universe bundle's JSON size and reference-index size are recorded as a baseline; growth over a stated percentage fails review. |
| AT-PERF-3 | ELK layout of the Universe object-model graph completes within a budget set from a measurement (not guessed) in the worker; main-thread layout is used only below the node threshold. |

## 13. Real-Universe stage

Run once per slice after the Universe artifact is rebuilt (task A8): build the Universe
documentation bundle, then assert AT-ASSOC-2, AT-REF-3, AT-GRAPH-1/2, AT-DATA-1/3 against
real declarations (`MappedIterator`, `Iterator`, `Object`, an `Interval`-shaped product, an
`IntervalRelation`-shaped sum). If a real declaration with the expected shape does not exist,
the test records which fixture shape stands in for it instead of weakening the assertion.

## 14. Verification commands

Focused gates only; heavyweight builds are not run concurrently (the previous attempt hit
the cgroup memory ceiling, per the P3 handoff):

```sh
cargo test -p phalcom-semantic --test semantic documentation   # compiler projection
cargo test -p phalcom-compiler-artifact presentation           # wire
cargo test -p telos-doc-site                                   # bundle + static site
cargo fmt -p telos-doc-site --check
cargo clippy -p telos-doc-site -p telos-doc --all-targets
RUSTDOCFLAGS="-D warnings" cargo doc -p telos-doc-site --no-deps
( cd apps/telos-docs && pnpm test && pnpm typecheck && pnpm build )
```

The exact `phalcom-semantic` test-target name is confirmed in task A1 rather than assumed.
The ARTF004 verification gates remain the baseline; this program adds to them and records
any gate that cannot run (for example `pnpm` while the release-age block stands) as
unrun, not as passed.
