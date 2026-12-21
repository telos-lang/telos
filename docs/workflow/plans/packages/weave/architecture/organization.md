# Organization, exports and migration

## Candidate structure

```text
packages/weave/
  src/
    composition/          decorator contracts, compose, weave
    cache/                memoizing, @lru, @cached, policy, statistics
    resilience/           retrying, @retry, backoff, circuitBreaking, @circuit_breaker
    admission/            rateLimiting, @rate_limit, quotaLimiting, @quota, Budget
    observe/              tracing, timing, Tracer, Histogram, CallLog
    transform/            catching, deferring, quieting, measuring
    contracts/            Contracts, guarding, rewriting, substituting
    capability/           gating, revocable, Revoker
    dispatch/             registry, command/event bus, multimethod, send, delegation
    reflect/              Mirror, TypeText, MethodIndex, compatibility, Inspector
    testing/              Spy, Stub, Mock, Recorder, Tape, Replay
    internal/             private adapters, state machines, shared helpers
    errors.telos
  tests/                  suites and test support
  examples/
  benchmarks/
  probes/
  scripts/
  docs/
```

Functional domain owns both declaration and runtime policy implementations; do not scatter one feature across attributes/intercept/support. Keep leaf state machines local to domains; shared internal mechanics only when genuinely reusable. Avoid artificial one-type-per-file splitting. Test and benchmark fixtures should live outside stable root public API, but first verify Archon cross-target source rules. Flatten tests/src to tests and update manifest/scripts imports, entries, suite harness; do not remove cache dirs by accident.

## Export policy

Root curated application exports: decorator functions, attributes, instruments, meaningful policy configs, error/report types, dispatch/reflect APIs. Domain modules for advanced policy/extension contracts. Internal: MemoKey/MemoEntry, ArmNode, erased clauses, trie and cache storage, application slot adapters; expose immutable semantic descriptors if useful, not mutable representation. Preserve explicitly supported low-level Intercept/TransformSend from Universe. No public utility type solely for namespacing. Spy and Recorder are meaningful objects; former interceptor names migrate to internal or advanced adapters.

Testkit integration currently mandatory dependency through Expect; isolate assertion adapter if Archon allows dependency split, otherwise document dependency and keep production APIs independent. Consider weave-testkit only after package graph audit. Assess moving Packs traversal, Attempt.run and Lru into foundational or collection packages; no unrelated Universe API additions without coordination. Verify List/MutList and KeyEq semantics, pack iteration including Dynamic, import/export conventions.

## Migration phases

1. Inventory exports, tests, probes, scripts, docs, benchmarks and downstream imports (attribute-lab HTTP example known). Search git-tracked and relevant untracked sources; record symbol/selector compatibility table.
2. Fix correctness under old API, add new functions and constructors, maintain source compatibility temporarily.
3. Convert examples and tests to canonical API; retain focused legacy equivalence tests. Old Weave/Weaver adapters preserve reversed ordering, not silently reinterpret; .build still old getter if retained.
4. Rename attributes via supported alias or forwarding strategy; if distinct declaration identity is unavoidable, document it, test reflection/registration/artifact behavior and explicitly approve breaking migration. @metered and Metered quota aliases tracked separately. Do not duplicate hidden policy application accidentally.
5. Move module files and exports with compatibility paths where needed, update all imports and manifest/test roots. Validate clean downstream builds and artifact compatibility. Retire old APIs only on approval and evidence.
6. Update README, DESIGN, HANDOFF and TelosDoc; historical evidence remains dated. Propose general docs/dev/style promotion separately (do not amend normative language specs for style).

No canonical new docs/examples use Weave.of, Weaver.with, .transforming, .build or Pipeline.wrap. Prefer weave(target, ...) only when useful, independent operations otherwise. No global replacements in unrelated dirty worktree.

Authored module indexes and exact symbol collisions are tracked in [migration-matrix.md](migration-matrix.md).
