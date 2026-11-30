# Language-level assistance strategy

The collection program should exploit Telos's language model before inventing VM-specific collection policy. The goal is not merely to make BTreeMap fast; it is to make **ordinary source-authored data structures** compile into efficient code.

## 1. Canonical trait evidence

`K |= Ord` remains the ordinary user-facing requirement.

The semantic layer already owns conformance evidence. Sorted collections consume canonical evidence rather than introducing comparator objects as a parallel protocol.

The stable-order problem is now understood as a reusable retained-capability problem:

```text
ordinary admitted trait evidence
  + frozen bilateral operation semantics
  + retained DispatchWorld
  = stable long-lived ordering capability
```

See `implementation/ordered-evidence-runtime.md`.

## 2. Final immutable products as optimization-friendly source structures

Small algorithmic helper values should remain normal Telos data/products:

- node-search result;
- split/promotion result;
- deletion preparation;
- iterator frame;
- Rope metrics/split result;
- persistent-vector path frame;
- builder state.

Final synthesized data getters allow lawful property projection. Existing product scalar replacement should be extended only when profiles prove helper products still materialize.

Do not replace readable algebraic helper values with opaque integers merely for hypothetical speed.

## 3. Internal/final implementation surfaces

When helper behavior is semantically closed, internal/final source methods provide a lawful devirtualization path.

Examples:

- BTree node count/key/child projections;
- RopeNode cached metrics;
- persistent-vector node lane access;
- private heap parent/child arithmetic;
- collection iterator cursor fields.

Do not mark public overridable behavior final solely for optimization.

## 4. Static implementation parameters

Node fanout, rope leaf target, trie branching factor, and hybrid-search thresholds can be static implementation constants.

They should not become public generic type identity merely to force specialization.

`Vector<T,N>` demonstrates static integer parameters, but current static typing deliberately does not promise unrestricted symbolic arithmetic. New collections should not require type-level `N+1`/`N*32` machinery.

## 5. Compiler-private shape facts

The compiler may carry facts that do not need public language syntax:

```text
exact sequence length
known-empty builder
known-singleton builder
index range 0 <= i < size
storage initialized-prefix length
concrete iterator/cursor kind
non-escaping temporary collection
immutable/final field projection
```

These facts can drive specialization without exposing representation to users.

## 6. Nonescaping collection-builder scalarization

Many source methods deliberately use ordinary collection values as mechanical temporaries.

Examples:

```telos
let replacement = List<T>()
replacement.append(value)
rawReplaceSlice(i, i, replacement)
```

or:

```telos
let out = List<T>()
for x in source { out.append(f(x)) }
return out
```

When the builder does not escape, the compiler may represent it virtually:

- zero elements;
- one/few scalar elements;
- reserved mutable lane;
- materialize only at an escaping boundary.

This generalizes beyond List mutation:

- argument/rest packing;
- tiny intermediate collection transforms;
- BTree split helper vectors if used;
- RopeBuilder short part lists;
- parser/compiler temporary lists.

## 7. Capacity propagation

Known source size or a safe upper bound can be propagated into builder allocation:

```text
source exact size N
  -> List.withCapacity(N)
  -> one reservation
```

Potential fact sources:

- `Vector<T,N>`;
- Array/Slice size;
- Range with statically/easily known bounded size;
- Map/Set size for one-to-one transforms;
- exact-size internal iterators;
- product positional arity.

Do not publicly add an `ExactSizeIterate` capability solely for compiler convenience. Start with private analysis facts; add public capability only if APIs also benefit.

## 8. Concrete iterator specialization

`Iterate` remains ordinary source protocol.

When the concrete cursor is known and lawful dispatch cannot change, compiler may inline/devirtualize:

```text
source.iter
cursor.next
```

Targets:

- List/Array/Vector/Slice;
- BTreeMap/BTreeSet;
- RopeChunkIter;
- persistent-vector leaf iterator;
- Range.

This is one of the highest-leverage ways to keep collection policy source-authored without paying repeated dynamic send cost in tight loops.

## 9. Loop fusion under callback-order proof

Source chains such as:

```text
source.map(f).filter(p).toList
```

may become one loop when the compiler proves:

- no intermediate object identity is observed;
- callback evaluation count/order is unchanged;
- errors/non-local exits occur at the same logical element;
- source mutation checks retain equivalent timing;
- boundedness/termination semantics are preserved.

Fusion is a general Iterate optimization, never a special Map/List opcode.

## 10. Text concatenation regions

Repeated immutable String concatenation is a source-level pattern the compiler can optimize without changing String semantics.

Candidate region:

```telos
a + b + c + dynamic.toString + d
```

Lower to one internal builder/raw-join plan when:

- operand evaluation order is preserved;
- each required `toString` runs exactly once in source order;
- failure happens at the same operand;
- the final result remains one String.

Rope construction should remain explicit. The compiler must not silently return Rope where String is expected.

## 11. Text capability split

Current `Text.asSubstring -> Substring` makes contiguous storage part of the general Text contract.

For source-level Rope and future segmented text, prefer:

```telos
trait Text {
  type Chars
  type Bytes
  byteCount -> Int
  charCount -> Int
  isEmpty -> Bool
  chars -> Chars
  utf8 -> Bytes
}

trait ContiguousText where Self |= Text {
  asSubstring -> Substring
}
```

This is a semantic/API change requiring ratification, not merely an optimization.

## 12. Indexed sequence capabilities

Generic algorithms over List/Array/Vector/Slice currently repeat similar surface assumptions.

Potential source traits:

```text
IndexedSequence
MutableIndexedSequence
ContiguousSequence
```

These give generic algorithms a typed capability while concrete implementations remain independently represented.

Compiler can devirtualize final concrete conformances in specialized contexts.

## 13. Stable evidence reuse beyond BTreeMap

Frozen ordering is reusable for any state whose representation encodes historical comparisons:

- BinaryHeap;
- RangeMap;
- IntervalTree;
- sorted persistent tables;
- future ordered caches/indexes.

Do not make each type invent its own behavior-world lease.

## 14. Effect/observability discipline

Optimization can change internal allocations and mechanical operations but must not silently change observable user callbacks.

Sensitive callbacks:

- `<=>` / reflected comparison;
- Hash/Eq key witnesses;
- `toString` conversion;
- predicates/mappers/reducers;
- iterator `next` when user-defined;
- error-producing conversion hooks.

### Comparison count

BTree node search policy changes comparison count/order.

One of these must be ratified:

1. collection ordering capability has an effect/purity contract; or
2. sorted collection semantics do not promise a specific comparison activation count/order beyond lawful results.

The compiler must not decide this accidentally.

## 15. Ownership/consuming operations

Copy-freeze is the baseline because ordinary aliases remain valid.

A future language-level consuming/ownership mechanism could enable:

- zero-copy BoundedStorage seal;
- consuming mutable->persistent collection freeze;
- builder buffer transfer;
- RopeBuilder chunk transfer.

Do not introduce affine ownership solely to speed collections.

## 16. Static evaluation

Source-defined algorithms should be eligible for compile-time execution when all inputs/callbacks are static-eligible.

Useful targets:

- small BTreeMap/BTreeSet constants;
- lookup tables;
- BitSet masks;
- persistent vectors for compiler metadata;
- Rope assembly from static source fragments;
- radix keyword tables.

Static execution should run the same semantic source algorithm, not a separate host implementation.

## 17. Avoid collection-specific syntax

Do not add:

- B-tree literals;
- Rope literals distinct from existing String/text syntax;
- node/split/rotation syntax;
- unsafe collection indexing syntax;
- collection-specific ownership annotations;
- fanout as mandatory public generic parameter.

Ordinary Telos should remain capable of expressing these algorithms.

## 18. Language-assistance acceptance rule

A language feature is justified by this program only when it:

1. has coherent semantics beyond one collection;
2. improves expressiveness/safety or enables a broad optimization class;
3. does not expose implementation tuning as public type identity;
4. integrates with existing evidence/dispatch/static-evaluation systems;
5. has independent tests outside the collection that motivated it.
