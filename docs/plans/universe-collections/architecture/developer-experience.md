# Developer experience

Performance work must not turn a basic collection into an expert-only API.

## Default usage

The intended ordinary experience is structurally familiar:

```telos
let scores = BTreeMap<String, Int>()
  .setting(10, for: "Ada")
  .setting(8, for: "Grace")

let score = scores.get("Ada")
```

Exact chaining/constructor syntax must follow what the language currently accepts; this is illustrative API intent.

Users should not need to know:

- node degree;
- whether nodes are B or B+;
- whether search is linear/binary;
- storage capacity;
- DispatchWorld internals;
- whether a map uses inline-small representation.

## Diagnostics

### Missing order evidence

A generic declaration such as `BTreeMap<MyKey, V>` should fail at semantic checking with the same quality of evidence diagnostics as other trait-bounded generics.

Do not defer comparability to insertion time.

### Unlawful Ord implementations

The language's Ord law is a contract; BTreeMap cannot generally prove transitivity at runtime.

Property/law testing tools should make it easy for users to test custom Ord implementations, but the collection should not perform quadratic validation.

### Concurrent mutation

Mutable iterator errors should name the collection and operation clearly, matching the existing diagnostic taxonomy rather than emitting an internal storage failure.

## Discoverability

Universe docs should explain when to choose:

- `Map`: hash lookup, insertion encounter order;
- `BTreeMap`: sorted traversal, range lookup, no Hash requirement;
- `OrderedSet`: explicit positional order/reordering;
- `BTreeSet`: sorted unique members.

## Performance transparency

Document complexity guarantees, not representation trivia.

Good:

- lookup O(log n);
- ordered iteration O(n);
- range start O(log n).

Avoid promising:

- “31 keys per node”;
- exact allocation counts;
- cache-line layout;
- one specific search strategy.

Those are optimization freedoms.

## Construction ergonomics

Long-term useful surfaces:

- empty constructor;
- `Collect`;
- sequence/map literal integration only if the language's collection-literal rules deliberately support it;
- mutable builder/freeze;
- checked sorted bulk construction.

Do not add special literal syntax for BTreeMap in the first program.

## Comparator customization

Alternate orderings are valuable, but a comparator-generic public family substantially complicates type identity and evidence lifetime.

Defer until the canonical `Ord` family is stable. A later design can choose between:

- comparator type parameter;
- comparator capability value;
- key-view/projection comparator.

Any version must preserve stable relation semantics for stored topology.
