# Recognized products: `Tuple`, `Record`, `Pack`

Status: ratified within the future proposal, revised 2026-11-06. Extends
[class-tower.md](../../spec/lang/objects/class-tower.md). Proposes amendments to TDR-0080 §1 and
`docs/specs/objects/traits.md` if adopted.

These three are `data` declarations owned by `universe`. "Anonymous" is not a
category: the compiler recognizes these owners and gives them syntax and typing
privileges.

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

Recognition as `Tuple`, `Record`, `Pack`, or compiler-derived `Product` is not
itself authority to inspect non-public structural representation. Structural
observation follows [reflection-authority.md](reflection-authority.md).
Recognized built-in products whose structure is intrinsically public continue
to expose their shape normally.

## Rules

- **RECOG-DATA.** They obey the laws of `Data`. TDR-0080 §4 determines state by
  "the declaration and its type arguments", and here the type arguments supply the
  whole shape. `Pair<A, B>` and `Tuple<A, B>` have different owners and stay
  non-interchangeable.
- **RECOG-OWNER.** Recognition is by owner identity, never by shape. A user `data`
  with the same name or shape is ordinary.
- **RECOG-PRIVILEGES.** Recognition grants exactly the following. All of it concerns
  types and syntax, and none of it changes a value law.

  | Privilege | `Tuple` | `Record` | `Pack` |
  |---|---|---|---|
  | Literal syntax | `(a, x: b)`, `()` | `{a: 1}` | none |
  | Relation between applications | lanes | rows | PACK-SUB |
  | Open type forms | remainders | tails | remainders |
  | Canonical compiler form | `TypeData::Tuple` | `TypeData::Record` | `TypeData::Pack` |
  | Intrinsic type members | yes | yes | yes |

  A runtime value's reified type is always closed (REIFY-EXACT).
- **RECOG-UNIT.** `Unit = Tuple<>` is the nullary singleton of TDR-0080 §7, not a
  special case. `Pack()` and `Record<>` stay distinct types.
- **RECOG-NO-COLLECTION.** `Tuple` stops being a subclass of `Collection`, which
  is an empty class in the Object stratum. Iteration stays with its `Iterate`
  conformance ([core traits](../../spec/lang/traits/README.md)).
- **RECOG-OVERRIDES.** The handwritten `==`, `hash` and `toString` on `Tuple` and
  `Record` are overrides of `Data`'s natives. They go away once TDR-0080 §11's
  layout convergence lands.
- **RECOG-DESCRIPTORS.** Applying a recognized owner always normalizes to its
  product descriptor, never `Applied`. The `Tuple` form must carry labels and
  remainders, and a `Pack` form must exist. Probe 06 sets their exact shape. The
  owner is still reachable through `TypeConstructor`, with `DeclarationForm::Data`.
- **RECOG-CONFORMANCE.** `(Int, String)` and `Tuple<Int, String>` are one type, so
  spelling can't decide conformance. Closed and generic applications are ordinary
  conformance targets under ordinary coherence rules. Open forms aren't targets.
- **RECOG-SURFACE.** The `data` row's component getters in
  [surfaces.md](surfaces.md) apply to named components only, because variadic entries
  have no selectors. Label collisions with members stay with probe 05. The tower adds
  no exposure: `Data` declares no new selector, and these types don't inherit
  `SumData#variant`.
- **RECORD-CANONICAL-ORDER.** `keyAt`, `labelAt`, iteration and rendering use
  canonical `FieldKey` order. Otherwise two records that are `===` could be told
  apart by `keyAt(0)`, breaking VALUE-EGAL. Field expressions still evaluate in source
  order: only storage and observation are canonical. `Tuple` is unaffected, because
  its label sequence is part of its identity.

## Proposed amendments if adopted

- **TDR-0080 §1.** The category table becomes:

  ```text
  (...)   syntax for Tuple, a recognized product declaration
  {...}   syntax for Record, a recognized product declaration
  data    nominal transparent immutable products and closed sums
  class   nominal opaque object abstractions
  trait   behavioral/conformance abstractions
  ```

- **`docs/specs/objects/traits.md:493`.** RECOG-CONFORMANCE replaces the exclusion
  for `Tuple` and `Record`. Function types and other structural type expressions stay
  excluded.
- **`docs/specs/structural-products.md:412`.** Canonical order now also governs runtime
  observation.
- **`packages/universe/src/collections/record.telos:25`.** Drop "insertion-ordered".
- **`packages/universe/src/reflection/structural.telos:13`.** `Product` covers every
  product declaration and exact variant, not only tuples and records.

## Implementation

- `telos-core/src/universe/core_classes.rs:134-136`: all three take `Data` as their
  parent. Create `Data` first during bootstrap.
- Read `telos-core/src/universe/primitives.rs:976` before removing the `Collection`
  edge, because it still references `collection_class`.
- Make the record natives (`rawKeyAt`, `rawLabelAt`, `rawValueAt`) follow canonical
  order.
