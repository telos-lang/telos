# Candidate Universe additions

This directory contains source proposals, not a second Universe or a package-local extension layer. Production Universe remains unchanged. The semantic draft intentionally calls these methods as normal standard-library APIs, per the modernization policy. Local verification requires applying the candidate members to the owning Universe declaration in an isolated verification checkout, rebuilding a compatible Universe artifact, then checking the staged semantic package. Do not add fallback Dynamic sends or duplicate helpers to the semantic package.

## U1 — List operations

Source: [list-extensions.telos](list-extensions.telos). Integrate into `packages/universe/src/collection/list.telos` (owning List module); merge members into the existing class if inherent impl qualification requires it.

| Method | Contract | Semantic consumers |
|---|---|---|
| copy | independent shallow list, same order and item references; fresh even for empty input | module_link |
| appendAll(_) | append the initial source elements in order; self-append duplicates exactly once; Unit | index, module_link, signature/constraint_semantic |
| findLast(where:) | reverse traversal, first matching item from the right; stop immediately, None on empty/missing | types/elaborate, signature/constraint_semantic |

Existing List.toList returns self, so it cannot implement copy directly; iter.toList is a separate materialization. A List-specific appendAll avoids unconditional snapshot allocation while supporting self-append by capturing source size. It assumes no concurrent or reentrant source mutation, matching current List cursor limitations. Generic iterable bulk append may be added separately with explicit aliasing semantics.

### Qualification cases

- copy of empty/nonempty list; mutate copy and original independently; shared element identity preserved.
- append distinct lists, empty lists, self-append; original source unchanged when distinct; preserve exact element order.
- findLast empty, no match, duplicates, nested generic shadowing, predicate counts and reverse invocation order; no predicate call after match.
- Evaluate type inference for nominal generic data and verify no untyped dispatch.

These are candidate source definitions, not certified library functionality. If equivalent operations already exist in a different module, use the canonical operation instead of introducing a duplicate. No new syntax required.

## U2 — Stable ordering

- [List.sorted(by:)](list-extensions.telos): stable merge-sort candidate, independent copy, O(n log n) comparisons. Comparator is a strict weak order, ties choose left. Initial source draft favors clarity; optimize scratch storage and bulk copy in a qualified implementation. Verify integer midpoint, empty/singleton cases, equal keys, stability, and no mutation of source. Used for module/package ordering.
- [String.compareBytes](string-ordering.telos): unsigned byte lexicographic total order, independent of locale; prefix sorts before extension. Used for canonical keys and source path order. Qualify Int conversion of integral Range items, UTF-8 multibyte, embedded NUL and empty strings.

## U3 — BTreeMap<K,V>

[Candidate interface](btree-map.telos). Export from universe.collection. This is an intentionally unimplemented native interface, not an existing standard type. An efficient mutable ordered map is preferable to repeated sorted List insertion for record rows and wide unions/intersections. A comparator rather than a new String Ord instance preserves the exact prior byte ordering. Use a native or optimized source implementation with bounded B-tree node fanout (choose via benchmarks); comparator Equal is key equivalence. No arbitrary Dynamic exposure, and no sorting by hash or generation-local ID.

Implementation requirements: O(log n) lookup/insertion/removal in key comparisons, O(n) ascending traversal, first-wins insertIfAbsent, exact typed entry/value cursors, fresh independent iterators, sticky exhaustion; reject mutation during live cursor traversal or document snapshot semantics. No callbacks during node relocation; comparator calls only for search; reject Unordered rather than interpreting it as equality. Use mutation versioning, GC rooting of keys/values/comparator and exception-safe insertion. Do not expose partial splits. Root and interior splits, leaf traversal, deletion/rebalancing, duplicate insert, negative/empty/Unicode keys, comparator exceptions, GC and cursor invalidation tests required. Benchmark small collections (where a List may be faster), broad rows/unions and duplicate-heavy inputs. The semantic draft consumes only insertIfAbsent, size, ascending values, and ascending entry iteration.

Workspace duplicate validation uses grouped indexed products and an ordered position map to preserve diagnostic pair ordering while avoiding comparisons against unrelated packages/modules. Worst-case duplicate-heavy work remains output-sensitive. Verify group preserves source order, duplicate diagnostics are ID then namespace for each pair, and no duplicate pairs are emitted twice.

## U4 — Arena<I,T>

[Candidate source](arena.telos). Append-only dense storage with explicit identity construction and extraction callables; append returns the new nominal ID, at/get accept only that ID domain. O(1) indexed lookup and amortized O(1) append subject to List implementation. No deletion/reuse, no unchecked generic cast. Identity conversions must be pure inverses for valid nonnegative positions; the owner enforces generation ownership (nominal typing alone does not reject another arena of the same ID type). Bounds behavior must reject negative and out-of-range IDs, not use any negative-index sugar; qualify List.at/get and add explicit check if necessary. TypeStore stores labeled (node/key) and (row/key) pairs, eliminating parallel storage synchronization. Stable keys, seeded IDs and metrics are retained; structural identity and immutable node ownership remain M4.

Tests: empty, sequential typed IDs, domain mismatch compile-fail, bounds, growth stability, constructor callback exception leaves storage unchanged, cross-generation owner contract, GC and allocation profile. Measure generic callable dispatch and tuple allocation before choosing optimized native representation. Export Arena from universe.collection. No native support is assumed for the candidate source.

## U5 — FrozenList<T>

[Candidate source](frozen-list.telos). Universe Array is mutable, Slice is a view over an owning collection, and Vector<T,N> requires a statically known length. None represents an owned immutable runtime-length sequence. FrozenList snapshots an input List, keeps storage private, and returns a fresh copy from toList. at/get use canonical nonnegative bounds, iter returns an independent cursor. O(n) construction, O(1) indexed read, O(n) traversal, no mutation APIs or alias escape. Shallow immutability is sufficient only if element fields are themselves immutable. It is intentionally a source class, not a new native Value or Hash witness; no structural equality/hash is assumed. Consider native immutable contiguous storage or a builder freeze/ownership-transfer path only after profiling. Export FrozenList and its cursor from universe.collection; qualify repeated iteration, source and output mutation isolation, nested shape immutability, empty/negative/out-of-range, cursor exhaustion and no backing storage access. Candidate type shapes now use it directly.

### U3 extension — destructive minimum extraction

BTreeMap.popFirst -> Option<(key: K, value: V)> removes and returns the least key entry in one operation; empty returns None. Used by alias scheduling. Target O(log n) rebalancing, no live cursor, no snapshot or comparator calls beyond implementation necessity. Preserve key representative, mutation version, GC and exception safety. Test repeated drain in sorted order, empty, singleton and interleaved insertion.
