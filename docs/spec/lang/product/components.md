# Product components, logical slots, and projection

Status: **authoritative for Telos NEXT**, ratified 2026-11-29; amended 2026-11-30.

## 1. Logical backing slots

Every structural component has exactly one immutable **logical backing slot**.

For a component conventionally named `x`, its slot is spelled `_x` in
owner-authorized contexts. This field-looking syntax is a convenience for direct
structural access; the slot is not a class field, is not independently mutable, and
does not create state beyond the component itself.

```telos
data Point(_ x: Float, _ y: Float)
```

has two structural components and two logical slots, `_x` and `_y`.

Physical storage is not specified by logical-slot spelling.

## 2. Synthesized getters

A projected component synthesizes an ordinary **final** getter whose result is the
corresponding logical slot.

Conceptually:

```telos
data Point(_ x: Float)
```

provides behavior equivalent to:

```telos
final x -> Float = _x
```

The getter is real behavior: ordinary sends and exact/bound method references use
the normal callable model. Because the synthesized getter is final, an optimizer may
devirtualize it to direct slot projection without preserving an open dispatch point.

Structural component identity does not depend on getter identity.

The compiler's canonical structural identity is `DataComponentId`. A synthesized
getter has its own ordinary `CallableId` and retains projection provenance to
the represented component. A logical component itself is structural authority,
not an associated callable member.

When a projected component has a synthesized getter, ordinary owner code should
prefer that property surface (`name` or `self.name`) over direct `_name` slot
access. Direct slot spelling primarily communicates slot-only state or deliberate
structural access. Initialization may use a synthesized getter on partial `self`
only under the definite-initialization rule in
[initialization.md](initialization.md#5-partial-self).

## 3. Slot-only hidden components

A declaration whose binding is itself slot-shaped requests no getter:

```telos
data Artifact(
  _ path: Path,
  _digest: Digest,
)
```

`_digest` is:

- structural;
- immutable;
- part of exactness, equality, hashing, and complete product identity;
- directly addressable as `_digest` by owner-authorized implementation code;
- not projected by a synthesized `digest` getter;
- not available through product decomposition.

Slot-only state is therefore hidden structural state, not nonstructural state.

## 4. Constructor addressing is independent

In an ordered header, a slot-only binding remains a constructor component.

```telos
data Artifact(
  _ path: Path,
  _digest: Digest,
)
```

uses a labeled constructor input `digest:` for the slot-only component.

To keep a slot-only input positional, write the positional marker separately:

```telos
data Artifact(
  _ path: Path,
  _ _digest: Digest,
)
```

The two underscores have distinct roles: the first selects the positional lane;
the second is the logical slot binding.

Getter absence never implies constructor absence.

## 5. Property-oriented component shorthand

Product components may use property-style shorthand:

```text
[getter-visibility] [positional-marker] name [via slot] : Type [= default]
```

For example:

```telos
data BuildArtifact internal(
  _ source: Path
  internal _ generation via _generation: Int
  package _ flags via _: BuildFlags = Default
  module target: Target
  private digest: Digest = computeDigest()
)
```

This still declares one structural component per line.

- `internal _ generation via _generation: Int` declares a positional constructor
  component, logical slot `_generation`, and final `internal generation` getter.
- `package _ flags via _: BuildFlags` uses the inferred conventional slot
  `_flags`.
- `module target: Target` uses labeled constructor input `target:`, inferred
  slot `_target`, and a final module-visible getter.
- `private digest: Digest` analogously synthesizes a private final getter.

Omitting `via` and writing `via _` both select the conventional `_name` slot.
An explicit `via _slot` chooses the logical slot spelling.

`via` never introduces a second component or second storage location. It is valid
only for a declaration that requests a getter; a slot-only declaration already names
its logical slot.

## 6. Projection visibility

Getter visibility is independent of primary-constructor visibility.

For ordered products, projection visibility must monotonically narrow from left to
right according to accessibility-set inclusion:

```text
unmodified/Public < internal < package < module < private < slot-only
```

Here `a < b` means every viewer admitted by `b` is also admitted by `a`, while
`b` may admit fewer viewers.

The rule is semantic, not merely lexical:

```text
viewers(component[i+1]) subset-of viewers(component[i])
```

for adjacent ordered projected coordinates, with slot-only state as the terminal
projection level.

This guarantees that every authority observes a prefix rather than an ordered
product with holes. Once an ordered component is slot-only, no later structural
component may synthesize a getter.

Unordered products have keyed identity and therefore impose no monotonic visibility
ordering; a viewer may observe an authority-filtered subset of keys.

## 7. Visibility words and external labels

Within product component parameter grammar, visibility words occupy the leading
visibility position and are not admissible as bare external labels there.

At minimum this applies to:

```text
internal
package
module
private
```

This prevents a declaration such as `internal value: T` from being ambiguous
between getter visibility and an external label. An identifier-escaping facility, if
defined elsewhere, may provide an explicit escape.

`via` is contextual only in the post-binding slot-selection position.

## Normative invariants

| ID | Requirement |
|---|---|
| `DATA-SLOT-ONE` | Every component has exactly one immutable logical backing slot. |
| `DATA-SLOT-NOT-FIELD` | Logical slots are not independent class fields or extra state. |
| `DATA-GETTER-FINAL` | Synthesized component getters are final faithful projections. |
| `DATA-SLOT-ONLY` | A slot-shaped component synthesizes no getter. |
| `DATA-SLOT-STRUCTURAL` | Slot-only components remain complete structural state. |
| `DATA-CTOR-PROJECTION-INDEPENDENT` | Getter visibility/absence does not determine constructor participation. |
| `DATA-VIA-SUGAR` | `via` selects the one logical slot and adds no state. |
| `DATA-ORDERED-PROJECTION-MONOTONE` | Ordered projection authority only narrows left-to-right. |
| `DATA-ROW-PROJECTION-KEYED` | Unordered projection authority is independent per key. |
