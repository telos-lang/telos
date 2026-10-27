# 06 — Hierarchy and Type System explorer

Two visualisations, with one data source: the published `relationships` graph
([02](02-semantic-presentation-model.md) §7, [04](04-bundle-and-reference-index.md) §7). The
**local hierarchy** is a bounded section on a declaration page. The **Type System
explorer** is a routed page that shows the declared-and-foundational semantic universe in
several modes. Both obey DS-I8 and DS-I9: the object hierarchy, the proper-type lattice, and
trait structure are distinct relations, and the renderer only draws edges the compiler
published.

## 1. Why separate relations

Telos has at least these independent relations:

| Relation | Edge kind | Where it lives |
|---|---|---|
| Class inheritance | `Inherits` (class → class) | object model |
| Metaclass inheritance | `Inherits` (metaclass → metaclass) | object model, parallel lane |
| Class → class object | `MetaclassOf` | object model, cross-lane |
| Class object → its class | `InstanceOf` | object model |
| Trait conformance | `ConformsTo` | traits |
| Trait refinement | `Refines` | traits |
| Proper-type subtyping | `Subtypes` (new, §6) | lattice |
| Associated-type ownership | `Contains` | traits |

Drawing them on one undifferentiated graph misrepresents the language. A class is not a
subtype in the lattice because it inherits, and `Dynamic` is not the lattice top. The
explorer therefore has modes (§5) and a persistent legend (§8).

## 2. Local hierarchy (declaration-page section)

A bounded neighbourhood, never the whole Universe:

```text
                 Object                          Object class
                    │                                 │
                    ▼                                 ▼
             MappedIterator ─ ─ metaclass ─ ─▶ MappedIterator class
               /         \
              ▼           ▼
       ChildIterator   …
```

- **Contents.** The ancestor chain to the root; the direct children (subclasses); the
  metaclass lane for the same nodes. Deeper descendants are behind an expand control.
- **Interaction.** Node labels are references (hover cards, click to navigate). Clicking a
  node selects it without leaving the page; `Open full hierarchy` goes to the explorer
  focused on that node (§4).
- **Rendering.** A lightweight SVG/CSS tree with fixed vertical spacing. It is computed from
  the symbol's own edges plus its ancestors' and children's, all present in the bundle. It
  **does not load React Flow or ELK**; the bounded size makes a simple layered layout
  sufficient (DS-I12). If a class has more than a threshold of direct children (default
  12), the section shows the first N and a link to the explorer.
- **Traits.** A trait page's hierarchy section shows `Refines` parents and `Refines`
  children; a conformers list is separate ("Implemented by", [05](05-declaration-pages.md) §10).

## 3. The metaclass lane

The metaclass tower is the thing most documentation tools cannot show and Telos should.
The lane is a second column in both the local hierarchy and the explorer's object-model
mode:

- Vertical `Inherits` edges within each lane.
- Horizontal dashed `MetaclassOf` edges between a class and its metaclass.
- `Object class → Class` at the top of the metaclass lane.
- Same-row alignment: a class and its metaclass share a row, so the parallel rule
  `(X class).superclass == (X.superclass) class` is visible as parallel columns.

The lane exists because the edges exist (C3 in [02](02-semantic-presentation-model.md)); if
a declaration kind has no published metaclass (OQ-5), it simply has no lane node.

## 4. Routes and URL state

| Route | Purpose |
|---|---|
| `/type-system` | explorer for the default package |
| `/packages/<package>/<version>/type-system` | explorer for a package in a collection |

The route is a first-class navigation entry beside **Overview** and **Modules**, labelled
**Type System** (not "Graph": the graph is the mechanism).

URL query state, all optional:

```text
?focus=<doc id>&mode=object|lattice|traits|combined
&rel=inherits,metaclass,conforms,refines
&pkg=<name>&module=<path>&kind=class,trait,data
&anc=1&desc=1&path=<doc id>
```

URL state is the source of truth for selection and filters: it makes views linkable and
survives reloads. Changing the selection uses `history.replaceState` for continuous
interaction and `pushState` for deliberate focus changes.

## 5. Modes

| Mode | Shows | Hides |
|---|---|---|
| **Object model** | classes, metaclasses, `Inherits`, `MetaclassOf`, `InstanceOf` | traits, lattice edges |
| **Type lattice** | the finite proper-type universe and `Subtypes` edges, `Any` top, `Never` bottom | classes' metaclasses, traits |
| **Traits** | traits, `Refines`, `ConformsTo`, associated types | metaclasses, lattice |
| **Combined** | everything, with the legend | nothing, but filters apply |

Mode switching preserves selection; switching to a mode where the selected node is absent
falls back to the nearest ancestor present and says so in a toast.

## 6. A finite definition of "the whole type system"

The explorer does not enumerate every formable type. Telos forms `List<Int>`, `A | B`,
`A & B`, `exact(x)`, function types, and generic applications without bound, so the type
space is infinite. The explorer shows the **declared and foundational semantic universe**:

- `Any`, `Never`, `Unit`, and other distinguished canonical types;
- declared type constructors: classes, data declarations (products and sums), traits, type
  aliases;
- metaclasses;
- associated-type declarations;
- the published relationships among those.

Applied or composite types appear in signatures and hover cards but are never permanent
graph nodes.

### 6.1 Lattice scope

The normative algebra gives `Never <: A` and `A <: Any` for proper types [R]; the explorer
displays these as a lattice with `Any` marked `top` and `Never` marked `bottom` (the
`lattice` field on graph nodes, [04](04-bundle-and-reference-index.md) §7). It does **not**
display `Dynamic` in the lattice. If shown at all, `Dynamic` is a separate node with
`lattice: outside`, a distinct edge style, and a legend entry "gradual boundary — not a
proper type". The compiler publishes this; the renderer never decides it (DS-I8).

`Subtypes` edges are published only between the finite universe's nodes and only the
**covering** relation (the transitive reduction), so the lattice stays readable. How the
compiler decides `Subtypes` for nominal declarations (class inheritance contributes
subtyping; conformance does not give a proper-type edge in this graph) is specified with the
compiler task D3; OQ-4 records that default.

> **Implementation status (2026-10-27).** `Subtypes` is emitted over published classes, traits and
> data: class inheritance is a cover, conformance is not an edge, parentless nodes sit under `Any`,
> leaves sit over `Never`, `Dynamic` has no edge (OQ-4 default, awaiting the type-system owner's
> confirmation that data and traits sit directly under `Any`). Type aliases get no edge: an alias
> adds no lattice element.

## 7. Node cards and progressive detail

Same card width for almost all nodes so ELK yields clean columns. Cards are compact and
kind-specific:

```text
┌ CLASS ───────────────────────┐   ┌ METACLASS ───────────────────┐
│ MappedIterator<I, U>         │   │ MappedIterator class         │
│ is Object                    │   │ is Object class              │
│ 3 storage · 2 instance       │   │ 1 method                     │
│ 1 class method               │   └──────────────────────────────┘
└──────────────────────────────┘
┌ TRAIT ───────────────────────┐   ┌ DATA · PRODUCT ──────────────┐
│ Iterator                     │   │ Interval<T>                  │
│ type Item                    │   │ 2 components                 │
│ 2 requirements               │   └──────────────────────────────┘
└──────────────────────────────┘
┌ TOP TYPE ────────────────────┐
│ Any                          │
│ proper-type lattice top      │
└──────────────────────────────┘
```

All numbers and one-line headlines come from the node's precomputed `counts` and `headline`
([04](04-bundle-and-reference-index.md) §7).

Three detail levels:

1. **Normal** — kind, name/generics, immediate relation, counts.
2. **Selected** — the node expands slightly to show the full declaration head, key
   conformances, a few key members, and `Open declaration`.
3. **Inspector** — a right-hand sheet (the existing `Sheet` primitive) shows the quick-look
   page: declaration head, storage, conformances, metaclass, and `Open API page`. It loads
   the full symbol on demand rather than carrying it in every node.

UML-style fully expanded bodies in every node are explicitly rejected: they stop being
readable at a few dozen declarations.

## 8. Edge grammar and legend

Do not use colour alone. Each relation has a distinct dash/weight *and* an icon in the
legend:

| Relation | Stroke |
|---|---|
| `Inherits` (class lane) | solid, arrowhead |
| `Inherits` (metaclass lane) | solid, arrowhead, lane background tint |
| `MetaclassOf` | dashed, horizontal, no arrowhead variation |
| `ConformsTo` | dotted |
| `Refines` | thick/double |
| `Contains` (associated ownership) | thin structural |
| `Subtypes` | solid with hollow arrowhead |

A persistent legend lists the relations present in the current mode with per-relation
toggles. Toggling an edge kind hides those edges and re-lays-out only if the node set
changes.

## 9. Interactions

- Search box (`/` or `⌘K` focuses): matches declaration names, qualified names, and kinds;
  choosing a result recentres and selects the node and updates the URL.
- Filters: package, module, kind, metaclasses on/off, traits on/off, conformance on/off.
- `Fit selection`, `Reset`, zoom, and a minimap for large graphs (React Flow's `MiniMap`
  and `Controls`).
- `Show ancestors`, `Show descendants`, and `Isolate path between two selected nodes` (the
  latter computes the shortest path over the currently visible edge kinds).
- Breadcrumb for the selected declaration with `Open declaration`.
- Focus follows keyboard: arrow keys move selection to parent/child/sibling in the current
  layout; `Enter` opens the inspector.
- Reduced motion disables animated viewport transitions.

## 10. Layout engine and rendering

- `@xyflow/react` for nodes, edges, viewport, minimap, and controls. React Flow is the
  current official package and deliberately ships no layout engine.
- `elkjs` with the layered algorithm for layout. ELK supports node dimensions known at
  layout time, ports (so inheritance, metaclass, and conformance edges attach on predictable
  sides), and sub-flow layout. Dagre and d3-hierarchy were considered; ELK is chosen for
  port and edge-routing control (OQ-7 allows reconsideration if the dependency footprint is
  unacceptable).
- Orientation: object-model mode is top-to-bottom, parents above children. The metaclass
  lane is a second layer partition with same-row alignment constraints (an ELK layer
  constraint per class/metaclass pair).
- Custom node types: `ClassNode`, `MetaclassNode`, `TraitNode`, `DataNode`,
  `FoundationNode`. Custom edge types for the relation strokes in §8.
- Ports: each node exposes named ports (`super`, `sub`, `meta`, `conforms`, `refines`) so
  ELK honours fixed port sides.

## 11. Performance and lazy loading

- **Route-split.** `@xyflow/react` and `elkjs` live in a dynamically imported chunk loaded
  only by the `type-system` route. The ordinary API page imports neither (DS-I12). A
  bundle-size gate in CI asserts the main entry chunk does not contain either library
  (AT-PERF-1).
- **Worker layout.** ELK runs in a Web Worker for graphs above a node threshold (measured,
  initial default 150 nodes); smaller graphs lay out on the main thread.
- **Layout cache.** Layout results are cached in `sessionStorage` keyed by a hash of
  `(node ids, edge ids, active relation filters, package selection, schema)`. Cache reads
  and writes are guarded by try/catch and the page works without it.
- **Determinism.** The bundle is deterministic; layout is client-side and derived only from
  the published graph (DS-I10). ELK is configured with a fixed `randomSeed` so the same
  graph lays out identically across loads.
- **Virtualisation.** React Flow's `onlyRenderVisibleElements` is on for graphs above a
  threshold; node components are memoised.
- **Graph chunk loading.** For large packages the graph data is a sibling file
  (`graph.json`) fetched by the route ([04](04-bundle-and-reference-index.md) §7), so the
  symbol pages never pay for it.

> **Implementation status (2026-10-27).** Shipped without React Flow, ELK or a worker (OQ-8: the
> packages could not be installed here). The explorer is `lib/graph.ts` (modes, relation kinds,
> neighbourhoods), `lib/graph-layout.ts` (deterministic layered layout, 0.4 to 2.9 ms on the real
> graphs, so no worker or cache) and `components/docs/type-system.tsx` (SVG, pan and zoom, search,
> inspector, arrow-key navigation). It is a lazy chunk, so the entry bundle has no graph code.
> There is no minimap or edge routing around nodes. An unfocused graph over 60 nodes focuses its
> busiest non-foundation node, because the full object graph is ~18,000 px wide.

## 12. No-JavaScript and fallback

The explorer requires JavaScript. The declaration page's local hierarchy renders as plain
nested lists in the static HTML path (task D5), so hierarchy information survives without
the graph. The explorer shows an explanatory empty state when the bundle has no graph
section.

## 13. Data prerequisites (compiler)

The explorer needs, from the compiler (Slice D of [09](09-implementation-plan.md)):

1. `Metaclass` symbols and `MetaclassOf`/`InstanceOf`/metaclass `Inherits` edges;
2. `Subtypes` covering edges for the finite universe, with `Any`/`Never` flagged and
   `Dynamic` outside;
3. trait `Refines` and `ConformsTo` edges (the latter exists);
4. node `counts` and `headline`, computed in the bundle from members.

If any of these is absent for a package, the corresponding mode shows an informative
empty state rather than inferring edges (DS-I9).
