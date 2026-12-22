---
ticket_code: T0022
---

# opt.call.exact-inline — Inline small exact Telos callables under explicit authority

State: **PLANNED / NOT AUTHORIZED**  
Rank: **7 of 26**  
Priority: **P0**  
Estimated effort: **L**  
Expected benefit: **Very high**  
Plan: [evaluate-data-opt](../../plans/optimization/data/evaluation/README.md)<br>
Register: [ticket register](../../plans/optimization/data/evaluation/tickets/README.md)

## Executive target

Add a general-purpose, semantics-preserving exact-call inliner for small Telos-bodied callables whose target authority is already established by `opt.proof.optimization-facts` and `opt.call.statically-selected-direct-invoke`.

The inliner should remove a call frame and expose the callee's computations to ordinary caller optimization. It must **not** become a new dispatch resolver and it must **not** infer call legality from selector spelling.

Initial target examples:

```telos
Money.plus(_)
DiscountPolicy.apply(_)
Rate.apply(_:rounding:)
```

but the mechanism is intentionally not Data-specific.

## Why the existing sacred-selector inliner is not the implementation substrate

`telos-core/src/compiler/inliner.rs` is a mature but deliberately specialized inliner for sacred control selectors (`ifTrue`, `ifFalse`, `and`, `or`, `whileTrue`). It recognizes syntax shapes, emits bespoke `GuardBool` / `GuardBlock` deopt paths, and splices literal block bodies according to control-flow semantics.

General method/function inlining has materially different requirements:

- target identity comes from semantic authority, not selector spelling;
- receiver and ordinary parameters must be substituted;
- a callee `return` means **return from the callee**, not return from the caller;
- callee locals need collision-free caller storage;
- generic/conformance environments may be required;
- current-world targets may require a guard;
- source/traceback provenance must represent the logical callee;
- closure/upvalue/home-frame semantics make some bodies ineligible;
- recursive/inlining cycles and code-size budgets must be controlled.

Reuse low-level helpers where appropriate, but do not extend `SacredCall` into a generic method-inlining IR.

## Existing authority and lowering surfaces

The repository already exposes several useful call products:

- `ModuleLoweringSemantics::resolved_invocations` with `ResolvedInvocationSpec { target, arity, call_environment_recipe }`;
- trait-selected invocation products;
- associated resolved invocation products;
- `StaticCallSite`, which demonstrates retaining exact checked target, specialization, dispatch, result type, and source range;
- `opt.proof.optimization-facts`;
- `opt.call.statically-selected-direct-invoke` as the canonical non-inline/fallback execution seam.

The exact inliner consumes those products. It must never rediscover the target by walking a class hierarchy during compilation.

## Callee body representation

### Requirement

Inlining needs a **checked callable body representation** that is independent of caller-local source names and can be parameterized by receiver/arguments.

Do not blindly reuse `StaticCallableProgram` / `OperationalNode` as the runtime inlining IR. That representation is an important precedent, but the static evaluator intentionally rejects runtime-only constructs such as ordinary runtime Data construction and other non-static behavior. `Money.plus` and similar runtime methods must not become `const` merely to be inlinable.

### Recommended shape

Introduce or derive a compact compiler-only representation, provisionally:

```rust
struct InlineCallableBody {
    owner: CallableId,
    receiver_mode: InlineReceiverMode,
    parameters: Box<[InlineParameter]>,
    locals: Box<[InlineLocal]>,
    body: InlineNode,
    source_map: InlineSourceMap,
    effects: InlineEffectSummary,
}
```

`InlineNode` may be a normalized checked AST/operational representation rather than a new general compiler IR. The key properties are:

- all binding reads/writes carry semantic `BindingId` or normalized slot identity;
- every nested call retains its checked lowering/optimization facts;
- constructor/component operations retain semantic products;
- control flow is explicit enough to rewrite returns;
- no runtime target lookup is needed to interpret the body.

### Source-free compiler-image requirement

Before enabling exact inlining as a canonical optimization, determine whether the compiler's source-free semantic-image path has raw callable body syntax available.

If not, choose one of two explicit policies:

1. persist an inlining-ready checked body projection in the compiler image; or
2. decline inlining in source-free compilation and record the optimization-parity gap.

Do not silently reach back to source files or checker state from a supposedly source-free compile.

Executable runtime artifacts need only contain the resulting bytecode/provenance; they do not need the callee source body at runtime.

## Exact target authority classes

This ticket operates only after optimization facts and selected activation classify target authority.

### Lane A — closed/stable exact target

First implementation.

No target guard is needed because authority proves the executable target cannot change for the relevant executable lifetime.

### Lane B — guarded current-world target

Later implementation.

Emit:

```text
evaluate receiver/arguments once
guard target/world authority
  hit  -> inline body
  miss -> canonical selected activation
join result
```

Guard failure is not an error and must not re-evaluate arguments.

### Ineligible lanes

Initially decline:

- dynamic sends;
- unresolved overload/family selection;
- pattern Family routing;
- opaque interception where inline semantics are not modeled;
- target authority that cannot be represented by `opt.proof.optimization-facts`.

## Argument and receiver evaluation

Inlining must preserve ordinary evaluation order and exactly-once semantics.

Conceptual lowering:

```text
evaluate receiver
evaluate argument 0
evaluate argument 1
...
bind evaluated sources to inline receiver/parameter environment
execute inline body
```

Do not substitute argument AST directly into every parameter read; that would duplicate side effects.

### Parameter storage policy

Use the cheapest representation compatible with use:

- single-use immutable scalar -> may stay stack/temporary;
- repeated scalar -> caller scratch/local slot;
- transparent product -> `opt.data.inlined-call-scalarization` may bind directly to virtual leaves;
- mutable/reassigned parameter -> dedicated caller local;
- captured parameter -> initially ineligible unless closure semantics are implemented.

Exact inlining itself may conservatively use ordinary caller locals; `opt.data.inlined-call-scalarization` removes product materialization across the boundary.

## Return rewriting — load-bearing requirement

A `return` in an ordinary inlined callee is **not** the same as a `return` in the caller.

Every callee return must be rewritten into an inline-region exit:

```text
callee: return expr

inline lowering:
  evaluate expr
  write inline-result destination
  jump inline_exit
```

Falling off an expression-bodied or block-bodied callable follows the callable's ordinary result contract and converges on the same exit.

Do not reuse the sacred block inliner's behavior where a `return` can intentionally target the enclosing method.

## Local variables and lexical scopes

Each inline region needs a private binding namespace.

Preferred model:

```text
(inline_instance_id, callee BindingId) -> caller storage/virtual value
```

rather than generating user-visible symbol names.

Requirements:

- no collision with caller locals;
- nested lexical scopes preserve shadowing;
- callee local lifetime ends at inline exit unless value escapes;
- scratch slots participate in ordinary compiler max-slot accounting;
- branch/loop cleanup remains stack balanced.

## Closures, blocks, and frame identity

The first implementation should **reject** callable bodies that create or depend on lexical frames in ways not modeled by the inliner.

Initially ineligible:

- escaping block/closure literals;
- captured callee locals;
- non-local-return behavior that depends on a callee frame token;
- APIs exposing frame/call-context identity;
- nested callable declarations whose capture semantics would change.

This keeps the first slice focused on small arithmetic/value methods such as the Ecom targets.

A later extension may inline non-escaping blocks with explicit environment lowering, but it is not required for this ticket.

## Generic and conformance environment semantics

Exact target does not imply empty generic evidence.

At the inline call site, bind the same specialization/evidence that ordinary selected activation would materialize.

Two legal strategies:

### Compile-time substitution

When all type/value/conformance bindings are stable compiler facts, substitute the callee's generic references directly into the inline body.

### Inline environment projection

When the body still needs runtime evidence, map callee environment reads to the caller's prepared environment recipe/slots.

Do not materialize a new runtime call frame solely to carry evidence; equally, do not erase evidence because the method body is known.

## Checked boundaries and contracts

If the ordinary call has a checked argument/result boundary, choose one of:

1. emit the same checks at the inline boundary; or
2. prove the checks redundant from stronger caller facts and record that proof.

Never remove a check solely because the call is inlined.

Result checks occur on every inline return path before the caller consumes the result unless statically discharged.

## Access, interception, route, and publication semantics

### Access

Compile-time semantic authority may prove access, but any runtime boundary still required by canonical selected activation must remain.

### Interception

First lane should exclude calls whose interception semantics cannot be represented exactly. Later guarded inlining may inline **after** the interception decision only if authority says that is legal.

### Route heads

Do not inline a route head merely because its head method object is known. Inline only a specifically selected arm whose admission predicates/evidence are proven for the call, or preserve route selection before the inline body.

### Publication/current world

Guarded inlining must use the same dispatch-world snapshot semantics as `opt.call.statically-selected-direct-invoke`. A guard must validate the actual authority dependency, not just receiver class.

## Exceptions, errors, and traceback provenance

Removing a real call frame can otherwise change diagnostics.

Before enabling bodies that can surface runtime errors, preserve logical inline provenance.

Recommended approach:

```text
Chunk inline-origin side table:
  instruction range -> [caller call site, callee callable, callee source range, ...]
```

The traceback renderer can expand logical inline frames when reporting an error.

If inline provenance is not yet implemented, restrict first-lane eligibility to a diagnostically safe subset and record the limitation explicitly. Do not claim traceback parity while simply dropping the callee frame.

## Safepoints and execution control

Bytecode still executes through the ordinary interpreter loop, so per-opcode execution-control/GC safepoint behavior remains.

However, removing a call frame also removes call-entry/exit hooks. Audit whether any semantic mechanism relies on those hooks:

- frame-finalization/result contract;
- home-frame token generation;
- interception callbacks;
- foreign receiver guards;
- tracing/profiling callbacks;
- allocation/control accounting.

Any required call-boundary action must be emitted or represented explicitly.

## Profitability model

Exact authority is necessary, not sufficient.

Use a bounded cost model with at least:

```text
callee bytecode/IR node count
number of call sites
caller loop depth / hotness proxy
estimated call-dispatch cost removed
product receiver/argument/result opportunity
number of branches
nested calls
required guards/checks
code growth
recursive depth
```

Initial defaults should strongly favor tiny leaf methods.

Suggested first-cut policy:

- hard maximum body size;
- hard maximum inline depth;
- no recursive SCC inlining;
- allow one or a few simple branches;
- prefer product-heavy calls inside loops;
- prefer calls whose result/receiver participates in product virtualization;
- reject large rest/dynamic-pack bodies.

Do not hardcode Ecom selectors into the cost model.

## Recursion and code growth

Maintain an inline stack of stable callable identities.

Reject:

- direct recursion;
- mutual recursion already present on the inline stack;
- depth beyond the configured budget.

Track cumulative caller growth rather than only per-callee size so many tiny calls cannot explode one function.

## Implementation sequence

### Phase A — body/authority inventory

Identify the exact representation from which the compiler can obtain checked bodies for:

- local methods;
- impl methods;
- detached trait/conformance methods;
- module functions;
- imported/source-free callables.

Record which categories have enough body information to inline without source fallback.

### Phase B — define `InlineCallableBody` / eligibility summary

Normalize receiver, parameters, local bindings, returns, nested checked calls, component projections, and source provenance.

Publish an `InlineEffectSummary` including at least:

```text
has_closure_capture
has_non_local_control
has_dynamic_send
may_raise
has_loop
has_route/interception-sensitive operation
estimated_size
```

### Phase C — stable exact leaf call

Inline a tiny closed/stable non-generic callable with:

- receiver;
- fixed positional/labeled arguments;
- local expressions;
- one normal result;
- no closure capture.

Use `opt.call.statically-selected-direct-invoke` as the control path in differential tests.

### Phase D — multiple returns and branches

Add an inline result destination plus patched exit jumps.

Verify every path leaves the caller at the same stack/local state.

### Phase E — specialization/evidence

Support exact generic/conformance bindings by substitution or explicit inline environment mapping.

### Phase F — guarded current-world lane

Only after stable lane certification, add target/world guard plus selected-activation fallback.

Arguments are evaluated once before the guard and shared by both paths.

### Phase G — product integration handoff

Expose inline receiver/parameter/result identities and regions to `opt.data.inlined-call-scalarization`. Exact inlining does not itself need to solve product leaf propagation.

## Structural telemetry

Report:

```text
inline.considered
inline.accepted
inline.rejected_by_reason
inline.emitted_nodes
inline.guard_emitted
inline.guard_hit / miss
inline.selected_fallback
call frames eliminated
invoke bytecodes eliminated
code growth by callable/site
```

Rejection reasons should be structured, for example:

```text
NoBody
AuthorityInsufficient
BodyTooLarge
InlineDepth
Recursive
ClosureCapture
NonLocalControl
DynamicPack
Interception
RouteSelection
SourceFreeBodyUnavailable
UnsupportedNode
```

## Correctness matrix

- expression-bodied leaf method;
- block-bodied method;
- two parameters with side-effecting argument expressions;
- mutable local;
- multiple early returns;
- conditional result;
- generic exact specialization;
- trait-selected exact target;
- checked boundary;
- access-controlled target;
- throwing/runtime-error body with inline provenance;
- recursive self-call rejected;
- mutual recursion rejected;
- closure-capturing body rejected initially;
- current-world guard hit;
- publication/world change -> guard miss + selected fallback;
- source-free executable parity.

## Ecom proof targets

### `Money.plus`

Expected first-class target: receiver and argument projections plus one `Money(...)` result. Exact inlining should eliminate the call; `opt.data.inlined-call-scalarization` should eliminate the product materialization.

### `DiscountPolicy.apply`

Tests branch/multiple-return handling and a small arithmetic body. Inline only if authority and body size/effects admit it.

### `Rate.apply`

Useful for a scalar return with a two-leaf Data receiver and arithmetic intrinsics.

## Performance acceptance

First establish structural evidence:

- targeted call no longer retires invoke/call-frame work on the inline hit;
- no duplicate argument evaluation;
- code growth remains inside budget.

Then benchmark:

- exact-call leaf micro;
- branchy tiny-call micro;
- pricing 10k/100k;
- signed fiscal workload.

A benchmark win without semantic/provenance parity is not acceptance.

## Failure modes

- reusing sacred block-return semantics and accidentally returning from the caller;
- duplicating side-effecting argument expressions;
- losing generic/conformance evidence;
- inlining a route head before arm selection;
- freezing a current-world target without a guard;
- changing access/interception ordering;
- creating closures whose home frame/upvalues now refer to the caller;
- dropping the callee from tracebacks;
- recursive code-size explosion;
- depending on source syntax in a source-free compiler path.

## Non-goals

- arbitrary speculative devirtualization;
- JIT/profile-guided native inlining;
- inlining large methods;
- inlining dynamic pattern-Family applications;
- product scalarization itself (`opt.data.inlined-call-scalarization`);
- unboxed non-inlined ABI (`opt.call.unboxed-product-abi`);
- replacing the sacred-selector inliner.

## Start/finish gate

Requires `opt.proof.optimization-facts` authority projection and `opt.call.statically-selected-direct-invoke`.

The first implementation is complete when a bounded class of small, stable exact Telos bodies is inlined with correct receiver/parameter/return semantics, explicit provenance, no source/semantic re-resolution, and a canonical selected-activation control path.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-core/src/compiler/inliner.rs and compiler/lib/expr.rs::compile_inline_literal_block_call implement restricted existing inline paths. They do not establish general small-body inlining.

General exact-body authority, substitution, evaluation order and guarded fallback remain planned. Preserve source-free identity and resource limits before enabling the new lane. No tests or builds were run for this review.

## Planning links

- [optimization/data/evaluation/checkpoints/README.md](../../plans/optimization/data/evaluation/checkpoints/README.md)
