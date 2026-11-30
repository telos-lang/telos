# List splice lowering and temporary-elision specification

## Existing semantic authority

TDR-0075 intentionally admits one general identity-preserving variable-length List mutation seam:

```text
List.rawReplaceSlice(start, end, replacementList)
```

Public List mutation verbs derive from that seam in Telos source.

This specification improves their compiled representation **without** adding new List selectors.

## Motivating source patterns

Current List source uses:

```telos
prepend(value):
  tmp = List<T>()
  tmp.rawPush(value)
  rawReplaceSlice(0,0,tmp)

remove(at:i):
  tmp = List<T>()
  rawReplaceSlice(i,i+1,tmp)
```

Similar patterns occur in insert/pop/clear.

## Compiler analysis

Recognize a replacement List as virtual only when all of the following hold:

1. allocation is local to the current compilation region;
2. no reference escapes before splice;
3. only construction/capacity/rawPush operations with compiler-known semantics occur;
4. no reflection/identity observation targets the temporary;
5. no user callback executes between construction and splice in a way that can capture it;
6. control-flow joins preserve one analyzable virtual content state.

Initial accepted states:

```text
VirtualList::Empty
VirtualList::One(Value)
VirtualList::Materialized(ObjRef)
```

Do not begin with arbitrary virtual-length Lists.

## Lowering

The source call remains semantically `rawReplaceSlice`.

Compiler may emit an internal replacement-kind operand or an optimized primitive invocation path:

```text
splice(receiver,start,end,Empty)
splice(receiver,start,end,One(value))
splice(receiver,start,end,ExistingList(id))
```

This representation is VM/compiler-private. It is not a Telos method family.

## Runtime implementation

Inside the existing splice authority:

### Empty replacement

- `start == end`: no structural change;
- `end == len`: truncate;
- `end == start + 1`: Vec::remove;
- otherwise drain/splice empty.

### One replacement

- replace one with one: indexed set;
- insertion (`start == end`): Vec::insert;
- larger removed span: splice one value.

### Existing List

Preserve current snapshot-before-mutable-borrow semantics, including self-replacement.

## Allocation failure

Growing operations must reserve required destination capacity before mutation.

Failures leave the receiver unchanged.

Virtual Empty never allocates.

Virtual One may require one destination reservation but no replacement List allocation.

## Mutation/iterator semantics

Optimization does not redefine which public List operations count as mutation.

If List later gains a mutation-version iterator discipline, the optimized splice must trigger exactly the same event as source execution.

## Callback discipline

Splice itself executes no user code.

The optimization must not absorb or reorder:

- replacement-value evaluation;
- index normalization/error evaluation;
- any source callback before the splice.

## Generalization

The virtual short-list representation may later benefit:

- rest-argument packs;
- short collection literals;
- exact small `collect` results;
- compiler/frontend temporary lists.

Any generalization must retain distinct semantic finalization boundaries.

## Verification

Test optimized versus disabled lowering for:

- prepend/insert at every boundary;
- remove/pop/clear;
- malformed/negative indexes through public source normalization;
- replacement element holding object references across GC;
- allocation-limit failure;
- empty and one-element Lists;
- source code where temporary escapes (must materialize);
- self-replacement with a real List (must keep snapshot behavior).

## Performance probe

Measure:

- allocations/op;
- bytes/op;
- ns/op;
- VM instructions/op;
- splice-shape counts.

Sizes:

```text
0, 1, 8, 64, 1k, 10k
```

Positions:

```text
front, middle, back
```

The optimization succeeds if it removes replacement-temporary allocation and materially improves small/front mutations without regressing general splice.
