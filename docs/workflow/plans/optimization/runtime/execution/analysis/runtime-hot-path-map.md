# Runtime hot-path source map

This map identifies the current source seams the RTO tickets are expected to modify or instrument. Line numbers are intentionally secondary to symbol names because the branch is active.

## Interpreter loop

### `telos-core/src/vm/dispatch.rs::run_until_inner`

Current strengths:

- hoists `Rc<Callable>` behind a closure-id guard;
- reads opcode from the hoisted callable;
- compiles per-opcode tracing out unless the feature is enabled;
- services GC only at a coherent interpreter boundary.

Residual work:

- `check_execution_control()` is reached each interpreter iteration;
- `service_gc_safepoint()` is reached each interpreter iteration;
- frame/IP/stack-offset state is read from the frame structure each iteration;
- dispatch remains a Rust `match` over `Bytecode`.

Owned by opt.bytecode.interpreter-frame-registerization/opt.runtime.safepoint-polling-fast-path after opt.runtime.ecom-attribution establishes magnitude.

## Ordinary send

### `telos-core/src/vm/dispatch.rs::invoke_at`

Current sequence includes:

1. locate receiver window;
2. unwrap existential receiver;
3. compute `receiver.class(self)`;
4. load selector constant;
5. derive `InvocationLayout`;
6. read source span;
7. capture dispatch world for the send site;
8. read executable send-site metadata;
9. decode selector base/kind for Family/special handling;
10. possibly materialize type/conformance environment;
11. probe monomorphic inline cache;
12. on miss perform world lookup/rest fallback/dNU;
13. activate selected method.

The inline cache is real, but it does not by itself make the prefix above cheap.

opt.call.predecoded-call-sites moves structural call metadata out of this path. opt.call.statically-selected-direct-invoke adds direct selected execution. opt.runtime.dispatch-key-inline-cache-guard makes the receiver cache guard cheaper.

## Selector and invocation shape

### `telos-core/src/vm/send.rs::invocation_layout_for_selector`

The runtime derives structural positional count and labels by decoding the encoded selector. `InvocationLayout` owns label storage; several paths clone or rebuild it.

### `telos-core/src/method/mod.rs::decode_selector`

Decoding yields owned selector structure. This is appropriate for cold/reflection paths, but not as the representation of a hot executable call site.

### `telos-core/src/method/object.rs::InvocationLayout`

This remains the semantic/runtime authority for physical lanes. opt.call.predecoded-call-sites should create a compact executable form or shared interned layout rather than introducing a conflicting lane model.

## Call activation

### `telos-core/src/vm/send.rs::call_selected_method_at_site`
### `call_method_with_selector_as_and_environments_and_boundary`
### legacy/shape primitive activation helpers

The activation stack carries:

- access authorization;
- selector identity;
- invocation layout;
- source range;
- runtime type environment;
- conformance environment;
- checked return boundary;
- selected-send/world context;
- native reentry context where relevant.

This machinery is semantically necessary in the general case. opt.call.statically-selected-direct-invoke/opt.call.bound-exact-call-fast-path/opt.bytecode.interpreter-frame-registerization aim to make the proven-empty/proven-selected common cases cheaper without deleting the general path.

## Bytecode and chunk

### `telos-core/src/bytecode.rs::Bytecode`

Existing fused instructions prove the repository accepts behavior-invariant bytecode specialization. New specialization must preserve branch targets, source spans, cache ownership and artifact validation.

### `telos-core/src/chunk.rs::Chunk`

Chunk already stores parallel executable metadata, send-site semantics and inline-cache side tables. opt.call.predecoded-call-sites should extend this executable metadata rather than create a VM-global side database keyed by source ranges.

## Numeric execution

### Compiler bilateral lowering — `telos-core/src/compiler/lib/expr.rs`

Current operator lowering already has a dedicated bilateral state machine:

- semantic `bilateral_plans`;
- `BilateralPreferReflected`;
- `ArmBilateralCandidate`;
- `TryInvokeExact`;
- `DisarmBilateralCandidate`;
- `JumpIfUnsupported`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

The compiler can remove one candidate when semantic lowering proves it non-executable.

Therefore opt.runtime.numeric-operator-specialization optimizes the **remaining emitted bilateral execution**, not a hypothetical ordinary-send-only operator path.

### Numeric kernels — `primitive/number.rs`, `primitive/int.rs`

Immediate integer fast lanes already exist inside native numeric operations and promote to exact `BigInt` kernels on overflow.

The key measurement is how much work happens before those lanes:

```text
bilateral preference/candidate bytecodes
 -> exact lookup or selected Invoke
 -> frame/native activation
 -> immediate numeric helper
```

BigInt cloning remains separate opt.runtime.numeric-native-boundaries-and-value-operations work.

## Field/component and product access

### Data — existing direct bytecodes

Current bytecodes include:

- `ConstructData`;
- `LoadDataSingleton`;
- `GetDataComponent`;
- `GetDataProductSlot`.

Current `GetDataComponent` performs direct Data/ProductStorage projection, not ordinary method dispatch.

Its materialized path may still perform:

```text
Object::Data classification
 -> RuntimeDataDescriptor lookup
 -> component_slots mapping
 -> represented_slots check
 -> ProductLayout / ProductStorage access
```

and some fallback paths repeat classification/lookup.

opt.data.component-field-access-specialization targets this residual descriptor/layout/projection work and integration with LANG005 virtual products.

### Ordinary class fields / ADT payloads

Keep separate from Data components. `GetField` and ADT payload bytecodes have different representation and guard rules.

### LANG005 product optimizer

LANG005.C1.P2 already defines virtual products/scalar component slots.

For virtualized Data, the best component read is a scalar local read, not a faster `GetDataComponent`.

## Value behavior identity

### `telos-core/src/value/mod.rs::Value::class`
### `telos-core/src/value/repr.rs`
### `telos-core/src/chunk.rs::InlineCache`

A warm ordinary send currently needs behavior identity before the IC predicate. PERF004's DispatchKey **concept** remains the starting point, but its old claim that the upper 24 metadata bits are reserved is stale: current `Value` uses them for Some specialization. opt.runtime.dispatch-key-inline-cache-guard defines the corrected depth-discriminated layout and semantic-metadata masking.

## Heap and GC

### `telos-core/src/heap/mod.rs`
### `telos-core/src/vm/gc.rs::service_gc_safepoint`
### `VM::force_gc`

Existing opt.heap.guest-allocation-and-collection documents stale mutation accounting and object-count pressure. opt.heap.ecom-allocation-gc-pressure narrows the first runtime-opt question to Ecom: what object kinds/bytes are produced per pricing iteration, and what fraction of measured time is allocation/collection?

## Family and exact callable capabilities

### Live `FamilyObject`

Current fields include receiver, exact selector/pattern, access/publication authority, conditional rows and optional trait evidence.

For exact Family, `ExactFamilyAuthority` stores selector/access/origin. Current source explicitly states that a live Family retains a contract dependency, **not an old Method or world**.

Repeated exact Family invocation can therefore cache a resolved target only under current-world/version authority.

### Frozen `BoundMethodObject`

Stores Method/route head, capture-time route-arm snapshot, receiver and conformance environment.

This is already a frozen binding and activates through `activate_bound_method`.

### MethodFamily/BoundMethodFamily

Captured immutable snapshots with their own semantics.

Pricing's `let apply = &policy.apply(_)` must be traced to one of these runtime representations. opt.call.bound-exact-call-fast-path optimizes the actual representation without collapsing their semantic differences.

## Compiler/lowering seams

### `telos-core/src/compiler/lib/`
### executable semantic lowering under `telos-core/src/modules/semantic_lowering/`
### compiler artifact executable prototype schema

opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke require lowering work, not only VM changes. The executable must carry structured call-site identity so loaded artifacts receive the same optimization as source-compiled execution. Any wire/schema change must be versioned and validated; source-only hidden metadata is not sufficient.


## Concrete current ordinary-send trace

The current `invoke_at` implementation makes the optimization opportunity unusually clear. For a fixed ordinary call site, the repeated sequence is approximately:

```text
stack window
  -> unwrap existential
  -> receiver.class(self)
  -> constant-pool selector
  -> invocation_layout_for_selector(selector, arity)
  -> source span
  -> capture dispatch world
  -> dispatch_send_site_at(cache_ip)
  -> decode_selector(resolve_symbol(selector))
  -> Family/UnboundFamily special-case classification
  -> optional runtime type environment materialization
  -> optional runtime conformance environment materialization
  -> subscript/Family special-case
  -> monomorphic cache probe
```

Only at that point can the ordinary direct-method cache hit be used.

Even the cached-rest-method branch decodes the selector again to recover positional and label structure.

This trace should be the baseline against which opt.call.predecoded-call-sites is implemented. The desired warm fixed-arity non-Family path is closer to:

```text
stack window
  -> receiver behavior key
  -> site/world guard
  -> cache hit
  -> selected activation
```

Every removed step must either move to lowering/admission or remain on the miss/slow path.

## Existing executable-semantic infrastructure is already suitable

`Chunk::ExecutableSemanticPool` already carries many typed runtime projections:

- data construction specs and descriptor caches;
- call-environment recipes;
- associated invocation targets and caches;
- Family descriptors/candidate sets;
- full and runtime-projected trait invocation specs;
- exact trait selection targets;
- runtime type recipes.

This is important because opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke do not need to invent a parallel metadata subsystem. The preferred direction is to add a small invocation-site projection beside the existing semantic pool and portable artifact representation.

## Selected-call precedent

`ExecutableTraitInvocationSpec` already demonstrates the desired architectural pattern:

```text
semantic proof product
  -> runtime-only executable projection
  -> VM consumes exact selection without checker search state
```

opt.call.statically-selected-direct-invoke generalizes this principle to more compiler-proven exact call sites.

## Existential requirement path as a warning

The current existential requirement execution path still interns/encodes a requirement selector and calls `invocation_layout_for_selector` before invoking an already selected world binding.

That path is semantically richer than an ordinary call, but it shows why predecoded invocation layout should be a reusable executable concept across:

- ordinary sends;
- trait-selected sends;
- existential requirement sends;
- bound Family calls.

Avoid fixing only `invoke_at` while leaving other exact selected paths to rebuild the same selector shape.

## Hot-path classification table

| Work | Runtime-dependent? | Move out of hot path? |
|---|---:|---:|
| receiver value | yes | no |
| receiver behavior identity | yes | make cheaper, opt.runtime.dispatch-key-inline-cache-guard |
| exact selector identity | no | yes, site metadata |
| selector base/kind | no | yes |
| positional/label layout | no | yes |
| send boundary classification | no | yes |
| source range | no | already indexed |
| current/captured dispatch world | yes | cannot remove; can make guard/capture cheaper |
| exact method target | sometimes compiler-proven | opt.call.statically-selected-direct-invoke |
| generic environment | sometimes runtime-dependent | precompute recipe; materialize only if needed |
| checked argument/result validation | value-dependent | retain where required |
| route predicate admission | value-dependent | retain; immutable route-shape validation moves elsewhere |
| dNU/interception | miss/semantic dependent | retain slow path |
