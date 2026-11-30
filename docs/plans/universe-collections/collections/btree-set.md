# BTreeSet plan

## Contract

`BTreeSet<T |= Ord>` is a persistent sorted set. `MutBTreeSet<T |= Ord>` is its mutable peer.

Membership equivalence is `Ordering::Equal` under retained ordering evidence.

## Reuse requirement

There must be one balancing/search implementation family shared with BTreeMap.

Acceptable implementation approaches:

1. generic internal tree over entry payload policy;
2. map-to-Unit source reuse, followed by measured payload erasure;
3. shared generic node/search helpers with separate storage facades.

A copied-and-edited set implementation is rejected.

## API target

At minimum:

- `size`
- `contains`
- persistent `inserting` / `removing`
- mutable `insert` / `remove` / `clear`
- `first` / `last`
- `lowerBound` / `upperBound`
- ordered iteration
- range traversal
- `Collect`

## Verification

Differential model: sorted unique Array/List under the same comparison model.

Test distinct values that compare Equal so representative policy is explicit.

## Performance question

Measure whether a shared map-with-Unit representation materially wastes memory/dispatch. Only then introduce a set-specialized node layout.
