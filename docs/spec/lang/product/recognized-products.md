# Recognized products: Tuple and Record

Status: **authoritative for Telos NEXT**, consolidated 2026-11-29; amended by [TDR-0111](../../../decisions/accepted/0111-stable-tuples-single-ordered-product.md) (2026-12-14).

The primordial recognized products are source declarations owned by `universe`:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
```

Proper `Pack` (`Pack<...>`, `Pack()`) is retired per TDR-0111; `Tuple` is the single public ordered product type, and private kinded variadic parameter lanes (`PositionalPack`, `LabeledPack`, `CompletePack`) remain internal type-level binder representations only.

Recognition is by exact owner identity, never by matching name or shape.

## 1. Shared data laws

`Tuple` and `Record` obey the same complete-state, immutability,
exactness, logical-slot, construction, and representation-freedom laws as other data
products except where their recognized variadic forms necessarily specialize the
surface grammar.

Recognition grants syntax and typing privileges; it grants no extra authority to
inspect otherwise inaccessible structure.

Equivalent shape does not make a user-declared nominal data type identical to a
recognized product owner.

## 2. Topology

`Tuple` is an ordered product with independent positional and labeled lanes.

`Record` is an unordered product keyed by `FieldKey`.

Tuple labels do not turn Tuple into an unordered product. Proper `Pack` is retired per TDR-0111.

## 3. Recognized privileges

Recognition may provide:

- literal syntax;
- open tuple/record type forms;
- variadic structural application;
- canonical compiler descriptor forms;
- intrinsic type members.

These privileges do not alter data value laws.

## 4. Unit

`Unit = Tuple<>` is the nullary singleton of the data model. `Record<>` remains a distinct exact type. Historical proper `Pack<>` is retired per TDR-0111.

## 5. Record identity and deterministic order

Record semantic identity is key-based and independent of source insertion order.

Canonical `FieldKey` order may be used for deterministic structural reflection,
hash traversal, rendering, canonicalization, or storage. Explicit field expressions
still evaluate in source call-site order.

An API that separately promises an enumeration order must not be interpreted as
changing unordered coordinate identity.

## 6. Reified exactness

A runtime value's exact recognized product application remains exact. Recognition
does not collapse `Tuple`, `Record`, or nominal products into one
structural identity.

## Normative invariants

| ID | Requirement |
|---|---|
| `RECOG-OWNER` | Recognition is by canonical owner identity. |
| `RECOG-DATA` | Recognized products obey data value laws. |
| `RECOG-TOPOLOGY` | Tuple is ordered; Record is unordered (proper Pack retired per TDR-0111). |
| `RECOG-NO-AUTHORITY` | Recognition grants no structural-observation authority. |
| `RECOG-UNIT` | Unit is the nullary Tuple singleton. |
| `RECORD-KEY-IDENTITY` | Record identity is keyed, not insertion-position based. |
