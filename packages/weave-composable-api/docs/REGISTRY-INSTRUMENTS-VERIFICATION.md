# Registry publication and instrument certification — fourth tranche

> **Historical checkpoint.** This file records the state of its implementation tranche at the time it was written. For the current package-local surface and verification status, use [HANDOFF.md](HANDOFF.md) and `scripts/verify.sh`.

This checkpoint follows [CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md](CONTRACTS-INSPECTION-DISPATCH-IMPLEMENTATION.md).
Changes are confined to packages/weave-composable-api. The compiler and the
old weave package are not modified. The existing debug Archon binary was
used (built 2026-12-06 09:44 local time); concurrent compiler changes are
not represented by that binary.

## Registry and strict buses

The earlier canonical image rejection moved through dispatch.registry,
mirror.method_index and support.lru. Concrete indexed traversal and
concrete MutMap entry cursor traversal replaced affected generic Iterate
proof projections. The real registry, MethodIndex, Lru, and TypeText
sources publish together and execute from a separate consumer artifact.

Registry.findExact selects the exact declared command descriptor without
allocating a detached binding list. Multiple exact bindings are ambiguous.
CommandBus retains static C::Result, exact handler invocation and
registration validation. EventBus still delivers a detached ordered set,
with strict subtype precedence and registration order among currently
eligible minima; equivalent types are not strict subtypes. Legacy
tryDispatch resolves once. Receiver-identity unregister removes all
matching bindings, clears the dynamic choice cache when changed, and
returns the number removed. `clear()` clears bindings and cache. The buses
expose these operations, and existing detached snapshots remain valid.
As before, legacy Registry.bind/discover can register a valid prefix before
a failure; strict buses stage validation before installation.

The isolated buses gate is no longer blocked. It verifies:
- command-bus: associated result, exact handler, duplicates, incompatible result;
- event-bus: Unit-only discovery, atomic invalid discovery, most-specific-first;
- bus-lifecycle: removal, missing dispatch, re-registration and old snapshot;
- registry-legacy: dynamic dispatch, tryDispatch, cache counters and invalidation;
- lru-regression: capacity, recency eviction, predicate removal;
- method-index: attribute discovery, arity/name query and detached snapshot.

## Managed instruments

The new instruments gate copies actual sources for Memoization, Spy and
Recorder, with their memoize, doubles, tape, and support dependencies.
Memoization verifies cache hit, selector invalidation, `clear()` and subsequent
delivery. Spy verifies success/failure capture, matching selector count,
and detached snapshots. Recorder verifies normal and failing replay,
including the original failure message and actual delivery to a candidate.
All three markers pass. Replay still uses the recorded caller-site message;
it is not an exact-route replay implementation and does not promise deep
value snapshots or side-effect-free comparison.

## Package-wide publication repairs

The full package progressed from dispatch.registry to fixtures.domain.
Remaining concrete list and map iteration chains were converted to explicit
traversal in fixtures, reflection, memoization, tracing, histogram, retry,
delegation, tape, doubles, expectation formatting, benchmark support and
the compatibility builder. A shared support.lists Lists.copy<T> preserves
detached list snapshots. The full-library semantic check after these
changes passed. The next full runtime invocation reached executable
lowering and rejected an existing direct private _store field access in
the Memoize trait implementation. An internal discard method fixes that
access without exposing the cache; the isolated instruments gate passed
after the fix.

Mirror(value), Mirror.reflect<T>(viewer:) and mirror.viewedFrom(viewer)
were added as convenience operations retaining the original viewer-scoped
descriptor semantics. The existing constructors and factories remain.
Full-package integration certification is still required.

## Reproduction

```sh
python3 packages/weave-composable-api/scripts/check/public_instruments.py buses
python3 packages/weave-composable-api/scripts/check/public_instruments.py instruments
target/debug/archon test --toolchain . --manifest-path packages/weave-composable-api/Archon.toml --kind test --plain --diagnostic-detail compact
```

The new positive gates are wired in scripts/verify.sh. No commits or pushes.
Remaining design work includes source-bound decorator composition,
variadic callable evidence, exact replay, functional-domain module moves,
and full parity verification. The generic collection evidence issue is a
compiler defect; package-level traversal repairs are not a compiler fix.


## Integration target progress

After the discard repair, the full library artifact was produced
(`.telos/build/debug/weave_composable_api-0.1.0.telosc`, observed size
19,483,893 bytes). The runtime consumer initially failed semantic analysis.
Fixed the missing suite exports in composition_test and
public_instruments_test, missing CircuitOpenError import, discarded
expectRaises results in Unit-returning suite bodies, the Dynamic nominal
authority-negative test's explicit Unit closure, and restCount's obsolete
rest annotation (now *values: Any). The generic transformed echo assertion
retains its typed Result<Int, Error> and asserts isOk/unwrap, avoiding a
match coverage diagnostic. No test assertions were removed or ignored.

The subsequent full runtime invocation passed the earlier test semantic
diagnostics, then failed canonical publication with:

    error[artifact.canonical_image.invalid]: canonical publication is incomplete:
    validation error: referential integrity error:
    associated-surface dependency evidence has no semantic product row

This is a different blocker than the former derived nested proof count
mismatch, which was eliminated from the package paths exercised here.
It is not a certified full runtime pass. The next implementer should
minimize this associated-surface evidence rejection in the runtime
consumer, then repair the compiler with the concurrent compiler owner
or adopt a semantically equivalent package test spelling only if proven.
Do not omit the failing test or suppress validation.

Historical note: the pre-W30 explicit `--test runtime` target completed with no errors (exit 0). The current package no longer has that harness target; canonical execution is through statically registered `@test` declarations and inferred test targets. That historical result is not verification of the migrated topology.
