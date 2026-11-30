# Dispatch-guarded compiler fast paths for ordinary methods

## Problem

Collection optimization must not assume ordinary Methods are permanently fixed.

Relevant List operations are ordinary dispatch surfaces:

```text
List.class::call()
List#rawPush(_)
List#rawReplaceSlice(_,_,_)
```

They are not declared final merely because they are native/internal. Telos behavior publication can therefore change what an ordinary send resolves to in a later DispatchWorld.

An unconditional compiler rewrite from these sends to direct heap mechanics would violate live dispatch semantics.

## Reusable mechanism

Add one compiler/VM-private **exact-binding guard** usable by any optimization that erases an ordinary send.

Conceptual bytecode / executable semantic record:

```text
GuardExactBinding {
  receiverMode,
  selector,
  expectedCallable,
  fallbackOffset
}
```

At the guard point:

1. capture the DispatchWorld that an ordinary send at this source point would use;
2. resolve the same exact/rest route and receiver-class semantics as the ordinary send;
3. prove the selected binding is the canonical callable required by the fast path;
4. if yes, branch into fast mechanical lowering;
5. otherwise branch to the ordinary-send fallback.

This is not a source-visible operation.

## Why a global world-generation guard is insufficient

A coarse guard such as:

```text
world generation == generation at function entry
```

is safe only if the entire optimized region is observationally atomic with respect to behavior publication.

That is too restrictive for general source methods:

- intervening ordinary sends may run arbitrary user behavior;
- behavior publication may occur between two source sends;
- each ordinary send is defined relative to the world current at its own activation.

Therefore the initial mechanism guards at each erased send boundary.

## Staged virtualization for List splice temporaries

Source:

```telos
let mut tmp = List<T>()
tmp.rawPush(value)
receiver.rawReplaceSlice(start, end, tmp)
```

can remain virtual without requiring one frozen DispatchWorld.

### Stage 1 — constructor boundary

At the exact source point of `List<T>()`:

```text
guard List.class::call resolves to canonical List allocator
failure -> compile/execute ordinary constructor and mark tmp materialized
success -> tmp = VirtualList::Empty
```

The canonical constructor's only result is a fresh empty List. Because the binding is local and nonescaping, its object identity is not observable yet.

### Stage 2 — rawPush boundary

If tmp is still virtual:

```text
evaluate receiver/send boundary at original point
guard List#rawPush resolves to canonical rawPush
failure:
  materialize canonical empty List
  execute ordinary rawPush send in the current world
  tmp becomes materialized
success:
  evaluate the pushed value exactly once at the same source point
  tmp becomes VirtualList::One(value)
```

Why late materialization is lawful after guard failure:

- constructor guard previously proved the source constructor was canonical at its original activation;
- the hidden List did not escape between constructor and push;
- ordinary empty allocation has no guest-catchable allocation failure (D029);
- recreating that hidden canonical state later cannot expose a different object identity.

### Stage 3 — rawReplaceSlice boundary

If tmp remains virtual:

```text
evaluate receiver/start/end in source order
guard receiver's ordinary rawReplaceSlice resolution
failure:
  materialize canonical List from virtual Empty/One state
  execute ordinary rawReplaceSlice send in this current world
success:
  execute VM-private Empty/One splice mechanics
```

If the virtual state is `One(value)`, the materializer inserts the already-evaluated stored value mechanically. It does **not** re-run the earlier rawPush send: the Stage-2 guard proved that send canonical at its original activation.

## Receiver-class requirement

A method binding check alone may be insufficient when the mechanical fast path assumes a particular heap representation.

Example: `receiver.rawReplaceSlice` can only use `ListObject` mechanics when the receiver is represented as canonical List storage.

Initial fast path should therefore require:

```text
receiver runtime class/representation == canonical List representation
and current binding for selector == canonical rawReplaceSlice callable
```

A subclass/inherited call falls back unless the runtime has an explicit proof that the subclass shares the same representation and no overriding behavior applies.

Keep the initial rule exact and conservative.

## Exact-binding guard representation

Do not serialize runtime ObjRefs.

Executable side data should reference portable semantic identities:

```text
ExecutableDispatchGuardSpec {
  receiver: GuardReceiverRecipe,
  selector: Selector,
  expected: CallableId / native callable identity,
  side: instance | class,
}
```

At module load or guard execution, the VM resolves these identities in the current DispatchWorld and compares the actual binding/selected route.

Possible receiver recipes:

```text
CanonicalDeclarationClass(DeclarationId)
ExactRuntimeClass(DeclarationId)
StackReceiverExactClass(DeclarationId)
```

## Route / typed-arm behavior

The guard must use the same dispatch algorithm as the send being erased.

For a selector whose current binding is a typed route:

- fast path is admitted only if the route selection for the actual arguments resolves to the exact expected callable/arm and all required call-environment behavior is equivalent;
- otherwise fallback.

For the initial List raw operations, prefer requiring a direct canonical binding rather than implementing route specialization prematurely.

## Visibility and interception

An optimization must preserve any source semantics attached to ordinary invocation:

- viewer/visibility authority;
- interception/proxy hooks;
- call environment/generic evidence;
- doesNotUnderstand fallback;
- source-span error attribution.

If the mechanical fast path bypasses one of these facilities and it is observable for the candidate call, the guard must reject the fast path.

Internal visibility alone is **not** proof of non-overridability or non-interception.

## Guard API reuse

This mechanism should be designed once for:

- List short-temporary virtualization;
- generated/final-ish property projection when a member is still live rather than final;
- concrete iterator method devirtualization;
- source StringBuilder method inlining;
- stable storage helpers whose selectors remain ordinary Methods;
- other compiler specialization that erases a send.

It should not be List-specific.

## Interaction with truly final methods

If semantic lowering proves the exact member is `final` under the final-member specification, no DispatchWorld binding guard is needed for replacement of that member.

Finality proof should be consumed from canonical semantic metadata, not inferred from source spelling or native status.

This provides an optimization ladder:

```text
semantic finality -> direct fast path
ordinary live method -> exact-binding guard + fallback
unknown/complex route -> ordinary send
```

## Interaction with FrozenOrder

Do not conflate this guard with C01 frozen ordering.

- exact-binding guard preserves the semantics of **live ordinary sends** by checking the current world at each erased activation;
- FrozenOrder deliberately retains one historical world because persistent topology depends on historical comparisons.

They solve opposite lifetime problems but can share DispatchWorld lookup/binding infrastructure.

## VM-private materialization

Virtual List materialization requires generic mechanical operations:

```text
new canonical empty ListObject
optional push stored Value
```

This materialization is not an ordinary source constructor/rawPush send because the corresponding original sends were already individually proven canonical at their original activation points.

Do not expose it as a source primitive.

## Failure and GC

Materialized stored Values must remain GC roots while virtual.

Compiler/VM representation choices:

- keep the Value in a normal VM stack/local slot;
- or put it in traceable executable/frame side state.

Prefer ordinary stack/local storage.

Host allocation failure from ordinary canonical List materialization remains fatal/outside guest Error per D029.

## Control-flow restrictions

Initial virtualization remains intentionally narrow:

- no candidate crosses a loop backedge;
- no candidate crosses nested closure capture;
- no divergent branch with different virtual state;
- no multiple terminal uses;
- no arbitrary method use on the virtual object.

This keeps staged deoptimization reconstructible.

Later generalization can use CFG state merges if justified.

## Bytecode design options

### Option A — generalized guard bytecode

```text
GuardDispatchBinding(guardSpec, fallbackOffset)
```

Pros:

- reusable;
- local branch structure;
- explicit disassembly.

Cons:

- new bytecode and executable side table.

### Option B — VM-private TryFastPath instruction

One instruction performs guard + mechanical operation and branches/falls back.

Pros: compact.

Cons: tends to become collection-specific; reject unless generalized around a common operation class.

### Option C — guarded invocation metadata

Attach a fast-path recipe to an existing Invoke send site.

VM attempts fast recipe after resolving current binding; otherwise performs ordinary invocation.

Pros:

- naturally uses the send's captured DispatchWorld;
- avoids duplicate dispatch lookup;
- potentially best fit with existing send-site inline-cache machinery.

Cons:

- more invasive send-site metadata;
- virtual-object staged materialization still needs compiler state.

**Preferred investigation:** Option C first, because the VM already resolves/caches ordinary sends by class + world version. A fast recipe attached to the same send site can be activated only when the resolved binding is the canonical one, with ordinary dispatch as the built-in fallback.

## Test matrix

### Behavior publication

For each erased send boundary:

1. canonical world -> fast path;
2. publish constructor replacement before call -> fallback constructor behavior observed;
3. constructor canonical, publish rawPush replacement before push -> materialize + custom rawPush observed;
4. constructor/push canonical, publish rawReplaceSlice replacement before terminal use -> virtual state materializes + custom terminal send observed;
5. publish unrelated behavior -> fast path may continue if binding guard remains satisfied.

### Subclass / representation

- exact List receiver fast;
- subclass receiver fallback;
- overridden rawReplace fallback;
- inherited-but-representation-uncertain fallback.

### Value callbacks

- pushed value expression evaluated once at source point;
- value expression throws;
- value expression publishes behavior before terminal send;
- GC between stages.

### Differential

Optimization enabled/disabled must agree in output, callback trace, errors and behavior publication observations.

## Acceptance

No collection fast path may erase an ordinary Method send unless:

1. semantic finality proves it unchangeable; or
2. the fast path validates the current dispatch binding at the original activation boundary and has a faithful fallback/materialization path.
