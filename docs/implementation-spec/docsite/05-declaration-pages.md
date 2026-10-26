# 05 — Declaration pages

This document specifies what a symbol page shows and how: the declaration shell, the class,
data-product, and data-sum shapes, semantic references and hover cards, the page
information architecture, navigation, and density rules. It consumes the data defined in
[02](02-semantic-presentation-model.md)–[04](04-bundle-and-reference-index.md) and closes
D2, D5, D8, D11, and D13 in [01](01-current-state-baseline.md).

## 1. Principle

> The declaration is the primary unit of presentation. It reads like navigable Telos
> source, and every semantically meaningful name in it is an interactive reference.

Two rules follow. **The declaration says what the thing is**: superclass, generics,
storage, components, variants. **Relationships that are not declaration syntax**
(metaclass, conformances, hierarchy position) live in a subordinate strip beneath it.
Chrome that is not Telos syntax (`STORAGE`, kind badges) is visually outside the token flow
(DS-I11).

## 2. The `DeclarationShell`

A structured renderer for a compiler-provided shape — not a generic code block. It owns:

1. the **header signature** (class line, `data` head, trait head);
2. the **body slot** for shape-specific continuation (storage, components, variants);
3. wrapping behaviour (§8);
4. the reference/hover wiring (§5).

```text
┌───────────────────────────────────────────────────────────────┐
│ class MappedIterator<I: Type, U: Type> is Object              │
│                                                               │
│ STORAGE                                                       │
│   mut _upstream: I                                            │
│   mut _mapper: (<I as Iterator>::Item) -> U                   │
│       _done: Bool                                             │
└───────────────────────────────────────────────────────────────┘
```

No fake braces surround the storage rows. Braces would imply the card is the complete class
body while methods render in later sections. `STORAGE` is a small muted label above the rows,
rendered in the UI font, not the code font.

### 2.1 Mutability display

The syntax is Telos-correct: `mut _x: T` for mutable, bare `_x: T` for immutable. Because a
bare name is visually under-weighted next to `mut`, the shell aligns the name column so
`_done` sits beneath `_upstream`, not beneath `mut`. The explicit
`mutable`/`immutable instance field` wording lives in the member's hover card, not in the
row.

## 3. Class pages

### 3.1 Header and storage

- Header: always `class Name<…> is Super` except the root `Object` (`class Object`).
  `Extends:` is deleted outright from both symbol routes.
- Storage rows come from members of kind `instanceField`, in declaration order.
  `classField` storage renders on the **metaclass** page, under the same `STORAGE` label.
- A documented field shows its summary beneath its row, indented and muted. An undocumented
  field shows nothing.

### 3.2 Relationship strip

A compact two-column definition list under the shell, visually subordinate:

```text
Conforms to   Iterator
Metaclass     MappedIterator class
Hierarchy     Object › MappedIterator                     View →
```

- Rows appear only when nonempty (no `Conforms to` row for a class with no conformances).
- `Conforms to` lists each trait as a reference; more than five collapse behind a count.
- `Hierarchy` is the ancestor chain as references with the page's class last; `View →`
  opens the local hierarchy section ([06](06-hierarchy-and-type-system-explorer.md) §2).
- Subclasses are **not** in the strip; they live in the hierarchy section.

### 3.3 Method sections

Sections appear only when nonempty, in this order:

1. **Constructors** — members of kind `constructor`.
2. **Instance methods** — `method`/`operator`, `dispatchSide: instance`.
3. **Class methods** — `method`/`operator`, `dispatchSide: class`, with the sub-heading
   `Defined on <MappedIterator class>` linking the metaclass page.
4. **Static members** — class-side callables of declarations that have no published
   metaclass (OQ-5 default), under the same rules.

Class-side signatures render with `Self.` (rendered context, [03](03-signature-presentation.md) §7):

```text
Constructors
  Self.new(
    _: I,
    _: (<I as Iterator>::Item) -> U
  ) -> Self
    where I |= Iterator
```

Per-member `INSTANCE`/`CLASS`/`METHOD`/`FIELD` badges are removed (§9).

## 4. Metaclass pages

```text
collections.iteration / MappedIterator / class

METACLASS
MappedIterator class

Class object of   MappedIterator
Superclass        Object class
Instance of       Metaclass
```

- Header: no declaration line is invented. A metaclass is not user-declared syntax, so its
  shell shows the metaclass name as the page heading and the relation rows above, with no
  fake `class … is …` header (DS-I11). `MappedIterator class` is the reference display name
  ([02](02-semantic-presentation-model.md) R2).
- `STORAGE`: class fields (`mut count: Int`).
- `Methods`: class-side members **without** `Self.`.
- `Superclass` links the parent metaclass; for `Object class` it links `Class`.
- `Instance of` appears only if `InstanceOf` was published (C4).

## 5. Semantic references and hover cards

Every token with a reference renders through one component. Behaviour:

- **Click or Enter** navigates to the resolved target (`local`/`collection`) or, for
  `external`, opens the preview as a persistent popover with the qualified name.
- **Hover / keyboard focus / long-press** opens a hover card after a short delay. It is the
  shadcn **Hover Card** primitive (Radix `@radix-ui/react-hover-card`), which supports focus
  and touch as well as pointer; an explicit **Popover** serves surfaces that need persistent
  controls (graph inspector, `external` references).
- **Binders** (`I`, `U`) scroll to and flash the matching entry in the generic-parameter
  group on the same page rather than leaving it.
- **Declarations on their own page** (`Declaration` role at the page head) are not
  interactive.

### 5.1 Hover-card content

Compact and bounded. Nothing in it is the full body:

| Field | Source |
|---|---|
| kind (upper-case label) | `referenceIndex.kind` |
| display name | `displayName` |
| qualified name | `qualifiedName` |
| package/version, when not the current package | `package`, `version` |
| compact declaration signature | `compactSignature` |
| one-paragraph summary | `summary` |
| one relationship line | `relationLine` |
| actions: `Open definition`, optionally `View hierarchy` | state-dependent |

Per kind, the card adds exactly one extra fact:

| Kind | Extra |
|---|---|
| class | `Implicit superclass` or `Declared superclass`; "Root of the ordinary object hierarchy." for `Object` |
| trait | associated types (`associated type Item`) |
| field | `Mutable instance field` / `Immutable instance field`; type provenance |
| data component | `Immutable component` |
| type parameter | its kind and constraints that mention it |
| external | "Definition is provided by package `<p>`." |

### 5.2 Required interactive atoms

On the `MappedIterator` page each of these is independently interactive (acceptance
AT-REF-1): `Object`, `Iterator`, `Item`, `I`, `U`, `_upstream`, `MappedIterator class`.

## 6. Data pages

### 6.1 Product

```text
data Interval<T: Type>(
  _ lower: Bound<T>
  _ upper: Bound<T>
)
```

The shell renders the one-stream header ([03](03-signature-presentation.md) §6.3); components
appear inside it, not under a "Fields" heading. Each component name is a `DataComponent`
anchor. A separate **Components** section lists only components that have documentation;
the shell already shows the shape of undocumented ones. Comma policy follows the canonical
formatter; the renderer does not choose it (OQ-6).

Components are never badged "FIELD" and are never labelled `let`/`mut` (they are immutable
by ADR-0080).

### 6.2 Sum

```text
data IntervalRelation<T: Type> {
  BothEmpty
  LeftEmpty(_: Interval<T>)
  RightEmpty(_: Interval<T>)
  …
}
```

- Variants appear in the shell immediately. Each variant name is a `Variant` anchor and each
  labelled payload field a `VariantField` anchor.
- A sum with many variants shows the first N (default 8) and a `… 21 more variants`
  control that expands in place. The count is computed from `Variant` groups
  ([03](03-signature-presentation.md) §5.2).
- A **Variants** section below gives full per-variant documentation for documented variants.

### 6.3 Methods on data

`Instance methods` and `Class methods`/`Static members` follow §3.3.

## 7. Type provenance in previews

For a field, component, or variant field with `type_provenance` other than `Declared`, the
hover card for the member and for its row shows the provenance beneath the type:
`Compiler inferred`, `Trusted native`, `Generated`, `Dynamic`. The row itself never changes
spelling. For `mut _mapper` — declared without an annotation in the Universe source [V] —
the type shown is the compiler-inferred one and the card says so, instead of presenting an
inferred type as author-written.

## 8. Wrapping

Wrapping is a renderer concern driven by group structure ([03](03-signature-presentation.md) §5).
Rules:

- A signature that fits in the container renders on one line.
- Otherwise the outermost group whose `Break`s can reduce width breaks first; children are
  re-tried flat before breaking.
- A `WhereClause` breaks onto its own line indented one level; once broken, one constraint
  per line.
- Wrapping is recomputed on container resize (ResizeObserver), not computed at build time.
- Horizontal scroll is the last resort for a single unbreakable token, never the default for
  long signatures (the current `overflow-x-auto whitespace-pre` behaviour).

## 9. Density and badge rules

| Today | Rule |
|---|---|
| `Undocumented.` under every undocumented member | Remove. Undocumented members render the signature only. |
| `Undocumented.` for an undocumented declaration | One restrained empty state: "No documentation has been written for this declaration." |
| `INSTANCE`/`CLASS`/`METHOD`/`FIELD` badges | Remove: the section heading and the signature already say it. |
| Badge vocabulary | Allowed only for non-obvious facts: `deprecated`, `primitive`, `native`, `abstract`, `final`, `inferred` (when the displayed type was inferred). |
| Heavy `py-4` row separators | Lighter separators and tighter spacing; the declaration dominates, not missing prose. |

Redundancy test used in review: if a fact is stated by the section heading, the syntax, or
the page title, a badge may not repeat it.

## 10. Page information architecture

```text
Breadcrumb            module path / Name
Kind label            CLASS | METACLASS | TRAIT | DATA · PRODUCT | DATA · SUM | …
Title                 Name
Declaration shell     (§2–§4, §6)
Relationship strip    (classes, §3.2)
Summary and body      documentation, or the single empty state
Constructors / Instance methods / Class methods / Static members
Components | Variants (documented ones only)
Hierarchy             local hierarchy ([06])
Conformances          only when nonempty
Implemented by        traits only, when nonempty
Examples
See also
Source
```

### 10.1 Right-hand TOC

The existing `PageToc` rail is kept but becomes shape-aware and omits sections that do not
exist:

| Shape | Entries |
|---|---|
| class | Overview, Storage, Constructors, Instance methods, Class methods, Hierarchy, Conformances, Examples, See also |
| metaclass | Overview, Storage, Methods, Hierarchy |
| data product | Overview, Components, Methods, Conformances, Examples |
| data sum | Overview, Variants, Methods, Conformances, Examples |
| trait | Overview, Associated types, Requirements, Implemented by, Examples |

## 11. Navigation sidebar (closes D13)

Replace the flat upper-case module list with a real module tree:

```text
collections
  iteration
    Iterable
    Iterator
    MappedIterator
  array
    Array
```

- Collapsible branches; the active module's branch and active symbol are expanded and
  selected on load.
- Symbols show a small kind icon, not an uppercase badge; no all-caps except tiny category
  labels.
- A filter box narrows the tree; the active branch stays visible.
- Virtualised when the Universe-scale tree exceeds a threshold (set during task C4 from a
  measured render time on the Universe bundle, not guessed).
- Keyboard: arrow keys move, `→`/`←` expand/collapse, `Enter` opens.

The package header gains **Overview**, **Modules**, and **Type System**
([06](06-hierarchy-and-type-system-explorer.md)).

## 12. Search

Search results reuse the hover-card summary (`compactSignature`, `summary`) so one
vocabulary serves links, popovers, and search. Query operators and indexing are in
[04](04-bundle-and-reference-index.md) §9 and [07](07-frontend-architecture.md) §7.

## 13. Accessibility

- References are real links or buttons, focusable, with a visible focus ring.
- The hover card is also reachable by keyboard focus; `Escape` dismisses; it does not trap
  focus.
- Colour never carries meaning alone: `mut` is a word, kind is a label.
- All syntax colours meet WCAG AA contrast against the code background in both themes
  (checked by the contrast test in AT-UI-3).
- Reduced-motion users get no binder flash animation.

## 14. Concrete pages

The three canonical examples the redesign is judged against:

**`MappedIterator`** — class shell with `is Object`, three storage rows, relationship strip
(`Conforms to Iterator`, `Metaclass MappedIterator class`, `Hierarchy Object › MappedIterator`),
a `Constructors` section with the wrapped `Self.new(...)`, instance methods, and a local
hierarchy with the metaclass lane.

**`Interval`** — product `data` with components inside the shell; hovering `Bound` shows
its declaration card; hovering `lower` shows `DATA COMPONENT`, `Interval.lower`,
`lower: Bound<T>`, `Immutable component`.

**`IntervalRelation`** — sum `data` with variants inside the shell, each variant an anchor,
every payload type a reference.
