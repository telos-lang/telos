---
ticket_code: T0028
---

# opt.call.higher-order-callable-specialization — Propagate first-class callback targets and specialize proven block calls

## Live-tree reconciliation — 2026-12-21

**Lifecycle** OPEN. Source inspection only. Earlier audit and test claims below retain their original revision and scope.

**Current source** telos-semantic/src/advisory/shape.rs::ValueShape::BlockSite and workspace.rs::higher_order_call expose bounded callback targets. compiler/lib/expr.rs::compile_inline_literal_block_call handles literal blocks.

**Remaining** Verify escaped captures, unions exceeding the target bound, recursive callbacks and dynamic fallback. Measure adapter and dispatch removal for proven literal and passed block targets separately.

## Prior audit and design record

The following material records earlier implementation plans and verification. The live-tree reconciliation above defines the current residual scope.


Priority: **P0**  
Estimated effort: **L–XL**  
Expected benefit: **Very high for higher-order code and lazy collection pipelines**

## Executive target

Make Telos higher-order calls pay only for the dynamism they actually use.

When a first-class callback has a compiler-proven exact or bounded target set, preserve that information through locals and higher-order parameters, expose it to lowering, and progressively remove avoidable dynamic-call, closure, environment and adapter overhead while preserving the ordinary dynamic path whenever proof is insufficient.

Canonical motivating shapes:

```telos
fn apply(_ f: (Int) -> Int) -> Int {
    return f.call(1)
}

apply(|x| { x + 1 })
```

and, later:

```telos
values.iter
    .map |x| { x + 1 }
    .filter |x| { x > 0 }
    .fold(initial: 0, using: |acc, x| { acc + x })
```

This ticket owns **first-class callback target flow, HOF-specific admission, block-target specialization, and higher-order producer/consumer composition**.

It does **not** own general exact-call inlining, selected-call authority, source cursor kernels, or aggregate scalar replacement.

## Current implementation checkpoint

The first implementation slice is already present in the working tree and is intentionally fail-closed.

### Implemented — callback target flow

The advisory value-shape domain now supports a snapshot-local literal-block target:

```text
ValueShape::BlockSite(SourceSiteId)
```

This reuses the existing advisory lattice rather than creating a second target-set analysis.

Existing advisory propagation now carries block targets through:

- expression facts;
- immutable/local binding facts;
- resolved call arguments;
- `CallableParameterId` contributions;
- callee parameter seeding;
- iterative interprocedural convergence.

The existing bounded union remains authoritative for analysis cost:

```text
one block target          -> BlockSite(site)
small finite target set   -> Union([...])
more than 8 alternatives  -> Unknown
```

Budget or precision failure never changes formal checking and never causes compilation failure.

### Implemented — higher-order call-site product

Calls through a first-class callback, such as:

```telos
f.call(arg)
```

now publish a separate same-snapshot advisory higher-order-call product when the receiver shape is a closed block-target set.

This product is intentionally distinct from ordinary dispatch `CallableId` authority.

`ModuleLoweringSemantics` projects qualifying facts into:

```text
HigherOrderCallCandidateLoweringSpec
  -> [HigherOrderBlockTargetLoweringSpec]
```

with source-local block identity/range information.

The projection is **optimization nomination**, not open-world execution authority.

### Implemented — conservative block specialization profile

A literal block target may carry a narrow compiler specialization profile.

The current executable frame-elision lane requires:

- one exact block target;
- fixed positional parameters;
- no positional rest parameter;
- one expression body;
- no captured runtime value;
- no non-local control-flow dependency;
- a diagnostically safe non-raising leaf body.

Current admitted examples include:

```telos
|x| { x }
|_| { 42 }
```

Current candidate-only examples include:

```telos
|x| { x + 1 }          // may raise / changes traceback if frame removed
|x| { x + offset }     // capture/environment required
```

Arithmetic, predicates, reducers and other ordinary executable bodies remain HOF target candidates but are **not** frame-elided until exact-inline traceback provenance or an equivalent logical-frame mechanism exists.

### Implemented — guarded exact literal-block call fast path

For an eligible direct literal invocation:

```telos
(|x| { x }).call(value)
```

the compiler emits a guarded fast path that:

1. validates the relevant Function/Closure call epoch;
2. evaluates every argument exactly once in caller scope;
3. stages arguments before introducing block parameter bindings;
4. binds block parameters from staged values;
5. executes the block body in the original home activation;
6. avoids `ClosureObject` and `BlockObject` materialization on the fast path;
7. avoids a separate callback source frame on the fast path;
8. retains the complete ordinary `Function.call` expression as the deopt fallback.

This preserves caller-name resolution for later arguments even when block parameter names shadow caller locals.

### Implemented — fail-closed override invalidation

`GuardBlock` now covers the literal-block `call(...)` specialization lane in addition to sacred Block control fast paths.

Relevant post-bootstrap `Function` / `Closure` `call(...)` method publication invalidates the guard epoch.

The invalidation hook is centralized at:

```text
VM::install_method_binding
```

including successful route-arm publication.

This is deliberate: method publication must not bypass HOF/sacred guard invalidation through an alternate programmatic/proxy path.

The prior `Bytecode::Method`-local notification is redundant after centralization and has been removed.

## Why this is fail-closed

Every missing proof retains ordinary Telos behavior.

Examples:

```text
block target unavailable          -> ordinary Function.call
target union exceeds bound        -> Unknown -> ordinary Function.call
advisory solver budget exhausted  -> no HOF admission
capture/environment proof missing -> keep ordinary block representation
body may raise without provenance -> keep real callback frame
runtime call semantics overridden -> GuardBlock miss -> ordinary call
open-world helper target not closed -> no generic helper rewrite
```

The optimizer is allowed to lose an optimization opportunity. It is not allowed to guess a target or erase semantics.

## Important identity model

Do **not** repurpose `CallableLocalId` for nested blocks.

`CallableLocalId` disambiguates source callables participating in a dispatch entry. Nested literal blocks are a different identity domain.

Same-snapshot HOF uses the already-indexed expression/source-site coordinate:

```text
SourceSiteId
```

as a local analysis identity.

`SourceSiteId` is explicitly snapshot-local and must not be persisted as a durable cross-package callable identity.

If cross-package block specialization becomes necessary, introduce a separate versioned optimization-summary identity rather than changing dispatch `CallableId` semantics.

## Soundness constraints

### Advisory evidence is not formal execution authority

`AdvisoryFact` remains non-formal.

A precise `BlockSite` or bounded union may nominate optimization, profitability and specialization work. It must not, by itself, freeze an open-world higher-order helper.

For example, seeing:

```telos
apply(|x| { x + 1 })
```

does not authorize rewriting:

```telos
fn apply(_ f: (Int) -> Int) -> Int {
    f.call(1)
}
```

as though every legal caller passes that block.

Generic helper transformation requires one of:

- stable/closed execution authority;
- caller specialization;
- a runtime target guard with canonical fallback;
- another formally defined HOF admission product.

### Target identity is independent of environment eliminability

Knowing the code target does not prove the runtime Block/Closure representation is removable.

Current Telos block execution may depend on:

- shared upvalue cells;
- mutable/open captures;
- owning live or parked fiber stack;
- home-frame token;
- lexical class;
- `super` anchor;
- foreign-receiver guard;
- intrinsic context;
- runtime type environment;
- runtime conformance environment.

These remain independent optimization dimensions.

### Non-local return

A Telos block `return` targets its lexical home activation.

Copying such a block body into a higher-order helper frame can retarget the return incorrectly.

Initial body specialization must therefore reject non-local-return-dependent blocks unless the transformation keeps execution in the original home activation or explicitly preserves home-frame control semantics.

### Exceptions and traceback provenance

Removing a real callback frame changes observable diagnostics unless logical inline provenance is preserved.

Until T0022 or equivalent infrastructure provides an inline source/frame chain, frame-eliding HOF specialization must reject bodies that can surface runtime errors.

This is why ordinary arithmetic/predicate/reducer callbacks are currently candidate-only even when their target is exact and capture-free.

## Ownership boundaries

### This ticket owns

- first-class callback target propagation;
- literal block-site target identity for optimization;
- bounded exact/finite callback target facts;
- higher-order invocation observation/admission;
- HOF lowering candidates;
- block-specific specialization legality;
- guarded direct literal-block specialization;
- future caller-specialized higher-order workers;
- producer/consumer composition across canonical higher-order adapters;
- HOF-specific code-growth/profitability budgets;
- dynamic fallback when HOF proof is unavailable.

### T0070 — opt.call.statically-selected-direct-invoke owns

- canonical exact selected-call target authority;
- reusable executable callable-target pool/cache;
- selected activation seam;
- current-world/stable target guards for ordinary selected calls.

HOF must consume T0070 authority when applicable rather than introduce another dispatch resolver.

### T0022 — opt.call.exact-inline owns

- general checked callable-body representation;
- receiver/parameter substitution for ordinary exact callables;
- inline-local namespace;
- return rewriting;
- generic/conformance environment mapping;
- logical inline traceback/source provenance;
- source-free exact-body policy;
- general inlining code-size/cycle budgets.

HOF should reuse this infrastructure for ordinary callback bodies instead of creating a second general-purpose body IR.

### T0047 — opt.data.collections-text-and-iterator-allocation owns

- source-specific iterator/cursor kernels;
- trusted nonescaping cursor consumption;
- transient `Option::Some` elimination;
- transient tuple/product elimination;
- Map/Set native cursor representation work.

HOF owns adapter/callback composition, not another cursor implementation.

### IASR / product scalarization owns

- capture aggregate scalar replacement;
- virtual adapter state;
- fold accumulator scalarization;
- transparent product virtualization.

HOF exposes constituents/facts; IASR owns physical aggregate elimination.

### T0023 — opt.call.virtual-callable-capability

This ticket is adjacent but distinct.

T0023 virtualizes first-class Family/BoundMethod-style callable capabilities whose acquisition semantics already have canonical lowering authority.

T0028 handles literal blocks / higher-order callback flow and HOF specialization.

Do not merge their live/frozen capability semantics.

## Next implementation milestone

The next high-value target is passed-through callbacks:

```telos
fn apply(_ f: (Int) -> Int) -> Int {
    f.call(1)
}

apply(|x| { x + 1 })
```

The target-flow side is already available.

The next execution seam should preserve the real callback frame while avoiding generic `Function.call` dispatch when runtime authority permits.

Desired conceptual path:

```text
callback receiver + evaluated args
        |
        v
guard exact Block/Closure callable semantics
        |
        +-- hit  -> direct block/closure activation
        |
        +-- miss -> ordinary Function.call dispatch
```

This lane is attractive because it can preserve:

- real block frame;
- traceback frame;
- home-frame token;
- captures/upvalue cells;
- lexical/intrinsic context;
- type/conformance environments;

while removing only generic callable dispatch.

### Current blocker

Do not implement this from selector spelling alone.

Current audit established:

- formal `f.call(...)` checking publishes a proven send contract but not an exact `CallableId`;
- `TryInvokeExact` still performs live method lookup;
- current runtime-intrinsic machinery is synchronous-value-oriented and does not enter a source frame;
- adding a new frame-entering bytecode requires portable-instruction/artifact conversion and validator support.

Therefore the next slice must first define one of:

1. a reusable guarded Block/Closure activation seam with portable artifact support; or
2. selected-call authority that can legally authorize the activation; or
3. caller specialization using T0022 checked-body/provenance infrastructure.

Do not add an artifact-visible opcode without the source-free capture/materialization/validation contract in the same buildable change.

## Higher-order fusion direction

After callback target/direct-activation machinery is sound, use it as an input to lazy `Iter` specialization.

Initial semantic lane:

```text
VectorIter
 -> map(callback)
 -> filter(predicate)
 -> fold(initial, reducer)
```

Prefer consumer-passing lowering first.

A compiler-only `Yield / Skip / Done` stepper remains a later candidate if nested pull control flow—particularly `FilterIter.next`—cannot be simplified sufficiently.

Do not introduce a new public stream/pipeline abstraction.

Direct eager collection `map` / `filter` deforestation is a separate legality problem because Telos intentionally exposes eager semantics there.

## Required budgets

Reuse existing analysis bounds where possible:

- advisory finite-union cap: 8;
- advisory solver work budget;
- deterministic fact joins.

Add explicit code-generation bounds before general worker specialization:

- maximum specialized workers per higher-order callable;
- maximum finite target alternatives admitted to codegen;
- recursive specialization depth;
- code-size growth;
- per-callable specialization work;
- cross-package body expansion budget.

Budget exhaustion always falls back.

## Validation already completed for current slice

Fresh focused verification recorded during implementation:

```text
advisory block target producer:
  1 passed / 0 failed

higher-order advisory target flow:
  exact target
  two-target bounded union
  >8 target widening
  3 passed / 0 failed

telos-semantic library suite:
  797 passed / 0 failed

HOF lowering qualification:
  exact safe leaf
  captured-block rejection
  arithmetic/traceback rejection
  3 passed / 0 failed

exact literal-block executable path:
  guarded fast path
  caller-scope argument evaluation
  forced deopt fallback
  3 passed / 0 failed

Function.call guard invalidation:
  direct kernel install
  central VM method-install seam
  pass
```

The broader repository is not globally green.

A contemporaneous `cargo test -p telos-core --lib` run produced:

```text
689 passed
15 failed
3 ignored
```

Those failures were in pre-existing/concurrent areas including:

- persistent-hash object-size sentinel;
- canonical Range/Option lowering;
- package test-attribute publication/import;
- physical-layout attribute fixtures;
- incremental Universe `QUERY_IMAGE` parity;
- ADT `PartialOrd` witness propagation;
- repeated-VM compiler-cache count;
- allocation census.

Do not use the repository-wide baseline as evidence that this HOF slice is globally qualified.

## Structural acceptance

### Current direct literal-block lane

For an admitted safe literal block call on guard hit:

```text
ClosureObject allocation = 0
BlockObject allocation   = 0
callback source frame    = 0
argument re-evaluation   = 0
ordinary Function lookup = 0
ordinary call fallback   = present
```

On guard miss:

```text
original expression semantics = preserved
ordinary block materialization = preserved
ordinary Function.call         = preserved
```

### Future passed-through callback lane

Before calling the next lane complete, establish on fast-path hit:

```text
generic Function.call lookup     -> 0
real Block/Closure activation    -> 1
real callback frame              -> preserved
home-frame/captures/environments -> preserved
fallback ordinary dispatch       -> available
```

## Correctness matrix

### Target-flow tests

- literal exact block;
- immutable alias;
- one helper hop;
- branch between two blocks;
- target-set union independent of contribution order;
- union overflow -> `Unknown`;
- solver budget exhaustion;
- ambiguous source site -> no target;
- unknown/dynamic callback -> fallback;
- same-snapshot incremental invalidation.

### Literal specialization tests

- zero-argument safe literal;
- one positional parameter;
- multiple positional parameters;
- argument side effects exactly once;
- later arguments resolve in caller scope despite parameter shadowing;
- captured immutable value -> not frame-elided yet;
- mutable/shared capture -> not frame-elided;
- arithmetic/error-capable body -> not frame-elided without inline provenance;
- non-local return -> not frame-elided;
- forced guard miss -> ordinary call;
- post-bootstrap Function/Closure call override -> guard invalidated;
- route-arm publication -> guard invalidated.

### Future direct-activation tests

- Block receiver;
- bare Closure receiver if semantically reachable;
- wrong/dynamic callable receiver -> fallback;
- labels/rest/shape parity;
- type/conformance environment restoration;
- home-frame token;
- mutable/open upvalues;
- parked-fiber upvalues;
- errors/traceback;
- non-local return;
- forced GC;
- fiber yield/reentry;
- post-publication override;
- source-free artifact capture/materialization/validation.

## Performance and measurement gates

Do not claim runtime improvement from structural evidence alone.

Required attribution:

- `Closure` retired opcode count;
- total heap allocations;
- closure/block allocation count or structurally justified equivalent;
- source frame pushes/returns;
- generic send/selector/IC work;
- higher-order candidate count;
- HOF fast-path hit/miss;
- HOF target-set width;
- callback direct-activation count;
- fallback count.

Prepared research experiments include:

- E001 exact noncapturing callback;
- E002 immutable captured callback;
- E006 Vector map → map → fold;
- E007 Vector filter → map → fold.

Do not publish timing from a binary whose source provenance does not match the implementation under test.

## Stop conditions

- Do not infer callable targets from selector spelling.
- Do not treat advisory evidence as formal open-world execution authority.
- Do not encode nested blocks as fake `CallableId` / `CallableLocalId` values.
- Do not remove a block environment merely because the code target is exact.
- Do not frame-elide error-capable bodies without logical inline provenance.
- Do not change eager collection semantics while implementing lazy iterator fusion.
- Do not duplicate T0070 selected-call resolution.
- Do not duplicate T0022 checked-body/inlining infrastructure.
- Do not duplicate T0047 cursor kernels.
- Do not duplicate IASR aggregate virtualization.
- Do not add a portable bytecode/executable surface without matching artifact capture, admission, materialization and validation support.

## Research evidence

The detailed research corpus remains under:

```text
research/optimization/higher-order-fusion-and-specialization/
```

Key implementation evidence:

- `FINDINGS.md` — HOF-F037 through HOF-F042;
- `STATUS.md`;
- `07-validation/implementation-checkpoint-2026-12-08.md`;
- `04-design/callable-analysis/higher-order-flow-analysis.md`;
- `04-design/pass-placement.md`;
- `06-prototypes/callable-target-analysis/`;
- `06-prototypes/higher-order-specialization/`.

The research workspace is supporting evidence. This ticket is the canonical workflow owner for the implementation.

## Related research and prerequisites

[Higher-order research roadmap](../../../../research/optimization/higher-order-fusion-and-specialization/ROADMAP.md) · [Research status](../../../../research/optimization/higher-order-fusion-and-specialization/STATUS.md). T0028 remains the canonical implementation owner. See [data evaluation plan](../../plans/optimization/data/evaluation/README.md) for the related exact-inline and virtual-callable prerequisites. No dedicated workflow plan currently owns the HOF scope.
