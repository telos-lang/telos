# Telos Decision Records

A Telos Decision Record (TDR) explains why Telos made a choice and what a
future change would put at risk. To write one, copy the [template](./TEMPLATE.md)
and follow the [authoring guide](./GUIDE.md). The first record below is a
worked example.

## Decisions

| Record | Decision | Question answered |
| --- | --- | --- |
| [TDR-0001](./0001-classes-are-closed-by-default.md) | Classes are closed by default | Who can allow a new subclass, and how far does that permission extend? |

## Where the series starts

Numbering restarts at `TDR-0001`. The current implementation is the starting
point for this series. An area can have years of established behavior and no
entry here. The [owning specification](../spec/README.md) governs language
semantics. If the implementation differs, document the discrepancy.

The [old series](../decisions-old/README.md) is an archive. There is no
migration queue. A record here must make sense even if none of its historical
dependencies ever receive a new number.

In new writing, link the record by number and title. Qualify historical
references explicitly. For example, [archived TDR-0001, Record architecture decisions](../decisions-old/accepted/0001-record-architecture-decisions.md)
and [TDR-0001, Classes are closed by default](./0001-classes-are-closed-by-default.md)
share a number. Never redirect an old citation by matching digits alone.

## Adding a record

1. Identify one choice that a future maintainer might reasonably reverse.
   Establish the current behavior and find who or what authorizes the choice.
2. Draft without a number. Once the decision is established, take the number
   after the highest one registered in this series. Use at least four digits,
   as in `TDR-0002`. Save `NNNN-short-decision.md` directly in this directory.
3. Add a row above and link any affected records in both directions. Keep the
   number and path for the life of the record, including after retirement.
   The [guide](./GUIDE.md#changing-a-decision) covers amendments and replacement.
