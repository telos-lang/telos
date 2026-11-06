# Ellipsis

Status: ratified within the future proposal on 2026-11-05. Proposes converting
the `Ellipsis` singleton class (`packages/universe/src/object/ellipsis.telos`)
to nullary `data`.

## The type

```telos
/// The value of the expression `...`.
data Ellipsis()

impl Ellipsis {
  toString -> String = "..."
  toRepr   -> String = "..."
}
```

A nullary `data` type has exactly one semantic value per exact applied type
([data-objects.md](../../specs/objects/data-objects.md), Nullary Data
Objects), so `... === Ellipsis()` holds by structural `===`. `==` and `hash`
are derived, and the hash is constant. `data` is non-inheritable, so the old
`@sealed` is redundant.

## Rules

- **ELL-VALUE-ONLY.** Only the expression `...` evaluates to `Ellipsis()`.
  Two other spellings are not reified as it:

  | Spelling | Meaning | Reified as |
  |---|---|---|
  | `#route(_, ...)` | selector-pattern metasyntax | the pattern's own `data` cases (selectors.md) |
  | `(...)`, `Pack<...>` | contextual type-level ellipsis | type forms (reified-types.md) |

- **ELL-NULLARY-DATA.** `Ellipsis` is a nullary `data` type, not a class and
  not an `object`. It has no state and no identity need, so an `object`
  declaration is the wrong contract. The following are removed:
  - `Ellipsis.instance`, `Ellipsis.create` and `Ellipsis.call`;
  - the lowercase `ellipsis` global;
  - the hand-written `==`, `hash`, `toString` and `toRepr` bodies;
  - the lazy `_instance` slot.
- **ELL-NO-ROOT.** `SemanticRoots.ellipsis` and its GC root are removed. The
  expression `...` still lowers to `GetEllipsis` (opcode 71), kept for
  artifact V1 compatibility. The opcode now pushes the canonical `Ellipsis()`
  value, not a bootstrap-published root.

## To verify before implementation

1. The constant pool and `.telosc` capture can represent a nullary `data`
   constant. `telos-core/src/artifact/capture.rs` rejects some constants as
   non-portable.
2. An explicit `impl` overrides derived `toString` and `toRepr`.
3. A plain (non-`native`) `data Ellipsis()` needs no `UniverseKey` entry, as
   `Ordering` does.

## Migration

- `relations_sameness_matches_understands.telos` changes
  `... === Ellipsis.instance` to `... === Ellipsis()`.
- `packages/universe/docs/module-map.md` drops the `ellipsis` export.

## Invariants

| ID | Statement |
|---|---|
| ELL-VALUE-ONLY | only the expression `...` evaluates to `Ellipsis()` |
| ELL-NULLARY-DATA | `Ellipsis` is nullary `data`; no instance, call or global |
| ELL-NO-ROOT | no VM semantic root for `Ellipsis` |
