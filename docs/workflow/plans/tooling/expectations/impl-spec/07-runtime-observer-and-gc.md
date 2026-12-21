# Runtime observer, lowering and GC

**Implements:** ../spec/06, 08. **Owns:** observation operations and runtime lifetimes.

## Source-confirmed seams and traps

telos-core/src/compiler/lib/mod.rs compile_statement_with_pop_control handles unreachable statements (no checked lowering facts), bare Expr via compile_expr_want(expr,!emit_pop), then Pop; const bindings register static names and return without runtime initialization. Let path can virtualize immutable locals through product_plan.binding_decisions_by_range. expr.rs compile_expr_want emits exactly one stack value but want_value=false can omit Some wrap for unused sacred conditional. It also has early contextual-realization return and post-expression existential packing. Thus observing at a generic statement callback or after Pop is insufficient, and may observe a representation different from the checked root. Const initializer has no runtime event by design.

frame.rs CallFrame has closure, ip, stack_offset, monotonic generation, call context; FrameToken combines index/generation. heap/fiber.rs FiberObject owns parked stack, frames, control_stack, upvalues, status and stable display identity; active VM mirrors stacks. vm/gc.rs has push_temp_root/temp_root_depth/truncate_temp_roots, collect_roots. typing/reify.rs runtime_type_of_value uses retained exact type, ADT specialization, interception, data descriptor, then nominal overlay fallback. Value.class(vm) provides class authority. Do not call guest TypeDescriptor/toString/equality for observation.

## Design

Build authenticated observation lowering plan after ordinary semantic products freeze. Map site to exact source owner and operational result point, with checked realization/coercion boundary explicitly defined. For value observation on discarded expression require the full value (want_value=true) then observe before ordinary Pop; do not alter checked context or return contract. For bindings observe initializer before storage/destructuring where the checked root actually ends; account for contextual realization and existential packing, and document whether visible runtime value is the post-coercion expression result. Ensure no bypass through early-return contextual-realization branch. Return expression observed before return/control unwind. A const initializer supports static/type only; runtime value at a const *read* can be observed, not at an unevaluated declaration. Unreachable required runtime site is nonpassing; no synthetic execution.

Start with explicit observer-aware executable operation, e.g. logical ObserveValue(site_index) reads top-of-stack without pop and leaves stack unchanged; emit only in observation profile. Need full opcode inventory in bytecode.rs, interpreter dispatch, stack effects, chunk transforms, executable encoder/decoder/validator, instruction schema/version, optimizer/inliner and debug/source maps. Alternative side-table IP hook is admissible only if it preserves exact result availability, including native/inlined paths; do not insert global per-instruction branch in shipping runtime. Prefer test-only bytecode/instrumentation profile with authenticated table; reject observer opcode without valid plan/session. Do not allow guest source to manufacture observation event as a trusted record.

Before optimization mark observed value sites as requiring realization/availability (not semantic escape in original checked facts); initial safe policy can disable virtual binding/product elision only for affected callable or test profile, with explicit report. Preserve ordinary compilation unmodified. Never infer physical behavior from instrumented runs. Ensure optimizer cannot drop, duplicate, hoist or reorder observation effect relative to actual evaluation. For branches, no implicit Some omission when full result required. Probe once per actual successful evaluated occurrence.

Logical synchronous host event:

~~~rust
struct ObservationEvent {
    site: ObservationId,
    frame: FrameToken,
    fiber: FiberExecutionId,
    occurrence: u64,
    // actual evaluated Value, borrowed or rooted for this call only
    // legitimate runtime instantiation environment
}
~~~

Host receives live VM-backed value, takes immediate bounded structural snapshot or compares safely; no guest execution and no mutation. Stack value remains GC root for synchronous no-allocation traversal; if runtime type reification/host adapter may allocate or trigger GC, use existing temp-root scope and guaranteed cleanup on all error/control paths. No ObjRef or RuntimeTypeRef retained past lifetime without existing rooted/provenanced mechanism. Prefer canonical owned host representation for reporting. Root nested values and nominal references as required; avoid borrowing heap across mutable VM calls. Frame generation and fiber identity prevent frame slot reuse bugs. Carry generic environment from actual frame; use canonical runtime-type identity relocation/normalization, not membership. Nominal fallback in runtime_type_of_value must not be mistaken for complete reification when expected parameterized type requires missing specialization; distinguish actual complete nominal type from missing authority. No broaden-to-Any.

Observer tracks attempted/executed/matched counts, first mismatch and bounded details; checked semantic sites separate. Host failure/resource limit not guest error. On case exit require nonzero count for every active runtime site; every executed occurrence matches. Cleanup on unwind, cancellation, nonlocal return, yield and scheduler switch; do not retain references to completed frames. Case-scope selection in suite adapter must establish active site map before run; shared helper policies follow spec04.

Qualify once-only side effects, discarded Option value, virtual tuple, contextual realization, existential packing, nested returns, recursion, GC during type capture, mutable snapshot timing, fibers interleaving, throw/nonlocal return, skipped/unreachable sites, forged observation instruction and invalid profile; compare ordinary uninstrumented code/allocations and verify no production observer instructions.
