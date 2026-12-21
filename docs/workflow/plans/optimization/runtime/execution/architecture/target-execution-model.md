# Target runtime execution model

## Goal

The M2 Telos interpreter should execute prevalidated/prepared facts rather than reconstructing semantic structure on every operation.

The generic runtime remains the complete fallback.

## 1. Ordinary invocation

### In-memory shape

Use opt.call.predecoded-call-sites's sparse invoke-site design:

```text
compact ip -> invoke-site index
sparse invoke-site:
  prepared selector shape
  send boundary
  environment recipe ref
  mutable IC
```

Do not pay a full IC slot for non-invoke bytecodes.

Do not duplicate prepared shape into artifacts initially; reconstruct it once during materialization.

### Warm path

```text
prepared site
 -> receiver behavior guard
 -> dispatch-world generation guard
 -> IC hit
 -> selected activation
```

Miss:

```text
canonical generic resolver
 -> refill
 -> selected activation
```

## 2. Numeric operations

The first specialized tier is compiler-authorized, not speculative.

```text
semantic bilateral plan proves one exact candidate
 -> guarded Int fast instruction
 -> same canonical numeric helper
 -> success jumps over existing bilateral sequence

guard miss
 -> existing bilateral sequence unchanged
```

Only after this proves useful should two-candidate adaptive quickening be considered.

## 3. Compiler-selected callable targets

Use one stable executable-callable target pool:

```text
StableCallableRef / stable owner authority
 -> lazy VM-local resolved target cache
 -> selected activation
```

Start with `ExecutableTraitSelectionTarget::Callable`.

DataComponent remains a component projection, not a callable.

## 4. Callable capabilities

### Live exact Family

```text
receiver + selector/access authority
+ owned prepared invocation shape
+ disposable {method, world_generation} cache
```

Valid cache hit skips hierarchy lookup.

Generation mismatch runs the existing live resolver and refills.

Route heads re-associate with the captured current world's frozen arm view.

### BoundMethod

Retains its frozen binding and receiver.

No current-world target cache is added.

### Pattern Family

Remains dynamic and separate.

## 5. Data/product execution

LANG005 product virtualization is already enabled.

```text
virtual product -> scalar Value frame slots

materialized Data:
  descriptor
  ProductLayout
  ProductStorage
```

opt.data.component-field-access-specialization makes materialized component projection one-pass.

opt.data.compact-immutable-values may add `CompactDataI32` only for residual eligible one-field Data after attribution.

## 6. Interpreter frame state

Stage A target:

```text
read only closure/ip/stack_offset/generation
instead of Copy-ing the full CallFrame each opcode
```

Canonical IP writes remain unchanged.

Only after assembly/profile proof may Stage B introduce a local IP cursor keyed by:

```text
current fiber + frame index + frame generation
```

Never by closure alone.

## 7. Runtime service

Do not hide execution control, GC and reactor behind one semantic bit.

### Execution control

Disabled -> cheap Option branch.

First opt.runtime.safepoint-polling-fast-path patch preserves exact current step/cancellation/deadline behavior.

### GC

Legal safepoint remains at dispatch boundary.

### Reactor

```text
worker/external completion -> atomic ingress signal + existing wake
pollable/timer sources     -> bounded bytecode poll cadence
no sources                 -> no channel/OS probe
```

opt.heap.guest-allocation-and-collection separately removes periodic allocation-limit heap refresh after byte accounting becomes mutation-correct.

## 8. DispatchKey

Current `Value.meta` has no reserved field:

```text
tag 0..7
Some depth 8..39
SPEC 40..63
```

opt.runtime.dispatch-key-inline-cache-guard uses SPEC as:

```text
wrapped   -> Some specialization
unwrapped -> optional DispatchKey
```

DispatchKey is non-semantic optimization metadata and is ignored by guest-visible sameness/equality/hash.

UNKNOWN remains a correct slow path.

## 9. Residual compact Data

If authorized by evidence:

```text
CompactDataI32 payload:
  descriptor u32
  signed component i32
```

No meta-bit consumption.

Heap fallback remains canonical for ineligible/out-of-range values.

## 10. Invalidation classes

Keep identities distinct:

```text
behavior identity
dispatch-world generation
stable executable target identity
frozen capability binding
representation descriptor identity
```

Examples:

- ordinary IC: behavior + world;
- selected current-world target: target + world;
- live Family: Family authority + world;
- BoundMethod: frozen binding, no current-world invalidation;
- compact Data: descriptor identity.

## 11. Activation seam

Prepared shape, target resolution and activation are separate phases.

Conceptually:

```text
prepare invocation
 -> resolve/cache target
 -> activate selected binding
```

Ordinary IC hits, opt.call.statically-selected-direct-invoke selected calls and opt.call.bound-exact-call-fast-path exact Family cache hits should reuse selected activation where their semantics are identical.

Their authority types remain separate.

## 12. Source-free execution

Every optimization is either:

- represented by durable stable semantic identity; or
- deterministically reconstructed at artifact materialization.

VM handles, world generations, IC state, DispatchKeys and quickening history are never portable authority.

## 13. Future Tier 2

Only after M2 is stable:

```text
verified bytecode/basic blocks
 -> baseline Cranelift spike
 -> same prepared sites/guards/runtime helpers
 -> explicit safepoints
 -> side exit to interpreter
```

No native tier should implement a second selector/type/bilateral resolver.
