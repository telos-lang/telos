# Recognized products: Tuple, Record, and Pack

Status: **authoritative for Telos NEXT**, consolidated 2026-11-29.

The primordial recognized products are source declarations owned by `universe`:

```telos
intrinsic data Tuple<***Es>(***Es)
intrinsic data Record<**Fs> { **Fs }
intrinsic data Pack<***Es>(***Es)
```

Recognition is by exact owner identity, never by matching name or shape.

## 1. Shared data laws

`Tuple`, `Record`, and `Pack` obey the same complete-state, immutability,
exactness, logical-slot, construction, and representation-freedom laws as other data
products except where their recognized variadic forms necessarily specialize the
surface grammar.

Recognition grants syntax and typing privileges; it grants no extra authority to
inspect otherwise inaccessible structure.

Equivalent shape does not make a user-declared nominal data type identical to a
recognized product owner.

## 2. Topology

`Tuple` and `Pack` are ordered products.

`Record` is an unordered product keyed by `FieldKey`.

Tuple labels do not turn Tuple into an unordered product. Pack retains independent
positional and labeled lanes according to the callable/pack specifications.

## 3. Recognized privileges

Recognition may provide:

- literal syntax;
- open tuple/record/pack type forms;
- variadic structural application;
- canonical compiler descriptor forms;
- intrinsic type members.

These privileges do not alter data value laws.

## 4. Unit

`Unit = Tuple<>` is the nullary singleton of the data model. `Pack<>` and
`Record<>` remain distinct exact types.

## 5. Record identity and deterministic order

Record semantic identity is key-based and independent of source insertion order.

Canonical `FieldKey` order may be used for deterministic structural reflection,
hash traversal, rendering, canonicalization, or storage. Explicit field expressions
still evaluate in source call-site order.

An API that separately promises an enumeration order must not be interpreted as
changing unordered coordinate identity.

## 6. Reified exactness

A runtime value's exact recognized product application remains exact. Recognition
does not collapse `Tuple`, `Record`, `Pack`, or nominal products into one
structural identity.

## Normative invariants

| ID | Requirement |
|---|---|
| `RECOG-OWNER` | Recognition is by canonical owner identity. |
| `RECOG-DATA` | Recognized products obey data value laws. |
| `RECOG-TOPOLOGY` | Tuple/Pack are ordered; Record is unordered. |
| `RECOG-NO-AUTHORITY` | Recognition grants no structural-observation authority. |
| `RECOG-UNIT` | Unit is the nullary Tuple singleton. |
| `RECORD-KEY-IDENTITY` | Record identity is keyed, not insertion-position based. |
