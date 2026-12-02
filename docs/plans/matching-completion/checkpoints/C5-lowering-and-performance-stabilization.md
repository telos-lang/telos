# C5 — Lowering and performance stabilization

## Objective

Optimize the now-complete semantic pattern pipeline without changing language meaning.

No optimization is accepted unless it preserves `architecture/invariants.md`.

## Preconditions

- correctness gates C1–C4 green;
- baseline performance measurements recorded;
- no known semantic blocked workaround hidden in runtime code.

## C5.P1 — Decision tree audit

Profile/inspect repeated tests in current emitter:

- repeated Variant IsVariant tests across adjacent arms;
- repeated TypeTest membership;
- repeated List/Tuple class/size tests;
- repeated Record/Map lookups;
- repeated Product owner/component projection.

Identify shareable tests only when their evaluation is compiler-owned/pure.

## C5.P2 — Internal decision DAG

If useful, build a lowering-only decision DAG from ExecutablePattern sequences.

The DAG may share:

- exact variant tests;
- exact Char tests;
- certified TypeTest plan evaluation on same retained value;
- structural class/kind tests;
- immutable component projections;
- length checks.

It must retain source arm priority.

Do not expose the DAG as a new semantic IR authority; MatchResolution remains semantic source of truth.

## C5.P3 — Variant switch specialization

For dense closed variant sets, evaluate tag/jump-table lowering.

Requirements:

- semantic VariantId -> runtime discriminant mapping comes from executable semantics;
- GADT-inapplicable cases absent;
- no raw tag becomes persistent semantic identity;
- fallback remains correct for sparse/multi-candidate family patterns.

## C5.P4 — TypeTest specialization

Reuse the membership kernel's existing specializations:

- statically true/false tests should already be removed/refined;
- nominal ancestry may use compact class ancestry operations;
- reified/surface tests use their certified evidence.

Do not add pattern-only membership semantics for speed.

## C5.P5 — Product projection fusion

For immutable products:

- project a component once if multiple child tests use it;
- exploit virtual/scalar-replaced product slots;
- avoid materializing whole products for matching when logical projection suffices.

Preserve viewer-authority checks from semantic lowering; optimization cannot bypass them.

## C5.P6 — Sequence rest allocation

Measure `*rest` cost.

Possible optimizations only after measurement:

- escape-analysis-backed elision;
- virtual List tail during nested pattern matching;
- lazy materialization when rest is wildcard;
- direct staging if rest binding escapes.

Externally, rest remains the ratified value/type (currently planned as List where C0 confirms it).

## C5.P7 — Record/Map lookup batching

If patterns match multiple keys, consider:

- sorted canonical Record field merge walk;
- shared map lookup hash preparation;
- avoiding repeated Option wrapper materialization internally.

Do not change key equality/hash semantics or source-visible values.

## C5.P8 — Static evaluation

Measure fuel/allocation of:

- variant candidate scans;
- Record binary searches;
- Map lookups;
- List rest materialization;
- TypeTest proof;
- Product decomposition.

Optimizations must retain exact budget accounting contract or update it deliberately with tests.

## C5.P9 — Scratch-frame optimization

PatternExecutionFrame currently reserves staging/temp slots based on recursive depth.

Profile large nested/or patterns for scratch pressure.

Potential improvements:

- liveness-based scratch reuse;
- per-alternative slot reuse;
- direct bind fast paths.

Never allow failed alternatives to leak staged values.

## C5.P10 — Virtual match path unification

Current `match_expr.rs` has a specialized virtual Variant path with a narrower supported ExecutablePattern subset.

Audit whether it can reuse the generic executable-pattern engine over virtual projection abstractions instead of maintaining a second matcher.

Preferred end state: one behavior, multiple projection backends.

## Benchmark matrix

Record at least:

- 2, 8, 32, 128 case sums;
- hot first-arm versus last-arm;
- wide or-pattern;
- nested depth 4/8/16;
- GADT match;
- TypeTest chains;
- Tuple/List;
- List with rest;
- Record 1/8/32 fields;
- Map 1/8/32 key patterns;
- Product 2/8/32 components;
- static evaluation equivalents;
- cold semantic coverage time;
- incremental edit time.

For each record:

- wall time;
- allocations where available;
- bytecode/code-size delta;
- artifact-size delta if semantic representation changes;
- baseline commit.

## Acceptance

C5 passes when:

- no correctness regression;
- optimization paths are representation-independent;
- measured regressions are documented;
- specialized bytecodes/opcodes exist only where evidence justifies them;
- virtual/materialized/static execution agree on test corpus;
- source arm priority and evaluation-once invariants are maintained.
