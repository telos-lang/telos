# Module organization and compatibility

Target additions first (no existing files moved during C1-C3):

```text
iteration/
  .telos                 public module and selector exports
  iter.telos              canonical trait (retain path)
  iterate.telos           canonical trait (retain path)
  base/
    .telos
    cursor.telos
    indexed_cursor.telos
    stateful_cursor.telos
  cursors/
    .telos
    pull.telos            fromNext, empty, repeat, generate
    unfold.telos          unfold, once
    indexed.telos         fromIndex(_, _)
    sequential.telos      fromIndex(_)
  sources/
    .telos
    sequential.telos      SequentialSource
    factory.telos         IterableSource, iterable
  map.telos, filter.telos, ...   existing adapters remain initially
```

New module barrels re-export types and exact selectors. Internal code imports
declaration modules directly to limit cycles. The sequential capability and
cursor reference one another intentionally; verify SCC resolution, or move
default construction body into an appropriate same-module location if needed.
Do not create duplicated nominal type declarations to break a cycle.

C5 follow-up organization:
- adapters/: map, filter, flatmap, flatten, chain, skip, take, inspect, indexed,
  zip. Keep old module paths as forwarding/re-export surfaces where supported.
  Start with representative map/filter source drafts, then migrate full
  existing modules without dropping sibling classes.
- consumers/: fold, collect, search, aggregate, only if extracting existing
  implementation bodies preserves public Iter/Iterate member ownership,
  selectors, reflection, effects and behavior. No unnecessary wrappers.
- Existing nominal adapter identity and artifact references are observable.
  Re-export compatibility alone may not preserve declaration identity when
  moving owners. Inventory, verify, or keep defining modules in place.
  Physical relocation is not a prerequisite to lifecycle reuse.

No blanket root export of module functions. Root type exports are optional
and require collision audit; primary import is universe.iteration.
Versioned candidate remains private to plan/experimental; no public export.
