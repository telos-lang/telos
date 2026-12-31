# Coverage by declaration

[declarations.csv](declarations.csv) indexes the 271 Telos files under
[packages/universe/src](../../../../../packages/universe/src/), including
hidden module markers. It maps **source owners** to proposed package targets.
The last column lists 710 candidate names from top-level class, data,
trait, enum and type declarations, including private helpers, aliases
and compiler-recognized types. It is a textual inventory. It does not
establish visibility, canonical identity or test coverage. Blank names can
mean re-exports, extension implementations, functions or documentation.

## Establish the public surface

Use the checked Universe module graph and export tables to reconcile this
index before migrating a family. Count a declaration once by owner and
canonical identity. Check its exposed import paths independently. Record
which public constructors, selectors, overloads, module functions, variants
and conformances introduce distinct behavior. For each obligation record
a stable package case, a retained language or host witness, or the exact
reason coverage remains open. Report newly exported members without
dispositions. Keep this report outside the runtime discovery mechanism.

A thin forwarding module gets an import and identity check. Alias paths do
not need copies of every property. Exercise private helpers through public
results. Preserve privileged storage or representation probes in core. An
internal declaration must never be exported just to make a test possible.
When a type has both source behavior and a special language role, test each
independently. The [Universe contract](../../../../spec/universe/README.md)
and the topic owners below take precedence over comments and old fixtures.

## Framework, scalars and algebraic values

| Target and owner | Deterministic obligations | Generated cases, examples or observations |
|---|---|---|
| Seven existing `testing` framework targets | Apply [the current file ledger](migration.md#package-tests-already-present). Cover outcome classification, lifecycle, filtering, context, assertions and actual registrations. | Generate short legal event traces. Insert one invalid event and verify rejection leaves all prior state intact. Round-trip supported wire fields including escaped and multiline messages. |
| `foundation` · Any, Object, Value, Behavior, Class, Metaclass, Bool, Ellipsis, System | Observe public names, membership, default display, identity, conversions, constructor restrictions and surfaced absence. Retain class tower, hidden Nil and bootstrap in Rust. | Test default and overridden rendering side by side. Use explicit fixture inputs for host arguments and environment. Test the private sentinel only by its absence at public boundaries. |
| `traits` · Ordering, operators and [core traits](../../../../spec/lang/traits/README.md) | Use actual conforming types to exercise order, comparison, enumeration, cloning, default/identity elements, indexing and collection construction where declared. | Check reflexivity, symmetry, equal-key hash consistency, transitivity and order reversal within each law's valid domain. Separate partial order, NaN, signed zero and KeyEq. Never infer a conformance proof from observed behavior. |
| `option` and `result` | Both branches of every combinator, nested absence, lazy callbacks, projection, fallback and unwrap errors. Preserve error payloads and distinguish a returned error from a raised one. | Identity and composition over bounded integers. Track invocation counts on success and short circuit. Check inferred result type and runtime payload together. Use a standalone example per common recovery pattern. |
| `products` · Data, SumData, Tuple, Record, Unit and iterators | Test observable field/label access, empty values, equality, order, slicing, zip and public error surfaces. Exercise type-only packs as type arguments or through their clients. | Compare lookup and iteration to a small ordered model. Keep exact checked tuple lookup, normalization, expansion, elimination and representation in the language suites. |
| `diagnostics` · Error subclasses, Tracer and feature policies | Constructor fields, optional metadata, expected guest identity, message fidelity, rendering and cause visibility. Exercise OffBehavior raise, fallback and skip with a concrete value. | Check tracer ordering with a deterministic sink. Verify errors crossing an iterator or collection callback retain the original public category. Coordinate [T0268](../../../tasks/universe/errors/universe.errors.testing.md) and the [error model](../errors/README.md) before changing message or type expectations. |

## Collections and iteration

Use the [family contracts](../../../../spec/universe/collection/collection-families.md),
[iteration contract](../../../../spec/universe/iteration.md) and the
[collection test matrix](../collections/verification/test-matrix.md).
Build on the existing eight collection files. A checked-in implementation,
draft source tree or historic script result does not close a family.

| Suite family | Examples and boundary tests | Property or independent model |
|---|---|---|
| List, Array, Vector, Slice and Buffer | Empty and full, strict access versus optional lookup, negative indices, exact extent, aliasing, mutation, bounds, capacity and no change after a failed write | Generate bounded edit traces against a simple list of values. Compare length and each element after every edit. Retain compiler literal choice and direct storage probes. |
| Map, MutMap, Set, MutSet, MultiMap and views | Collisions, representative retention, overwrite order, remove/reinsert, duplicates, mutation in callbacks and iterator invalidation | Use a linear key/value log with an explicit equivalence relation. Compare size, order and values. Verify old snapshots after every commit and rejected callback. |
| Bag, MutableBag, Bijection, IndexedDict, OrderedSet | Multiplicities, inverse conflict, invalid index, hash collision, position shifts and atomic replace | Recompute counts or both directions from a tiny domain. Compare inverse twice, key and position lookup separately. Check all historical versions. |
| Queue, Stack, Deque, RingBuffer, persistent and mutable peers | FIFO, LIFO, split points, zero or minimum capacity, wrap, rejection and eviction | Run both ends against a bounded linear model including optional elements. Verify rejected operations preserve cursor state. |
| PersistentVector, BitSet, StringPrefixMap, DisjointSet | Chunk and word boundaries, shared prefixes, empty prefix, multibyte divergence, repeated unions and snapshots | Compare to a flat sequence, finite membership table, linear prefix search and graph reachability. Preserve checks near both sides of each boundary. |
| Bound, Range, Interval, RangeMap and interval operations | Open, closed, empty, unbounded and reversed endpoints, overlap, gaps, coalescing, clipping and retained versions | Compare pointwise over a small signed domain. Exercise incomparable endpoints and throwing comparisons. Keep tree shape, growth and GC probes in Rust. |
| BTreeMap, BTreeSet, BinaryHeap, PriorityQueue and mutable peers | Equal keys, first representative, insertion gaps, split/merge, stable ties, no-op edits, exceptions and thaw | Compare every short history with a sorted linear model. Check priority order and FIFO ties. Preserve [retained-order qualification](../../../../implementation/COLL007-universe-collections/COLL007.C2-ordered-collections/CHECKPOINT.md) separately. |
| Collection algorithms | Empty inputs, stable sort, overlap-safe edits, search bounds, deduplication, extrema, reductions, reversal and rotation | Enumerate short sequences and all spans. Compare with a copy-first reference. Record comparator order, tie behavior and effects on failure. |
| Cursor, StatefulCursor, IndexedCursor, factories and sources | Sticky exhaustion, nested optional elements, first hole, exception before state replacement, fresh versus shared traversal, version changes and repeatability | Instrument a test-owned pull source. Compare emitted values, calls and state after every step. Verify no reads after exhaustion or failed version check. |
| Iter and Iterate adapters | Map, filter, flatMap, flatten, chain, indexed, inspect, skip/take, windows, chunks, intersperse, peek, scan, strict zip and zipLongest | Compare finite pipelines with a small eager model. Use bounded prefixes of unbounded inputs. Check zero pulls for take-zero, exactly one lookahead, unequal lengths and the pending left item after a right-side failure. |

General properties supplement exact boundaries. Begin with split/merge of
three distinct keys, then collisions and comparator failure. Do not use the
same production algorithm for the reference and subject. A source model
cannot certify allocation complexity, sharing, specialized sends or rooting.

## Text, time and host-facing APIs

| Target | Deterministic obligations | Extra coverage and limits |
|---|---|---|
| `text` · Char, String, StringIndex, Substring, Text and iterators | Scalar limits, surrogate gap, byte and character offsets, malformed boundaries, trim, search, replacement, split, line terminators and empty fields | Generate small mixed-width strings. Reassemble valid slices. Compare text and byte counts independently. Keep Unicode database version and instruction shape in core. |
| `text` · StringBuilder, TextWriter, patterns, formatting, cursor, line map, Rope | Append/clear, snapshots, carries, UTF-8 boundaries, line offsets, pattern failures and writer errors | Compare Rope to flat text across edits. Reconstruct logical lines with CR, LF and CRLF. Reuse the existing Rope tests before changing target identity. |
| `bytes` · Bytes | Construction, zero fill, copy overlap, read, write, masks, equality, index and octet errors, conversions and keys | Compare each byte against an integer sequence. Mutating operations must leave prior state intact on rejection. Retain configured size limits and injected failures in Rust. |
| `io` · Path, OpenMode, Resource, readers and writers | Text and raw byte paths, mode flags, EOF, partial progress, flush, close, use after close, zero write, failed continuation and retry | Use in-memory peers or fakes with explicit progress. Verify pending bytes, exactly-once transfer and state after synchronous and asynchronous failure. No ambient filesystem dependency. |
| `io` · ColorMode, PrettyOptions and formatters | Explicit destinations, indentation, limits, color selection, escaping and deterministic rendering | Match exact bytes on separate streams where promised. Keep interpolation syntax, intrinsic diagnostics, evaluation order and actual platform routing with the [language owner](../../../../spec/lang/printing/console-printing.md). |
| `time` · Duration, Measurement, Timestamp, Instant, clocks and calendar | Zero, signed boundaries, leap and century years, end of month, date/time parsing and formatting, UTC offset limits, invalid and ambiguous times | Use ManualClock and ManualWallClock. Check round trips over representable domains. Use fixed zones and known transitions for gaps, folds and non-hour changes. Keep host clock and timezone database probes. |
| `concurrency` · Future, CompletionSource, FutureSubscription, Fiber and Backoff | Settlement once, failure propagation, cancellation or detach, map/then/catch, all/race, timeout, visible fiber state and backoff policy | Drive a controlled producer and record outcomes. Enumerate small settlement orders. No sleep-duration or throughput oracle. Keep raw scheduler transitions, frame safety, GC and liveness in core. |

## Numeric, functional and introspection APIs

| Target | Deterministic obligations | Extra coverage and limits |
|---|---|---|
| `numeric` and `math` · Number, Int, Float, constants, integer math, reduction and elementary functions | Conversion boundaries, exact large integers, quotient/remainder, invalid domains, stable reductions, finite references, NaN, infinities, subnormals and signed zero | Test gcd/lcm laws with zero handled explicitly, square-root bracketing and reduction against an independent small reference. Record exactness or tolerance per operation. Retain independent host vectors and bit-level comparisons. |
| `numeric` · Rational, Complex, Quaternion, basis and conversion traits | Normalization, inverse sign, branch cuts, component order, noncommutative products and available operations | Check small exact identities, order-sensitive products and explicit failure domains. Keep generic specialization and imaginary literal typing in core. |
| `random` · Generator, Distribution, Xoshiro256PlusPlus, UniformInt, Bernoulli, SecureRandom | Fixed-seed determinism, sampling bounds, edge probabilities, empty inputs, excluded conformances and length/error contracts | Use reproducible bounded draws. Keep entropy injection and allocation limits in Rust. Avoid tests that can fail solely by chance. |
| `crypto` · SHA1 | Verify documented compatibility on fixed known-answer inputs, length and input preservation. | Keep this to functional interoperability. The package that consumes a digest owns its own serialization and integration expectations. |
| `functional` · Either, Validation, Reader, State, Writer, Journal, Chain, NonEmpty, folds, arrows, optics, effects and contexts | Order of accumulation, failure short circuit, rollback, environment, persistent histories, empty boundaries and composing optics | Use finite pure functions and observable results. Check identity and composition laws and lens get/put laws under stated preconditions. Keep kind checking and binder proofs in semantic tests. |
| `reflection` · Selector, Symbol, Message, Proxy, callable and type families | Public spelling, labels, parse/render round trip, lookup, method descriptors, direct versus bound calls, optional metadata and misses | Use a tiny receiver with getter, nullary and labeled methods. Distinguish inspection from invocation. Keep exact authority checks, reification, visibility and hostile artifact tests in Rust. |
| `reflection` · Module, Package, Project, attributes and `reflect` metadata | Exports, child queries, identity and manifest projections, parameter modes, source/native descriptors, retained and absent metadata | Use named provider and consumer projects for real package boundaries. Check metadata via public APIs. Retain linkage, privilege checks and source-denied evidence independently. |

Read the [numeric](../../../../spec/lang/numeric/implemented-surface.md),
[math](../../../../spec/universe/math.md), [random](../../../../spec/universe/random.md),
[text](../../../../spec/universe/text.md), [I/O](../../../../spec/universe/io.md)
and [reflection](../../../../spec/lang/reflection/README.md) owners before
fixing expectations. Prefer a narrow import from the declaring module.
Prove the public facade separately where consumers depend on it.

## Empty, provisional and private surfaces

The current `fs`, `net`, `path`, `process` and `regex` markers and
`diagnostic/indexing.telos` contain no declarations. Do not assign them
fictitious passing suites. The present `json/.telos` exports pass-through
functions. Record the missing contract and reconcile with the
[JSON plan](../../packages/json/README.md) before asserting serialization.
Keep internal storage builders, hidden nodes, private cursors and Nil out
of the client API. Retain their owning native and compiler regressions.

## Examples and benchmarks to add deliberately

Use runnable examples for Option recovery, a repeated traversal from a
factory, a failed map update preserving a snapshot, a manual clock, a
buffered writer and a composed validation. Each example asserts its final
result. Cover canonical import paths, including at least one labeled
selector. Keep examples deterministic and independent of external services.

After the pilot, measure a fixed collection edit history, a bounded adapter
pipeline, building and slicing multibyte text, a fixed-size exact arithmetic
workload and a consuming reduction. State input size, warmup, included
construction and output checksum. Pair each with an ordinary correctness
case. No timing assertions in the default package run. Physical performance
claims require existing uninstrumented benchmarks and their own evidence.
