# Runtime optimization source and symbol index

## Purpose

This is the implementer's quick source map. Revalidate all entries against HEAD before editing; the branch is active.

## Ordinary invocation

### `telos-core/src/vm/dispatch.rs::invoke_at`

Current responsibilities include:

- stack receiver window;
- existential unwrap;
- receiver class derivation;
- selector constant load;
- runtime invocation-layout reconstruction;
- source span;
- dispatch-world capture;
- executable send-site row;
- selector base/kind decode;
- UnboundFamily/Family gateways;
- call environment materialization;
- subscript Family handling;
- ordinary IC probe;
- world lookup;
- rest/dNU path;
- selected activation.

Tickets: opt.call.predecoded-call-sites, opt.call.statically-selected-direct-invoke, opt.runtime.dispatch-key-inline-cache-guard.

### `telos-core/src/vm/send.rs::invocation_layout_for_selector`

Reconstructs positional/label layout from selector structure.

Ticket: opt.call.predecoded-call-sites.

### `telos-core/src/chunk.rs::ExecutableSendSite`

Carries Proven/Checked/Unrecorded caller-boundary metadata.

Tickets: opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke. Structured invocation-site metadata should reference/reuse this rather than replace caller-boundary semantics.

### `telos-core/src/chunk.rs::ExecutableSemanticPool`

Already carries:

- call-environment recipes;
- associated targets/caches;
- Family descriptors;
- trait invocations;
- runtime trait invocation projections;
- data specs/constructions/caches.

Tickets: opt.call.predecoded-call-sites/opt.call.statically-selected-direct-invoke/opt.call.bound-exact-call-fast-path/opt.data.component-field-access-specialization.

## Bilateral operators

### `telos-core/src/compiler/lib/expr.rs`

Important symbols/logic:

- semantic `bilateral_plans`;
- `emit_bilateral_candidate`;
- `BilateralPreferReflected`;
- `TryInvokeExact`;
- `JumpIfUnsupported`;
- `ArmBilateralCandidate`;
- `DisarmBilateralCandidate`;
- `RaiseUnsupported`;
- `ValidateOrdering`.

Current compiler can already:

- prove one orientation non-executable;
- emit only the viable candidate;
- use ordinary Invoke when a candidate needs a call environment;
- retain exact lookup for residual dynamic candidate.

Ticket: opt.runtime.numeric-operator-specialization.

### `telos-core/src/primitive/number.rs`

Existing immediate `i64` arithmetic lanes and exact BigInt kernels.

Ticket: opt.runtime.numeric-operator-specialization plus opt.runtime.numeric-native-boundaries-and-value-operations for borrowed BigInt work.

## Exact selected execution

### `telos-core/src/chunk.rs::ExecutableTraitInvocationSpec`

Runtime-only projection of semantic trait selection.

Contains exact selected callable/data-component target and runtime recipes.

Ticket: opt.call.statically-selected-direct-invoke/opt.data.component-field-access-specialization.

### `ExecutableTraitSelectionTarget`

Variants:

- `Callable`;
- `DataComponent`.

This is an existing exact-target boundary.

### `AssociatedTargetCache`

Stores receiver/method/world version for associated targets. Useful precedent for lazy materialized target caches.

Ticket: opt.call.statically-selected-direct-invoke.

### Module function direct-call plan

`docs/implementation-spec/type-system-and-callables/plans/P3-module-functions.md::T6`

Defines executable target-pool and selected activation architecture.

Ticket: opt.call.statically-selected-direct-invoke should reuse/generalize.

## Bound callable / Family

### `telos-core/src/vm/send.rs::activate_function`

Function/callable activation entry.

### `selectors_for_bound_method_family`

Builds candidate selector/layout rows for bound method family patterns.

### Family activation helpers

Trace exact vs pattern Family separately.

Ticket: opt.call.bound-exact-call-fast-path.

## Data/products

### `telos-core/src/data.rs::RuntimeDataDescriptor`

Fields include:

- `semantic_owner`;
- `runtime_id`;
- `behavior_class`;
- `exact_type`;
- `layout`;
- `component_slots`;
- `represented_slots`.

This already separates semantic identity from physical product layout.

### `RuntimeDataRegistry`

Interns descriptors by declaration/exact type and maps behavior class/declaration.

### `telos-core/src/vm/data.rs::get_or_bind_data_descriptor`

Materializes or reuses exact runtime descriptor.

### `construct_data_value`

Current behavior:

```text
descriptor
 -> ProductLayout
 -> nullary? DataSingleton
 -> ProductStorage::from_values
 -> Object::Data allocation
 -> Value::obj
```

### `get_data_component`

Current behavior:

```text
receiver ObjRef
 -> Object::Data
 -> descriptor
 -> ProductLayout
 -> component slot mapping
 -> represented-slot check
 -> ProductStorage::load_component
```

### `get_data_product_slot`

Exact specialization-local projection; also supports Pack view.

Tickets: opt.data.component-field-access-specialization/opt.data.compact-immutable-values/opt.heap.ecom-allocation-gc-pressure.

### `telos-core/src/compiler/lib/product_opt.rs` — implemented LANG005 optimizer

Current source includes:

- `ProductOptimizationMode::Enabled` by default;
- `ProductFunctionPlan`;
- `VirtualProductKind::{Data, Tuple, Record, Variant}`;
- scalar leaf Value frame slots;
- `ProductOptimizationDecision::{Virtualize, Materialize}`;
- explicit `MaterializationReason`;
- allocation sinking/rematerialization.

Current LANG005 checkpoint records C0–C5 complete.

opt.runtime.ecom-attribution/opt.data.compact-immutable-values instrument these existing decisions. Do not create another optimizer.

## Interpreter loop

### `telos-core/src/vm/dispatch.rs::run_until_inner`

Already hoists `Rc<Callable>`.

Tickets: opt.bytecode.interpreter-frame-registerization/opt.runtime.safepoint-polling-fast-path.

### `telos-core/src/vm/gc.rs::service_gc_safepoint`

Current:

```rust
self.reactor.poll_ingress_safepoint(32);
if self.heap.gc_due_at_safepoint() {
    self.force_gc();
}
```

Ticket: opt.runtime.safepoint-polling-fast-path.

## Value/dispatch guard

### `telos-core/src/value/repr.rs`
### `Value::class`
### `telos-core/src/chunk.rs::InlineCache`

Current meta layout:

```text
0..7 tag
8..39 Some depth
40..63 Some specialization / SPEC_MASK
```

There are no reserved bits. opt.runtime.dispatch-key-inline-cache-guard must use the depth-discriminated SPEC/DispatchKey design and mask key metadata from guest sameness.

opt.call.predecoded-call-sites may move `InlineCache` from the dense per-opcode array into sparse invoke-site records.

## Heap/GC

### `telos-core/src/heap/mod.rs`

Object allocation, estimated logical bytes, collection thresholds.

### `VM::force_gc`

Root capture/collection integration.

Tickets: opt.heap.ecom-allocation-gc-pressure, with opt.heap.guest-allocation-and-collection/MEMM001 authority.
