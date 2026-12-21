# Source drafts

These are actual .telos source drafts, not production-installed modules.
See [public interfaces](../architecture/interfaces.md) for the exact contract.

- universe/iteration/base: three abstract bases, no trait evidence published on
  base; concrete classes provide explicit Iter witnesses using inherited next.
- universe/iteration/cursors: four concrete cursors, distributed construction
  functions and selector barrel. No factory class.
- universe/iteration/sources: SequentialSource default sequentialCursor and
  IterableSource with iterable(_).
- integration: merge-only module export additions for iteration; optional root
  type exports (no generic constructor names).
- examples: Grid, Linked, arithmetic/Fibonacci sequences, closure-free
  FibonacciIter.
- migrations: eight merge-only collection snippets; replace old Iterate
  evidence and preserve remaining methods and old names if required.
- adapters: representative map/filter redesigns, not whole-module replacements
  (existing MapWhileIter/FilterMapIter must remain).
- experimental/versioned.telos: candidate inherits IndexedCursor, not exported.
- tests: Testkit fixtures.

## Integration

1. Copy base/, cursors/, sources/ including .telos markers to production
   iteration after C0. Merge integration/iteration-exports.telos into the
   existing iteration barrel; optional root type export only after audit.
2. Compile Universe and bootstrap. Verify default SequentialSource and
   projected generic superclass, final/protected hooks and exact witness.
3. Stage test package/fixture harness. For versioned tests stage experimental/
   versioned.telos as iteration/cursors/versioned.telos; no public barrel export.
4. Merge collection and adapter snippets separately, preserving non-cursor
   witnesses, exact nominal names, existing sibling adapters, and policy.
5. Only reorganize existing module owners after compatibility review.

Run scripts/validate-source-drafts.sh for grammar and Telosdoc, and
scripts/run-semantic-probes.sh for isolated artifact-backed probes. Override
TELOS_BIN and TELOS_UNIVERSE_ARTIFACT with a compatible pair. See evidence.
No semantic/runtime certification or production changes.
