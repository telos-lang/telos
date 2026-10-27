# 04 — Bundle and reference index

`telos-doc-site/src/bundle.rs` projects `PRESENTATION` into the `ApiDocBundle` JSON that
`apps/telos-docs` validates with zod. This document specifies **bundle schema 2**, the
reference index, doc ids, external-reference handling, the derived relationship indexes,
the graph section, and collection behaviour. It closes D2 (data half), D9, and D10 from
[01](01-current-state-baseline.md).

The bundle remains a **finished, renderer-ready view**: the renderer never inspects source
or resolves names (the contract already stated at the top of `bundle.rs` [V]). This
program makes that sentence true for types, not only for declaration links.

## 1. Schema version

`BUNDLE_SCHEMA` (Rust) and `SUPPORTED_SCHEMA` (TypeScript) move from `1` to `2`. There is
no dual reader: `parseBundle` already fails loudly on a version mismatch [V], and that
behaviour is retained. `COLLECTION_SCHEMA` moves with it because a collection embeds
bundles. Fixtures under `apps/telos-docs/fixtures/` are regenerated, not hand-edited
(task B1).

## 2. Doc ids

A **doc id** is the string that addresses an entity in routes, anchors, search, and graph
nodes. It is a pure function of the target, computed only in the bundle projection.

| Target | Doc id | Example |
|---|---|---|
| `Declaration` in the bundle's package | dotted module path + name (unchanged) | `collections.iteration.MappedIterator` |
| `Metaclass(d)` | declaration id + `:class` | `collections.iteration.MappedIterator:class` |
| `Declaration` in another package | `<project>::<dotted>` | `universe::object.object.Object` |
| Member (any) | owner doc id + `#` + anchor | `collections.iteration.MappedIterator#_upstream:field` |
| `TypeParameter` | owner doc id + `#` + `tp:` + name | `collections.iteration.MappedIterator#tp:I` |
| `AssociatedType` | trait doc id + `#` + `<name>:assoc` | `collections.iteration.Iterator#Item:assoc` |
| `Foundation` | `foundation::<name>` | `foundation::Any` |

- `:class` is unambiguous because `class` is a keyword and cannot be a declaration name [R];
  task A8 checks the lexer keyword set and adds a test.
- Module and project components are percent-encoded when placed in URLs by the router, not
  in the id.
- Anchors keep the contract in [02](02-semantic-presentation-model.md) §5 (M5).

## 3. `referenceIndex`

Hover cards must not require every full record to be in memory (the brief's point). The
bundle publishes a flat index keyed by doc id covering every entity a signature token can
reference.

```ts
const referenceSchema = z.object({
  id: z.string(),
  package: z.string(),             // defining package name
  version: z.string(),             // defining package version
  displayName: z.string(),
  qualifiedName: z.string(),
  kind: referenceKindSchema,       // class | metaclass | trait | data | alias | function | constant
                                   // | field | component | variant | method | associatedType
                                   // | typeParameter | kind | foundation | module
  state: z.enum(["local", "collection", "external"]),
  summary: z.string().optional(),
  compactSignature: z.array(elementSchema).optional(),
  relationLine: z.string().optional(),   // one important relationship, preformatted by the bundle
  mutability: z.enum(["mutable", "immutable"]).optional(),
  provenance: provenanceSchema.optional(),
});
```

Resolution states (DS-I7):

| `state` | Meaning | Hover content | Click |
|---|---|---|---|
| `local` | defined in this bundle | full preview | navigate |
| `collection` | defined in another bundle of the loaded collection | full preview, package named | navigate to `/packages/<p>/<v>/api/<id>` |
| `external` | identity known, definition not loaded | kind, names, "Definition is provided by package `<p>`." | no navigation; show qualified name |

The index is built from the section's `references` table plus the bundle's own symbols
and members. For `local` and `collection` entries, `summary` and `compactSignature` are
copied from the defining symbol (summary only; never the body); for `external` entries they
are absent. Entries are sorted by id (DS-I10).

`relationLine` is a single human string produced by the bundle from edges, for example
`Conforms to Iterator` or `Subclass of Collection`. It is optional and capped, so a hover
card shows exactly "one important relationship line" and nothing more.

## 4. Signature elements in the bundle

The JSON element mirrors the wire element ([03](03-signature-presentation.md) §3):

```ts
const elementSchema = z.discriminatedUnion("t", [
  z.object({ t: z.literal("tok"), role: tokenRoleSchema, text: z.string(), ref: z.string().optional() }),
  z.object({ t: z.literal("gs"), role: groupRoleSchema }),
  z.object({ t: z.literal("ge") }),
  z.object({ t: z.literal("br"), flat: z.string() }),
]);
```

`ref` is a doc id that is guaranteed present in `referenceIndex` (validated by
`parseBundle`). The previous behaviour of deleting an unknown `target` in `parseBundle`
("degrade gracefully to unlinked text") is **removed**: an unknown `ref` is now an error,
because the bundle projection guarantees every reference has an index entry, at worst
`external`.

The class-side qualifier `Self.` is not in the bundle; it is added by the renderer
([03](03-signature-presentation.md) §7). The bundle supplies `dispatchSide` on members and
the page context supplies the rest.

> **Implementation status (2026-10-27).** The shipped span is the flat shape
> `{kind, text, group?, target?, ref?}`, not the `tok/gs/ge/br` union above. Layout structure is kept
> as three extra kinds: `groupStart` (with `group`, the role in `wrap.ts` spelling), `groupEnd`, and
> `break` (`text` is the flat form), so the renderer wraps with `wrap.ts` at its measured width.
> Consumers that only join `text` still read a correct flat signature. The union remains the
> target if a second renderer needs it. Members also carry `mutability` and `typeProvenance`
> (stored fields), which the renderer reads and never infers.

## 5. Symbols and members in the bundle

```ts
const symbolSchema = z.object({
  id: z.string(), module: z.array(z.string()), name: z.string(),
  kind: z.enum(["module","class","metaclass","trait","data","typeAlias","function","constant"]),
  shape: shapeSchema,                  // see below
  signature: z.array(elementSchema),   // the header
  summary, body, deprecated, examples, seeAlso, source,
  members: z.array(memberSchema),
  relationships: z.array(relationshipSchema),   // edges incident to this symbol
  // derived indexes, all computed from edges (DS-I3):
  superclass: refSchema.optional(),
  subclasses: z.array(refSchema),
  conformances: z.array(refSchema),
  implementedBy: z.array(refSchema),
  metaclass: refSchema.optional(),
});

const shapeSchema = z.discriminatedUnion("form", [
  z.object({ form: z.literal("class"), superclassOrigin: z.enum(["explicit","implicitObject","root"]) }),
  z.object({ form: z.literal("metaclass"), instanceClass: refSchema }),
  z.object({ form: z.literal("dataProduct") }),
  z.object({ form: z.literal("dataSum") }),
  z.object({ form: z.literal("trait") }),
  z.object({ form: z.literal("typeAlias") }), z.object({ form: z.literal("function") }),
  z.object({ form: z.literal("constant") }),  z.object({ form: z.literal("module") }),
]);

const memberSchema = z.object({
  anchor: z.string(), name: z.string(),
  kind: z.enum(["instanceField","classField","dataComponent","variant","variantField",
                "constructor","method","operator","property","associatedType","typeMember","staticCase"]),
  dispatchSide: z.enum(["instance","class"]).optional(),
  mutability: z.enum(["mutable","immutable"]).optional(),
  signature: z.array(elementSchema),
  provenance: provenanceSchema.optional(),
  deprecated: z.string().optional(),
  flags: z.array(z.enum(["abstract","final","native","primitive"])).default([]),
  summary, body, params, returns,
});
```

The old `group` field on members is **removed**: grouping is derived by the renderer from
`kind` and `dispatchSide` (a constructor is `kind: constructor`, an instance method is
`kind: method, dispatchSide: instance`), so there is no second taxonomy to keep in step.

`summary` becomes `string | undefined` rather than `default("")`, so "no documentation"
is distinguishable from "empty summary" ([05](05-declaration-pages.md) §9, density rules).

### 5.1 Metaclass pages

For every `Metaclass` symbol, the projection constructs `members` by selecting the instance
class's members with `dispatchSide == class` (rule C2 in
[02](02-semantic-presentation-model.md)), re-anchoring them as members of the metaclass
page while keeping their doc ids stable. A class-side member therefore has two page
locations (the class page section "Class methods" and the metaclass page), but one
identity. The canonical home for `#member` deep links is the metaclass page; the class page
section links there with "Defined on `MappedIterator class`".

### 5.2 Data pages

`dataProduct` members are `dataComponent`s; `dataSum` members are `variant`s with nested
`variantField`s. The header signature already contains them
([03](03-signature-presentation.md) §6.3–§6.4); the members list carries the documentation.

## 6. Derived relationship indexes

All of `superclass`, `subclasses`, `conformances`, `implementedBy`, and `metaclass` are
computed in the bundle projection from `relationships`, by a single function
`derive_indexes(&[Relationship]) -> Indexes`. There is no second code path that reads
`PortableApiSymbol::superclass` because that field no longer exists (G1). The inverse maps
that `generate_bundle_from_api_surface` already builds (`subclasses_by_superclass`,
conformers) generalise to all kinds.

Sorting and dedup are canonical so output is byte-stable (DS-I10).

## 7. The graph section

The bundle's top-level `relationships` array already exists [V]. It becomes the graph
authority for the explorer and is extended with node metadata so the client needs no symbol
lookups to draw a node.

```ts
const graphSchema = z.object({
  nodes: z.array(z.object({
    id: z.string(),
    kind: referenceKindSchema,
    displayName: z.string(), qualifiedName: z.string(),
    module: z.array(z.string()).optional(),
    package: z.string(),
    counts: z.object({ storage: z.number(), instanceMethods: z.number(), classMethods: z.number(),
                       components: z.number(), variants: z.number(), requirements: z.number() }).partial(),
    headline: z.string().optional(),         // "is Object", "type Item", "data · product"
    lattice: z.enum(["top","bottom","inside","outside"]).optional(),
  })),
  edges: z.array(relationshipSchema),
  modes: z.array(z.enum(["object","lattice","traits","combined"])),
});
```

- **Scope.** Nodes are the finite declared-and-foundational universe: classes, metaclasses,
  data declarations, traits, aliases of those, associated types, and the foundation types
  — not every instantiable type (explorer scope, [06](06-hierarchy-and-type-system-explorer.md) §6).
- `counts` and `headline` are computed in the projection so nodes stay compact in the
  graph and the full record loads on selection (the inspector fetches the symbol).
- `lattice` is `top` for `Any`, `bottom` for `Never`, `inside` for ordinary proper types,
  and `outside` for `Dynamic` (DS-I8). It is data the compiler published, not a
  renderer rule.
- The graph is a **section of the bundle** for small packages. For packages where it would
  dominate the payload, the projection can write it as a sibling file
  (`graph.json`) referenced by the bundle; the threshold and the file layout are decided in
  task E1 so the client can lazy-load the graph chunk with the route.

> **Implementation status (2026-10-27).** The graph is a section of the bundle; no `graph.json`
> sibling is written. Measured on the Universe: bundle 7.9 MB (337 KB gzip), `graph` 214 KB (2.7%),
> 377 nodes, 1035 edges. `lattice` is published for classes, traits and data (`inside`) and for
> the `Any` (`top`), `Never` (`bottom`) and `Dynamic` (`outside`) foundation nodes; aliases and
> metaclasses carry none. Metaclass symbols are bundle symbols with kind `metaclass` and id `X:class`.

## 8. Cross-package behaviour (closes D9)

`format_api_tokens` currently filters `target` against the set of bundle-resolvable ids and
drops the rest [V]. The new projection never drops: every `reference` in a signature
produces a `referenceIndex` entry. Resolution is decided like this:

1. defined in this bundle → `local`;
2. defined in another bundle supplied to the same `collect` call (the `DocumentationCollection`
   case from ARTF004.C2) → `collection`;
3. otherwise → `external`, with the stored `displayName` / `qualifiedName` /
   `kind` and the defining project (from the target's `StableProjectRef`).

For collections, doc ids from other packages use the `<project>::<dotted>` form (§2) so a
symbol id is globally unambiguous even when two packages declare the same module path. The
React collection parser's global `allIds` set (it already unions ids across packages [V]) is
replaced by the shared `referenceIndex` union.

This also closes the C2 note in ARTF004 that "cross-package symbol references are not yet
encoded by `ApiDocBundle`": the reference model is that encoding.

## 9. Search documents

Search remains Pagefind-driven for the static site and `cmdk`-driven in the app
([07](07-frontend-architecture.md) §7). The bundle adds a `searchDocuments` projection so
the app search does not re-derive names from signatures:

```ts
{ id, kind, displayName, qualifiedName, module, memberOf?, summary?, tokens: string[] }
```

`tokens` holds the searchable names (declaration, members, associated types, variants,
type parameters). Query operators (`kind:trait`, `module:collections.iteration`) are
interpreted client-side over this array. Producing it in the bundle keeps search
vocabulary identical to link vocabulary.

## 10. Determinism and limits

- Every array in the bundle is sorted by a documented key (id, then anchor); object keys
  are emitted in a fixed order, as the current `json!` assembly already does.
- The existing `limits.rs` caps (symbols, members, bytes) gain caps for reference-index
  size and graph nodes/edges. Exceeding a cap is an error naming the limit, never a
  silent truncation.
- The bundle remains source-free (`TLD-I1`, `TLD-I8`): `source` stays a path and line only.

## 11. What `bundle.rs` loses

| Removed | Replaced by |
|---|---|
| `resolvable: &BTreeSet<&str>` filter in `format_api_tokens` | reference-index construction with three resolution states |
| per-kind string mapping `symbol_kind_name`, `member_group_and_kind_api` | `kind`/`dispatchSide` projection |
| `identifier(&path.join("."))` placeholder signatures for record-only symbols | signatures always come from the section; record-only symbols (documentation without semantic surface) get a declaration-form header from the shape |
| ad hoc `subclasses_by_superclass` | `derive_indexes` |

The record-only fallback path (symbols that exist only as documentation records, used when
no API surface was published) is kept for artifacts without an API surface, but it emits
the same element schema with a minimal header so the renderer has one path.
