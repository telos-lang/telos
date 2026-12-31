# Frozen bilateral dispatch capability

## Implemented representation in COLL007.C1.P11

The body of `FrozenOrder.capture` contains one comparison of two values
of the same constrained type. Semantic analysis checks that expression
and selects both orientations using the normal bilateral dispatch plan.
The compiler emits the operator as a nested prototype with two parameters
and no captured values. Its instructions carry the checked calls, decline
targets, preference and result checks. The factory belongs to the builtin
Universe. Package declarations with similar names have no special behavior.

On each factory invocation the VM leases the current immutable dispatch
world, binds the lexical type environment and refreshes family witnesses
against that world. The resulting block keeps all three together. When it
executes a bilateral comparison, both lookups and subclass preference use
that world. User methods called by the comparison still execute ordinary
sends in their own frames. The existing decline protocol tries the other
orientation when allowed. The VM validates the result and the Telos
wrapper rejects `Ordering::Unordered` before a collection publishes an edit.

Portable images carry the builtin factory's stable callable identity and
the checked nested prototype. Validation checks the method installation.
Readmission checks the template before enabling acquisition. A live
comparison already bound to a world cannot be serialized as a template.
The first acquisition after loading the image leases the new VM's world.

A persistent update shares the order, as do freeze, thaw and empty
descendants. This can keep earlier method tables and their traced objects
alive. The lease uses the VM's existing historical world roots. It neither
blocks publication nor holds a global lock. When the last holder disappears,
ordinary world and heap reclamation apply. No tree node or heap operation
has a special VM instruction.

The remaining sections describe the design and its broader test matrix.

## Motivation

`FrozenOrder<K>` needs stable execution of the ordinary bilateral `<=>` operation. The required mechanism is not specific to ordering: Telos has multiple bilateral operators whose semantics include direct/reflected candidates, preference, private `unsupported()` decline, call-boundary evidence, and one DispatchWorld lease.

Therefore the lower-layer reusable abstraction should be a **frozen bilateral dispatch capability**. `FrozenOrder` is a typed library wrapper around the compare instance of that capability.

## Existing authority to reuse

The implementation must reuse:

- semantic `BilateralDispatchPlan`;
- compiler `emit_bilateral_candidate` proven/residual distinction;
- `ExecutableTraitInvocationSpec` for proven trait-selected calls;
- `RuntimeConformanceSlot` for materialized witness bindings;
- `ExecutableSendSite` for caller-boundary metadata;
- `DispatchWorldCapture` / immutable `DispatchWorld`;
- existing bilateral preference and private-decline mechanics;
- compare-specific `ValidateOrdering` behavior at the FrozenOrder layer.

## Internal runtime shape

Conceptual—not yet a public language class:

```text
FrozenBilateralCapability
  world: retained DispatchWorld
  direct: FrozenBilateralCandidate
  reflected: FrozenBilateralCandidate
  directSelector
  reflectedSelector
  preference policy
  reflected result transform
  materialized operand type environment

FrozenBilateralCandidate
  Refuted
  ProvenTrait(RuntimeConformanceSlot + send boundary)
  ProvenResolved(exact frozen binding + environments + send boundary)
  Residual(selector + send boundary)
```

Do not flatten all candidates into Method pointers. A trait-default or generic conformance call needs its exact type/conformance environments; a residual orientation needs world lookup rather than a preselected method.

## Capture product

A capture site needs a compiler-projected `FrozenBilateralCaptureSpec` derived from the same semantic analysis that would compile a hypothetical `L op R` expression.

Fields should include only executable lowering products, not checker search state:

```text
operator identity
left/right runtime type recipes
direct orientation capture recipe
reflected orientation capture recipe
reflected transform
direct/reflected ExecutableSendSite boundaries
```

For a proven trait orientation, retain/project the same `ExecutableTraitInvocationSpec` the compiler would have emitted at a normal operator site.

For residual orientation, retain selector + boundary; lookup occurs against the captured world.

## Capture timing

`FrozenOrder<K>.capture()` is evaluated once when a new sorted collection establishes its ordering relation.

Capture:

1. materializes K's type environment from the caller;
2. materializes any proven trait requirement/conformance slots against the caller environment;
3. captures the current DispatchWorld Arc once;
4. produces immutable capability state.

Persistent descendants reuse the same capability object/value.

## Runtime call

Conceptual helper:

```rust
invoke_frozen_bilateral(capability, left, right)
```

must reproduce compiler bilateral semantics:

1. establish preference using the captured world and operands;
2. try the preferred candidate;
3. if candidate is missing/privately declines, try the alternate candidate;
4. every residual lookup consults capability.world, never current VM world;
5. every proven candidate invokes its retained binding/environment;
6. checked call boundaries use retained ExecutableSendSite metadata;
7. apply reflected transform;
8. report ordinary Unsupported only after both permitted orientations exhaust.

## Preference

Do not store a single `DirectFirst` boolean unless semantic analysis proves preference independent of runtime operands.

The existing `BilateralPreferReflected` bytecode performs runtime preference logic. Extract/reuse its underlying helper so both bytecode execution and frozen capability invocation call one implementation.

That avoids semantic drift.

## Private decline

`unsupported()` inside an operator candidate is a private control transfer to the next bilateral orientation, not an arbitrary catchable error.

Frozen capability invocation must establish the same probe/control ownership as normal bilateral bytecode. Do not emulate this with `try/catch` in Telos source.

## Proven trait candidate

`RuntimeConformanceSlot` already retains:

- frozen binding (`method` + optional route arms);
- canonical selection identity;
- exact type environment;
- nested conformance environment.

This is the preferred runtime representation for a proven generic `PartialOrd.<=>` orientation.

Do not rediscover the conformance from K at comparison time.

## Residual reflected candidate

`PartialOrd` declares direct `<=>(_)`; the language's reflected `<=>(from:)` orientation is bilateral operator behavior and may be supplied through ordinary dispatch rather than the Ord witness itself.

Therefore the captured world remains necessary even when the direct trait witness is completely materialized.

## FrozenOrder wrapper

Conceptually:

```text
FrozenOrder<K>
  _compare: FrozenBilateralCapability<K,K,Ordering>

compare(left,right):
  result = _compare(left,right)
  validate result is Ordering
  reject Unordered because K |= Ord
  return result
```

`FrozenOrder` is allowed to remain an internal native/core class while the generalized frozen-bilateral capability stays VM-private initially.

## Semantic capture API

Preferred implementation path:

1. factor bilateral-plan projection so it can be requested by a compiler-known capability-capture site using static L/R types and one operator registry entry;
2. attach the resulting capture spec to `FrozenOrder.capture<K>()` lowering;
3. compiler emits one dedicated generic capability-construction opcode/intrinsic only if normal native-call metadata cannot carry the spec cleanly.

Do not special-case BTreeMap construction in the compiler.

## Generalization boundary

A future public API might expose frozen bilateral capabilities, but C01 does not require public syntax.

The implementation is accepted as reusable if:

- no type name or opcode mentions BTreeMap;
- the capability can represent any operator in the bilateral registry;
- compare-specific law validation remains outside the generic capability.

## Tests

Required runtime tests:

- direct-only proven candidate;
- reflected-only candidate;
- runtime reflected preference;
- direct decline then reflected success;
- reflected decline then direct success;
- both exhaust -> Unsupported;
- typed route head/arms frozen across publication;
- trait-default direct witness with nested conformance environment;
- W1 capability remains W1 after W2 publication;
- current ordinary operator expression uses W2;
- GC traces retained method/route/world handles.
