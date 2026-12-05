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

Owned by RTO-007/RTO-008 after RTO-001 establishes magnitude.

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

RTO-002 moves structural call metadata out of this path. RTO-004 adds direct selected execution. RTO-010 makes the receiver cache guard cheaper.

## Selector and invocation shape

### `telos-core/src/vm/send.rs::invocation_layout_for_selector`

The runtime derives structural positional count and labels by decoding the encoded selector. `InvocationLayout` owns label storage; several paths clone or rebuild it.

### `telos-core/src/method/mod.rs::decode_selector`

Decoding yields owned selector structure. This is appropriate for cold/reflection paths, but not as the representation of a hot executable call site.

### `telos-core/src/method/object.rs::InvocationLayout`

This remains the semantic/runtime authority for physical lanes. RTO-002 should create a compact executable form or shared interned layout rather than introducing a conflicting lane model.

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

This machinery is semantically necessary in the general case. RTO-004/RTO-005/RTO-007 aim to make the proven-empty/proven-selected common cases cheaper without deleting the general path.

## Bytecode and chunk

### `telos-core/src/bytecode.rs::Bytecode`

Existing fused instructions prove the repository accepts behavior-invariant bytecode specialization. New specialization must preserve branch targets, source spans, cache ownership and artifact validation.

### `telos-core/src/chunk.rs::Chunk`

Chunk already stores parallel executable metadata, send-site semantics and inline-cache side tables. RTO-002 should extend this executable metadata rather than create a VM-global side database keyed by source ranges.

## Numeric execution

### `telos-core/src/primitive/number.rs`
### `telos-core/src/primitive/int.rs`

Current code already has immediate integer lanes in important arithmetic primitives and promotes to `BigInt`/shared exact kernels on overflow. Do not claim small integer arithmetic always boxes.

The missing optimization is one level above: common operator sites still enter generic message/bilateral selection before reaching those primitive fast lanes. RTO-003 targets that dispatch boundary while retaining exact numeric kernels.

BigInt cloning remains a separate OPT-019 concern and should be measured independently.

## Field/component access

### `Bytecode::GetField` / `SetField` handlers in `vm/dispatch.rs`
### data/ADT descriptor registries and storage representations

RTO-006 must distinguish:

- ordinary object field slot access;
- `data` component projection;
- ADT payload access;
- representation/foreign-layout guards;
- reflection/projection paths.

The optimization target is the proven direct component case, not removal of representation guards.

## Value behavior identity

### `telos-core/src/value/mod.rs::Value::class`
### `telos-core/src/value/repr.rs`
### `telos-core/src/chunk.rs::InlineCache`

A warm ordinary send currently needs behavior identity before the IC predicate. The existing PERF004 DispatchKey design proposes a compact VM-local behavior key in `Value` metadata. RTO-010 treats that design as the authoritative starting point.

## Heap and GC

### `telos-core/src/heap/mod.rs`
### `telos-core/src/vm/gc.rs::service_gc_safepoint`
### `VM::force_gc`

Existing OPT-013 documents stale mutation accounting and object-count pressure. RTO-011 narrows the first runtime-opt question to Ecom: what object kinds/bytes are produced per pricing iteration, and what fraction of measured time is allocation/collection?

## Family and exact callable capabilities

### `telos-core/src/vm/send.rs::activate_function`
### Family acquisition/activation helpers in `vm/send.rs`
### callable/reference bytecodes in `vm/dispatch.rs`

Pricing's `let apply = &policy.apply(_)` is created once and invoked repeatedly. RTO-005 audits whether the acquired exact capability retains enough receiver/method/layout/world information to enter directly.

## Compiler/lowering seams

### `telos-core/src/compiler/lib/`
### executable semantic lowering under `telos-core/src/modules/semantic_lowering/`
### compiler artifact executable prototype schema

RTO-002/RTO-004 require lowering work, not only VM changes. The executable must carry structured call-site identity so loaded artifacts receive the same optimization as source-compiled execution. Any wire/schema change must be versioned and validated; source-only hidden metadata is not sufficient.
