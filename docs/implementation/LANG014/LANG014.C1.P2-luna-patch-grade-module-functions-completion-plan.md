---
id: LANG014.C1.P2
category: LANG
program: LANG014
checkpoint: LANG014.C1
kind: implementation-plan
executor: Luna
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
follows:
  - LANG014.C1.P1
supersedes_execution_plan:
  - LANG014.C1.P1
repository: telos-lang/telos
branch: next
prepared_against_revision: c7fd446413bce336044e830dbdc58fe167deb45e
module_functions_parent_revision: ad9eba15a1d60c43199b894a30632e40f6528470
prepared_at: 2026-11-10
---

# LANG014.C1.P2 — Luna Patch-Grade Module Function Completion Plan

## 0. Executor contract

This document is the patch-grade execution contract for completing `LANG014.C1`
on branch `next`.

It is deliberately narrower and more concrete than the earlier
`module-functions-implementation-plan-v3-patch-grade.md`. That earlier plan
established the direction and produced substantial front-half implementation.
The current repository has moved beyond several of its assumptions: exact
selector routes now exist in `telos-modules`, semantic module functions have
canonical callable identities and checked bodies, schema 7 existed, and detached
module methods compile. The 2026-11-10 amendment adds the current partial V8
artifact path. At the same time, several downstream layers still
compile against deleted name-keyed export APIs, exact module calls are not
executable, the compiler gives module functions ordinary class-method receiver
semantics, and the VM still dispatches modules through a name-keyed export
interceptor.

The executor must therefore treat this as a **convergence and cutover plan**,
not as permission to design a second function subsystem.

The executor must:

- work from branch `next`;
- re-census the local worktree and HEAD before editing;
- preserve unrelated user changes and never clean, reset, stash, stage, or
  rewrite work that is not owned by this plan;
- prefer exact semantic identities already published by the checker over
  compiler-side name resolution;
- preserve the existing `CallableId` / `BehaviorMember` / `Selector` callable
  model;
- preserve the selector-aware `LinkedModuleInterface.routes` model;
- not resurrect `LinkedExport`, `LinkedExportTarget`, or
  `LinkedModuleInterface.exports` as permanent compatibility authorities;
- not create a parallel `FunctionId`, free-function ABI, function-family
  runtime, or `CallFunction` subsystem;
- not create a module-function-specific generic inference engine;
- not represent simple module projections as Telos closures;
- not use `doesNotUnderstand` as known module-member resolution;
- not eagerly materialize static constants merely because a route is exported,
  imported, or installed;
- not make the synthetic module holder source-visible or nominally registered;
- keep bottom-intrinsic semantics in the separate `LANG014.C1.P3` plan; P2
  must consume its completed contract without turning the reserved calls into
  module functions;
- keep final P2/P14 Universe and checkpoint certification gated on P3
  completion and its required evidence;
- run the narrowest discriminator for the active patch before broad tests;
- update the checkpoint truthfully as durable gates close;
- stop and escalate only if a new architectural contradiction is discovered
  that cannot be resolved under the invariants in this plan.

If source has moved after the prepared revision but the governing architecture
has not changed, re-census symbol locations and continue. Line numbers in this
plan are anchors against the prepared revision, not patch offsets to apply
blindly.

---

# 1. Mission

Complete module functions as ordinary authored behavior of canonical modules.

The target execution model is:

```text
source module
    │
    ├── declaration/binding/constant/function contributions
    │
    ▼
exact-selector ModuleBehaviorSurface
    │
    ├── internal semantic behavior
    └── exported/aliased/re-exported subset
              │
              ▼
      LinkedModuleInterface.routes
              │
      ┌───────┴────────┐
      │                │
static exact use   dynamic module send
      │                │
direct route       ModuleObject.class
lowering               │
      │            Module⟨m⟩
      │                │
      └─────> exact Method / projection
```

An authored module function has the canonical identity:

```text
CallableId {
    owner: Declaration(module, "<module-behavior>"),
    selector: exact Selector,
    side: Instance,
}
```

At runtime it executes with:

```text
hidden receiver = canonical ModuleObject(module)
```

and source semantics:

```telos
module === __module__
```

while:

```text
self   unavailable
Self   unavailable
super  unavailable
```

The final implementation must have one behavior authority, one callable
identity system, one exact selector model, and one ordinary runtime Method
universe.

---

# 2. Prepared-against repository state

This plan was traced directly against remote branch `next` at:

```text
HEAD:     c7fd446413bce336044e830dbdc58fe167deb45e
parent:   ad9eba15a1d60c43199b894a30632e40f6528470
tree:     c1d708e7ea3f68b9ca18aa8bcb8169dd5a36f9b9
```

The current checkpoint is:

```text
docs/implementation/LANG014/CHECKPOINT.md
id: LANG014.C1
status: IN_PROGRESS
completion: PARTIAL
verification: UNVERIFIED
```

The checkpoint still describes selector-aware linking as the next unfinished
step. That is now stale. Selector routes substantially exist. The real boundary
has moved to:

1. downstream route-consumer migration;
2. semantic exact route consumption;
3. executable exact invocation;
4. hidden receiver ABI;
5. per-module runtime holder;
6. projection Method implementations;
7. dynamic dispatch cutover;
8. artifact production cutover;
9. reflection/tooling/incremental/GC/performance closure.

No Cargo command was run while preparing this plan. Source inspection proves
there are live references to deleted APIs. The executor must record the exact
current compiler errors at T0 rather than copying a historical error count.

---

# 3. Source trace: current implementation map

The following anchors are from the prepared revision.

## 3.1 Semantic module behavior

| Concern | Current source anchor | State |
|---|---|---|
| Module route target | `telos-semantic/src/module_functions.rs:16` `ModuleBehaviorTarget` | Landed |
| Exact selector surface | `telos-semantic/src/module_functions.rs:69` `ModuleBehaviorSurface` | Landed |
| Canonical module callable | `telos-semantic/src/module_functions.rs:149` `callable_id_for_function` | Landed |
| Receiver context | `telos-semantic/src/checker/context.rs:767` `ReceiverContext` | `Module { module }` landed |
| Stale module-value export table | `checker/context.rs:796+` `module_value_exports` | Must retire as behavior authority |
| Stale qualified export helper | `checker/context.rs:1507` `resolve_module_export_value` | Must replace |
| `module` semantic expression | `checker/expression.rs:1243` | Exact `ModuleDescriptor` landed |
| Old qualified module value path | `checker/expression.rs:4268`, `6232` | Must replace |
| Unqualified call synthesis | `checker/expression.rs:5244` | Current-module exact Method partially landed |
| Route dependency query mapping | `db/query.rs:192-193`, `2544+` | Function-biased; must generalize |
| Old public export product | `db/product.rs:218` `PublicExportFact` | Stale |
| Old resolver export symbol | `resolver.rs:331` | Stale |
| Old tuple import target matching | `resolver.rs:381`, other semantic files | Stale |
| Session old export API | `session.rs:68`, `9178+`, `13807+`, `14017+` | Stale |
| Bodyless module pending predicate | `session.rs:9158+` | Too coarse |
| Artifact module-callable exclusion | `artifact/projection.rs:252`; `roots.rs:1335` | Must remove after route cutover |

## 3.2 Module interface and linker

| Concern | Source anchor | State |
|---|---|---|
| Unlinked route targets | `telos-modules/src/interface.rs:48` | Landed |
| Linked route targets | `interface.rs:100` | Landed |
| `LinkedModuleInterface.routes` | `interface.rs:133` | Landed |
| Getter route helpers | `interface.rs:151+` | Landed |
| Function route contribution | `interface.rs:434` | Landed |
| Symbolic import target | `linker.rs:221` | Function capability landed |
| Function symbolic import | `linker.rs:377+` | Landed |
| Function does not create linked read | `linker.rs:381+` `symbolic_import_read` | Correct |
| Schema-7 package projection | `compiler_artifact.rs:823` | Landed |
| Schema-6 compatibility wrapper | `compiler_artifact.rs:844` | Drops new route authority |

## 3.3 Compiler and lowering

| Concern | Source anchor | State |
|---|---|---|
| Exact behavioral target | `telos-core/src/modules/semantic_lowering.rs:131` | Landed |
| Detached source classification | `semantic_lowering.rs:740` | Landed |
| Detached method map | `semantic_lowering.rs:830` | Landed |
| Module function detached spec | `semantic_lowering.rs:1660` | Landed |
| Compiler block ABI | `compiler/lib/mod.rs:504` `compile_block` | Boolean `is_method`; insufficient |
| Function state | `compiler/lib/state.rs:32` | `has_self` architecture leaks class-self semantics |
| `module` compiler case | `compiler/lib/expr.rs:2454` | Unsupported |
| Ordinary unqualified call compiler | `compiler/lib/expr.rs:746`, `3188` | No exact module-function bridge |
| Detached compilation | `compiler/lib/impl_decl.rs:101` | Landed |
| Module detached source match | `impl_decl.rs:139` | Landed |
| Shared behavior compiler | `impl_decl.rs:195` | Reused; currently compiles module fn as method |

## 3.4 Existing exact invocation lane

| Concern | Source anchor | State |
|---|---|---|
| Runtime exact behavioral bind | `telos-core/src/vm/associated.rs:81` | Landed for declaration classes/conformances |
| Exact invocation bytecode | `telos-core/src/vm/dispatch.rs:3401` `InvokeResolvedAssociated` | Landed |
| Exact target pool | `ExecutableInvocationTarget::Behavioral` | Landed |
| Module callable binding | none | Missing |

This lane is a major implementation advantage. The executor must generalize it
for module callables rather than invent a parallel call opcode family.

## 3.5 Runtime module representation

| Concern | Source anchor | State |
|---|---|---|
| `ModuleObject` | `telos-core/src/heap/module.rs:36` | No holder |
| Name-keyed runtime exports | `heap/module.rs:88` | Legacy behavior authority |
| `Value::class(Module)` | `value/mod.rs:154` | Primordial `Module`/`Package`, not per-module |
| Method implementation kind | `method/object.rs:439` | Closure/Primitive only |
| Method object holder metadata | `method/object.rs:448` | Reusable |
| Class-pair allocation | `vm/api.rs:45`, `57` | Source-class side effects; must factor |
| Program materialization | `modules/materialize.rs:615` | Good phase seam |
| Universe artifact topology | `materialize.rs:536` | Must share holder creation |
| Old export materialization | `materialize.rs:395` | Compile-stale and eager |
| Eager static constant calls | `materialize.rs:413`, `497` | Must remove |
| Legacy module send gateway | `vm/send.rs:1672`, `1778` | Must delete after holder cutover |
| Gateway call before ordinary dispatch | `vm/dispatch.rs:1682` | Hot-path legacy |
| GC Method tracing | `heap/trace.rs:103` | Projection variant missing |
| GC Module tracing | `heap/trace.rs:127` | Holder edge missing |

## 3.6 Artifact production and tooling

| Concern | Source anchor | State |
|---|---|---|
| Package writer uses V6 | `telos-core/src/modules/package_artifact.rs:18`, `150` | Must switch |
| Module section schema V6 | `package_artifact.rs:13`, `379` | Must switch |
| Package projection stores V5 semantic view | `package_artifact.rs:128` | Can remain derived from V7 inner world |
| LSP old export target | `telos-lsp/src/import_completion.rs:4`, `237+` | Stale |

## 3.7 Normative conflict

Current normative and accepted records conflict with the intended and partly
implemented architecture:

```text
docs/spec/lang/callables/functions.md
    line ~7       uses "receiverless"
    line ~206     base-name duplicate-name rule
    line ~212     activation wording

docs/decisions/accepted/0099-module-functions-are-receiverless-methods-of-a-closed-module-class.md
    line ~65      "Activation has no receiver"
    line ~77      declaration.duplicate-name for same base

docs/decisions/accepted/0102-module-function-exports-are-selector-aware-routes.md
    line ~30      exact selector export authority
```

The implementation already permits/targets exact-selector coexistence, and the
current checkpoint says the runtime receiver is the canonical module object.
This contradiction must be resolved before the ABI/runtime cutover.

---

# 4. Non-negotiable invariants

The executor must preserve the following throughout the plan.

## 4.1 Identity

```text
one authored module function
    -> one canonical CallableId
    -> owner = module_behavior_declaration(module)
    -> selector = exact Selector
    -> side = Instance
```

Alias and re-export never manufacture a new canonical callable identity.

## 4.2 Selector collision

Collision is exact-selector collision, not base-name collision.

Legal:

```telos
class Foo {}

fn Foo=(_ config: Config) -> Unit {
    ...
}
```

because:

```text
#Foo
#Foo=(_)
```

are distinct.

Illegal:

```telos
class Foo {}

fn Foo -> Type {
    ...
}
```

because both contribute:

```text
#Foo
```

Parameter types do not create overload identity.

## 4.3 Hidden receiver

Inside a module function:

```text
slot 0              canonical ModuleObject
source module        slot 0
source self          unavailable
source Self          unavailable
source super         unavailable
local return         ordinary callable return
nested class-self    not inherited from hidden receiver
```

Identity invariant:

```telos
module === __module__
```

## 4.4 One route authority

Internal behavior:

```text
ModuleBehaviorSurface(ModuleId)
```

Public behavior:

```text
LinkedModuleInterface.routes
```

The public surface is a filtered/aliased/re-exported projection of canonical
behavior. It is not a second independent namespace model.

## 4.5 Exact imports are capabilities

```telos
from math import sqrt(_)
```

does not require:

```text
global value
Family allocation
BoundMethod allocation
Closure allocation
linked read slot
```

Direct invocation should retain canonical provider + selector identity.

## 4.6 Runtime holder

Every materialized module owns one generated behavior class:

```text
Module⟨m⟩ <: Module
Module⟨p⟩ <: Package <: Module
```

The class is runtime/compiler machinery, not a source declaration.

## 4.7 Static exact operations stay static

Known exact module identity + exact route may bypass dynamic dispatch.

The holder exists for dynamic behavior, reflection, and ordinary object-model
coherence; it is not a mandate to route every static operation through a
method lookup.

---

# 5. Patch dependency graph

Execute patches in this order unless a narrowly scoped compile repair requires
moving a mechanical edit earlier:

```text
P0  governance/spec reconciliation
 │
P1  route-model consumer migration
 │
P2  canonical contribution/collision authority
 │
P3  semantic exact route consumption
 │
P4  resolved invocation lowering product
 │
P5  hidden receiver ABI + `module`
 │
P6  exact module-call execution
 │
P7  synthetic per-module holder
 │
P8  projection methods + dynamic dispatch cutover
 │
P9  static exact route lowering + constant laziness
 │
P10 native/intrinsic executable authority
 │
P11 package artifact V8 cutover (amended)
 │
P12 reflection + LSP + source tooling
 │
P13 incremental + GC + performance + cleanup
 │
P14 final certification + checkpoint/walkthrough/handoff
```

Parallelism:

```text
P10 source/native authority research may begin after P3,
but runtime installation must rebase on P7/P8.

P11 wire work may begin after P3,
but end-to-end source-denied execution depends on P6/P8/P10.

P12 LSP route migration may mechanically begin in P1,
but reflection closure waits for P8.
```

Do not build the synthetic holder before P1–P3 are semantically coherent. A
holder populated from stale name-keyed export authority would encode the wrong
model into runtime structure.

---

# 6. T0 / G0 — takeover and reproducible baseline

## Goal

Establish exact local execution truth.

## Actions

Record:

```sh
git branch --show-current
git rev-parse HEAD
git rev-parse origin/next
git status --short
git diff --stat
git diff --cached --stat
```

Required branch relationship:

```text
active branch == next
```

If the local worktree intentionally contains user changes, preserve them.

Read:

```text
docs/implementation/LANG014/CHECKPOINT.md
docs/implementation/LANG014/module-functions-implementation-plan-v3-patch-grade.md
docs/spec/lang/callables/functions.md
docs/decisions/accepted/0099-*.md
docs/decisions/accepted/0100-*.md
docs/decisions/accepted/0102-*.md
```

Run initial compile census:

```sh
RUSTFLAGS='' cargo check -j 2 -p telos-modules
RUSTFLAGS='' cargo check -j 2 -p telos-semantic
RUSTFLAGS='' cargo check -j 2 -p telos-core
RUSTFLAGS='' cargo check -j 2 -p telos-lsp
```

If repository-local instructions impose a different build concurrency rule,
follow the current repository rule. Do not increase concurrency merely to make
the plan faster.

Run source-model census:

```sh
rg -n \
  'LinkedExport(Target)?|interface\.exports|SymbolicImportTarget::Binding\(' \
  telos-semantic telos-core telos-lsp telos-modules
```

Run runtime legacy census:

```sh
rg -n \
  'try_module_export_send|RuntimeExportRef|module\.exports|materialize_linked_exports' \
  telos-core
```

Run spec contradiction census:

```sh
rg -n \
  'receiverless|Activation has no receiver|declaration\.duplicate-name' \
  docs/specs/callables \
  docs/decisions/accepted/0099-*
```

## Evidence to record

Create a small execution note or update the checkpoint with:

```text
execution HEAD
origin/next
working-tree status
exact cargo-check outcomes
exact stale API error count
exact old-export references
exact legacy module-send references
```

Do not copy the earlier historical "34 errors" count unless the current run
produces 34.

## G0 acceptance

```text
local revision known
worktree hazards known
current compile failures recorded
spec conflict acknowledged
no production source modified before census
```

---

# 7. P0 — governance and normative reconciliation

## Why this patch comes first

The current spec says both:

```text
module functions are receiverless
same-base function + declaration is duplicate-name
```

while the current checkpoint and intended architecture say:

```text
runtime receiver is canonical ModuleObject
module is exact current module
exact selector is collision authority
```

Implementing the VM ABI without resolving this would make the code disagree
with accepted language text.

## Files

Primary:

```text
docs/spec/lang/callables/functions.md
docs/implementation/LANG014/CHECKPOINT.md
docs/implementation-spec/type-system-and-callables/module-functions.md
docs/decisions/accepted/0099-*.md
docs/decisions/accepted/0102-*.md
```

Do **not** silently mutate historical accepted decision rationale if project
governance treats accepted TDRs as immutable history.

## Required governance action

Census the next available TDR number and create a superseding/amending decision
record if that is the repository's accepted process.

The amendment must state:

1. "receiverless" means only **source-self-less**, not runtime-receiverless;
2. module functions execute with hidden receiver = canonical `ModuleObject`;
3. source `module` designates that receiver;
4. `module === __module__`;
5. `self`, `Self`, and `super` remain unavailable;
6. exact selector collision governs module behavior;
7. same-base disjoint selectors may coexist;
8. public export authority remains exact-selector route authority;
9. exact statically known module routes may lower directly;
10. dynamic module sends use the synthetic holder and ordinary Method dispatch.

## Normative examples

Legal:

```telos
class Parser {}

fn Parser=(_ config: Config) -> Unit {
    ...
}
```

Illegal:

```telos
class Parser {}

fn Parser -> Type {
    ...
}
```

Receiver:

```telos
fn owner() -> Module {
    module
}

owner() === __module__
```

## Tests

No runtime behavior should be changed in P0. Add or adjust spec snapshot tests
only if the repository validates decision/spec links mechanically.

## Suggested commit

```text
docs(lang014): reconcile hidden module receiver and exact selector authority
```

## P0 exit

No active normative document may still assert that module functions execute
with no runtime receiver or that unrelated same-base selectors collide.

Historical text may retain provenance if clearly superseded.

---

# 8. P1 — finish selector-route consumer migration

## Goal

Make the workspace consume the already-landed selector route model without
reintroducing the deleted name-keyed export model.

## Primary stale consumers

### Semantic

```text
telos-semantic/src/session.rs
telos-semantic/src/db/query.rs
telos-semantic/src/db/product.rs
telos-semantic/src/resolver.rs
telos-semantic/src/checker/context.rs
telos-semantic/src/phase_evidence.rs
```

### Core

```text
telos-core/src/modules/materialize.rs
```

For P1, core only needs to compile against routes. Full holder/projection
materialization is P7/P8.

### LSP

```text
telos-lsp/src/import_completion.rs
```

### Tests/fixtures

Migrate any fixture still constructing:

```rust
LinkedModuleInterface { exports: ... }
UnlinkedModuleInterface { exports: ..., function_exports: ... }
SymbolicImportTarget::Binding(...)
```

to current route structures.

The existing semantic module-function fixture under
`telos-semantic/tests/semantic/integration/advisory_analysis.rs` is known to
contain stale constructors.

## 8.1 Replace old linked export access

Old:

```rust
linked.interface.exports.get(name)
```

New consumer rule:

If the caller truly asks for a Getter capability:

```rust
linked.interface.getter_route(name)
```

If the caller reasons about an exact operation:

```rust
linked.interface.route(&selector)
```

If iterating public behavior:

```rust
linked.interface.routes.iter()
```

Do not translate every old use to `getter_route` mechanically.

## 8.2 Replace `LinkedExportTarget`

Map:

```text
old Binding(symbol)
    -> LinkedModuleRouteTarget::Binding { symbol, semantics, access }

old Module(module)
    -> LinkedModuleRouteTarget::Module(module)

new Function
    -> LinkedModuleRouteTarget::Function { module, selector }
```

Every match must deliberately decide what Function means. A caller that only
supports declaration/value Getter projection must reject/ignore Function
explicitly, not accidentally treat it as a binding.

## 8.3 Replace old tuple Binding patterns

Old:

```rust
SymbolicImportTarget::Binding(symbol)
```

New:

```rust
SymbolicImportTarget::Binding {
    symbol,
    semantics,
    access,
}
```

Do not discard `semantics`/`access` when the consumer performs runtime or
authorization reasoning.

## 8.4 Fix public-route DB product

Current:

```rust
pub enum PublicExportFact {
    Absent,
    Present(telos_modules::interface::LinkedExport),
}
```

Replace with a selector-aware product.

Recommended shape:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PublicModuleRouteFact {
    Absent,
    Present(telos_modules::interface::LinkedModuleRoute),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PublicModuleRouteProduct {
    pub module: ModuleId,
    pub selector: Selector,
    pub fact: PublicModuleRouteFact,
}
```

Recommended keys:

```rust
QueryKey::PublicModuleRoute(ModuleId, Selector)
QueryKey::ModuleBehaviorCatalog(ModuleId)
```

If `PublicExport(ModuleId, String)` must survive temporarily because older
semantic tests explicitly query Getter-by-name behavior, define it as a narrow
derived compatibility query over `Selector::getter(name)`. It must not remain
the authority for Methods or Setters.

## 8.5 Fix dependency mapping

Current `ModuleBehaviorRoute(module, selector)` dependency is effectively
mapped as though every route were a callable signature.

That is invalid for:

```text
binding Getter
binding Setter
static constant Getter
declaration Getter
child module Getter
```

Make route dependency fingerprint the route product itself.

Function consumers may then additionally depend on:

```text
CallableSignature(callable)
```

and body/executable products as appropriate.

Negative route lookup depends on:

```text
ModuleBehaviorCatalog(module)
```

or the public interface catalog for external access.

## 8.6 Materialization compile bridge

`telos-core/src/modules/materialize.rs` cannot retain old `.exports`.

At P1, make it iterate current Getter routes or current routes in a deliberately
transitional helper sufficient to compile. Do not build the final holder yet.

Preferred temporary bridge:

```rust
fn materialize_legacy_getter_projection_from_routes(...)
```

with a prominent deletion marker for P8.

It may project only Getter-equivalent Binding/Module routes required by current
runtime tests. Function routes must not be converted into callable-valued
exports.

The bridge exists only so the workspace can compile between P1 and P8.

## 8.7 LSP compile migration

Change `import_completion.rs` to enumerate routes.

Minimal P1 behavior:

```text
Getter -> display base name
Setter/Method -> preserve selector capability spelling
Module -> Getter-like module member
```

Full UX is P12.

## Red tests first

Add/adjust a route product test:

```rust
assert!(query_public_route(module, Selector::getter("value")).is_present());
assert!(query_public_route(module, Selector::method("value", [])).is_absent());
```

Add exact function import test at linker level if absent.

## P1 commands

```sh
RUSTFLAGS='' cargo check -j 2 -p telos-modules
RUSTFLAGS='' cargo check -j 2 -p telos-semantic
RUSTFLAGS='' cargo check -j 2 -p telos-core
RUSTFLAGS='' cargo check -j 2 -p telos-lsp
```

Focused tests:

```sh
RUSTFLAGS='' cargo test -j 2 -p telos-modules --test interface_extraction
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic module_function -- --nocapture
```

## P1 grep gate

Production source must have no stale current-model API:

```sh
rg -n \
  'LinkedExport(Target)?|interface\.exports|SymbolicImportTarget::Binding\(' \
  telos-semantic/src telos-core/src telos-lsp/src
```

Expected result: no active source-model consumer, excluding intentionally
versioned legacy artifact compatibility modules if separately named and
documented.

## Suggested commit

```text
lang014: finish selector route consumer migration
```

---

# 9. P2 — canonical module contribution and collision authority

## Problem

`telos-semantic::ModuleBehaviorSurface` and `telos-modules::InterfaceBuilder`
currently reconstruct module selector contributions independently.

The interface builder recognizes more declaration categories than the semantic
surface. This can make:

```text
semantic internal behavior
```

and:

```text
public interface route catalog
```

disagree.

## Goal

Create one canonical source contribution classification used by both layers.

## Dependency boundary

`telos-semantic` already depends on `telos-modules`; the reverse must not be
introduced.

Therefore put syntax-level contribution classification in `telos-modules` or a
lower neutral crate, then let semantic map those source contributions to
semantic targets.

Recommended conceptual API in `telos-modules`:

```rust
pub enum ModuleSourceContributionKind {
    DeclarationGetter { name: Box<str> },
    BindingGetter { name: Box<str>, semantics: ModuleBindingSemantics },
    BindingSetter { name: Box<str>, semantics: ModuleBindingSemantics },
    StaticConstantGetter { name: Box<str> },
    Function { selector: Selector },
    ChildModuleGetter { name: Box<str> },
}

pub struct ModuleSourceContribution {
    pub selector: Selector,
    pub kind: ModuleSourceContributionKind,
    pub range: SourceRange,
}
```

The exact public type names are not normative. The ownership boundary is.

## Contribution coverage

Audit and normalize at least:

```text
Class
Data
Trait
TypeAlias
TypeDefinition
Let
LetMut
Const
Function
child module exposure/projection where applicable
```

Do not add semantic targets for syntax forms that are intentionally not runtime
module behavior; document exclusions.

## Collision insertion

Never use unchecked map overwrite.

Canonical insertion:

```rust
match by_selector.entry(selector.clone()) {
    Vacant(v) => {
        v.insert(contribution);
    }
    Occupied(existing) => {
        diagnostics.push(exact_selector_collision(...));
        ambiguous.insert(selector);
    }
}
```

If a selector is ambiguous, do not silently choose declaration order.

## Required tests

Legal same-base:

```telos
class Foo {}
fn Foo=(_ config: Config) -> Unit { ... }
```

Legal Getter vs zero-arg Method:

```telos
fn version -> Int { 1 }
fn version() -> Int { 2 }
```

Legal binding + Method:

```telos
let parse = 1
fn parse(_ x: Int) -> Int { x }
```

Illegal exact collision:

```telos
class Foo {}
fn Foo -> Type { ... }
```

Illegal binding Setter collision:

```telos
let mut value = 1
fn value=(_ x: Int) -> Unit { ... }
```

Illegal typed pseudo-overload:

```telos
fn parse(_ x: Int) -> Int { x }
fn parse(_ x: Bool) -> Bool { x }
```

because type does not alter selector.

## P2 acceptance

For every contribution fixture:

```text
semantic ModuleBehaviorSurface selector set
==
interface builder canonical local selector set
```

before export filtering.

## Suggested commit

```text
lang014: unify module selector contribution authority
```

---

# 10. P3 — complete semantic exact route consumption

This is the semantic closure patch.

## 10.1 Unqualified Method call

Preserve current lexical-first behavior.

Target order:

```text
1 lexical/local callable value
2 current-module exact authored Method
3 imported exact callable capability
4 existing implicit-self / constructor / contextual fallbacks
```

Do not allow an imported module function to masquerade as a local value.

For an imported capability:

```telos
from .math import sqrt(_)

sqrt(x)
```

obtain:

```rust
SymbolicImportTable::capability("sqrt", &selector)
```

then:

```rust
SymbolicImportTarget::Function { provider, selector }
```

and construct canonical:

```rust
CallableId::new(
    module_behavior_declaration(provider),
    selector,
    DispatchSide::Instance,
)
```

Resolve its signature through existing callable signature authority.

## 10.2 Bare Getter module function

Support:

```telos
fn version -> Int { 7 }

let x = version
```

A bare Getter must resolve `#version`.

It must not resolve `#version()`.

Precedence remains lexical binding first.

## 10.3 Imported Getter capability

For:

```telos
from .settings import value
```

a bare use resolves the exact public Getter route.

If the route is a module function Getter, it is an exact callable Getter.
If it is a Binding Getter, it is a projection.
If it is declaration-backed, preserve declaration denotation.

## 10.4 Qualified exact module Method

Replace the current:

```rust
ctx.resolve_module_export_value(alias, name)
```

then callable-value invocation behavior.

For:

```telos
import .math as math
math.sqrt(x)
```

resolve the receiver expression to:

```rust
SemanticDenotation::ModuleDescriptor(math_id)
```

build exact selector from call syntax, then query:

```text
public LinkedModuleRoute(math_id, selector)
```

because this is external/public module access.

Function target:

```rust
LinkedModuleRouteTarget::Function {
    module: provider,
    selector: canonical_selector,
}
```

becomes canonical `CallableId` for signature application.

## 10.5 Qualified exact Getter

For:

```telos
math.pi
math.FloatKernel
math.version
```

query exact Getter selector.

Preserve target-specific denotation:

```text
Binding              -> binding/static constant knowledge
Declaration Getter   -> exact DeclarationId / nominal provenance
Module               -> ModuleDescriptor(child)
Function Getter      -> exact CallableId application with arity 0
```

Do not erase declaration provenance merely because all are Getter-shaped.

## 10.6 Qualified Setter

For:

```telos
settings.precision = 16
```

query:

```text
#precision=(_)
```

and validate public access + mutability.

Do not infer setter permission from Getter export.

## 10.7 Current `module` qualified use

Inside module function:

```telos
module.helper(x)
```

receiver denotation is exact current `ModuleId`.

This is internal behavior access, not external export lookup.

Use `ModuleBehaviorSurface`, not the public interface, so unexported same-module
helpers remain callable.

## 10.8 Immutable module aliases

If semantic flow retains exact denotation:

```telos
let m = math
m.sqrt(x)
```

allow exact route resolution.

If value is only broad:

```telos
let m: Module = choose()
```

do not assume module-specific selectors.

## 10.9 Type-position qualification

Keep nominal type qualification distinct from arbitrary Getter execution.

For:

```telos
let x: math.FloatKernel
```

only a declaration-backed route establishes nominal declaration identity.

An authored:

```telos
fn FloatKernel -> Type { ... }
```

must not become a nominal declaration path.

## 10.10 Remove old behavior gateway

After exact route tests pass, retire:

```text
CheckingContext::module_value_exports
resolve_module_export_value
```

as general behavior authority.

A narrow Getter-value compatibility helper may remain temporarily only for
older family/value semantics and must route through exact Getter route
authority.

## 10.11 Callable-valued export behavior change

Current legacy behavior allows a Getter-returned callable to be invoked by:

```telos
api.callback(x)
```

That must no longer be interpreted as "read `callback`, then call it".

Final semantics:

```telos
api.callback(x)
```

means exact Method selector:

```text
#callback(_)
```

If only Getter `#callback` exists, this fails.

Explicit value call:

```telos
(api.callback)(x)
```

reads Getter then invokes returned callable.

Add migration diagnostics/tests.

## Semantic tests

Same module:

```telos
fn add(_ a: Int, _ b: Int) -> Int { a + b }
let x = add(1, 2)
```

Getter:

```telos
fn answer -> Int { 42 }
let x = answer
```

Cross-module Method:

```telos
// provider
export fn add(_ a: Int, _ b: Int) -> Int { a + b }

// client
import .provider as provider
let x = provider.add(1, 2)
```

Selective:

```telos
from .provider import add(_)
let x = add(1, 2)
```

Alias:

```telos
export parse(_) as decode
```

must retain canonical target `#parse(_)`.

## Incremental semantic assertions

Successful exact route:

```text
depends on exact route
```

Missing exact route:

```text
depends on route catalog
```

Unrelated route edit:

```text
does not invalidate unrelated exact route consumer
```

## Suggested commit

```text
lang014: consume exact module routes in semantic resolution
```

---

# 11. P4 — publish exact module invocation lowering facts

## Goal

Bridge semantic exact `CallableId` selection to compiler execution without
compiler-side name resolution.

## Existing reusable facts

`ExpressionAnalysis` already publishes:

```rust
pub callable: Option<CallableId>
pub call_specialization: Option<CallSpecialization>
```

`CallableApplicationTarget::exact` already carries:

```rust
InvocationTargetId::Behavioral(callable)
```

The compiler lowering layer already has:

```rust
ExecutableInvocationTarget::Behavioral
```

Do not add a new semantic call identity.

## Recommended lowering product

Add a general exact invocation site to `ModuleLoweringSemantics`.

Example:

```rust
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ResolvedInvocationSpec {
    pub target: ExecutableInvocationTarget,
    pub arity: u8,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}

pub resolved_invocations:
    BTreeMap<LoweringSite, ResolvedInvocationSpec>;
```

Use a site kind such as:

```rust
LoweringSiteKind::ResolvedInvoke
```

Name is non-normative.

## Projection algorithm

While projecting each callable analysis:

1. inspect checked call expressions;
2. if `expression.callable` is a module function:
   - require complete/ready semantic status;
   - obtain exact canonical `CallableId`;
   - derive `FamilyOperationShape` from exact selector;
   - project to `ExecutableInvocationTarget::Behavioral`;
   - attach arity;
   - attach call environment recipe when generic specialization requires it;
3. insert by stable source site;
4. reject conflicting executable meaning at the same site.

Do not infer target from source spelling.

## Generic call environment

This is mandatory.

Example:

```telos
fn identity<T: Type>(_ value: T) -> T {
    value
}

let a = identity(1)
let b = identity("x")
```

must carry the same checked generic bindings and conformance evidence that
ordinary calls use.

Trace and reuse:

```text
ModuleLoweringSemantics.call_environment_recipes
CallEnvironmentSite
RuntimeCallEnvironmentRecipe
CallSpecialization
```

Do not land a monomorphic-only exact call bridge.

## Compiler consumption

At `Expr::UnqualifiedCall` and exact qualified module `MethodCall`:

```text
if resolved invocation spec exists:
    compile arguments
    add exact target/descriptor to chunk semantic pool
    emit exact resolved invocation
    return
else:
    existing ordinary path
```

Do not call `resolve_bare_name` to rediscover a semantically selected module
function.

## Bytecode

Prefer reusing:

```rust
Bytecode::InvokeResolvedAssociated {
    target,
    arity,
}
```

in the first implementation.

The bytecode name is broader-history terminology; renaming it is not required
for LANG014 and would create unnecessary artifact churn.

If call-environment attachment cannot be represented cleanly by the existing
target pool, introduce a descriptor index rather than a new free-function
bytecode family.

## P4 tests

Compiler projection unit:

```text
semantic selected module CallableId
-> lowering.resolved_invocations contains exact target
```

Generic projection:

```text
identity<T> call
-> exact target
-> nonempty runtime call environment recipe
```

No runtime execution gate yet.

## Suggested commit

```text
lang014: project exact module invocation lowering
```

---

# 12. P5 — hidden module receiver compiler ABI and `module`

## Problem

`compile_behavior_member` currently routes module functions through ordinary
method compilation. `compile_block(..., is_method = true, ...)`:

```text
names slot 0 self
sets has_self = true
lets nested closures inherit self
```

That violates module-function semantics.

## 12.1 Replace boolean receiver mode

Introduce an explicit classification.

Recommended:

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ActivationReceiverMode {
    MethodSelf,
    HiddenModule,
    Block,
}
```

Or equivalent fields:

```text
slot0_kind
source_self_available
nested_self_capture
local_return_kind
```

Do not encode the semantics back into another ambiguous boolean.

## 12.2 Required mode behavior

| Mode | Slot 0 | source `self` | local return | nested class-self inheritance |
|---|---|---:|---:|---:|
| `MethodSelf` | ordinary receiver | yes | yes | yes |
| `HiddenModule` | ModuleObject | no | yes | no |
| `Block` | existing block receiver/layout | existing semantics | block semantics | existing semantics |

## 12.3 FunctionState changes

Replace the assumption:

```rust
has_self = is_method || enclosing.has_self
```

with explicit lexical class-self capability.

A hidden module receiver is not a class-self capability.

Suggested state split:

```rust
receiver_mode: ActivationReceiverMode
has_source_self: bool
captures_source_self: bool
```

Avoid retaining a field called `has_self` whose value is true for module
functions.

## 12.4 Compile detached module methods with HiddenModule

At:

```text
telos-core/src/compiler/lib/impl_decl.rs
DetachedMethodSource::ModuleFunction
```

call the shared behavior compiler with:

```text
receiver mode = HiddenModule
```

Ordinary class Method/Getter/Setter/Index remain `MethodSelf`.

## 12.5 Lower `Expr::CurrentModule`

Current compiler returns:

```text
CurrentModuleUnsupported
```

Replace.

Inside `HiddenModule` activation:

```text
load local slot 0
```

No global lookup.

At module top level:

```text
load canonical current module object
```

The simplest existing-compatible path may be `__module__` global loading, since
materialization already binds `__module__` to the module object. If a dedicated
current-module opcode/context slot is architecturally cleaner, use it only if
it does not create unnecessary artifact changes.

Identity must hold:

```telos
module === __module__
```

## 12.6 Reject malformed self paths

The semantic checker already rejects source `self`, `Self`, and `super`.

Compiler defensive behavior must not turn malformed/unvalidated `self` syntax
into slot 0 merely because the slot exists.

## Tests

Compile-level:

```text
module function closure local[0] is hidden receiver, not source-self binding
nested closure does not acquire class self
```

Runtime-ready fixture for P6:

```telos
fn owner() -> Module {
    module
}
```

## Suggested commit

```text
lang014: add hidden module receiver activation mode
```

---

# 13. P6 — execute exact module calls through the existing resolved invocation lane

This patch establishes the first real end-to-end executable module function.

## 13.1 Generalize exact behavioral binding

Current:

```text
VM::bind_behavioral_associated_target
```

handles:

```text
declaration-class behavior
conformance detached methods
```

Add module callable handling before declaration-class resolution:

```rust
if callable.is_module_function() {
    let module_id = callable.owner.module();

    let module_object = self
        .module_registry
        .get(module_id)
        .ok_or_else(...)?
        .object;

    let method = self
        .detached_method_objects
        .get(callable)
        .copied()
        .ok_or_else(...)?

    return Ok(ResolvedBehavioralAssociatedTarget {
        receiver: Value::obj(module_object),
        method,
    });
}
```

Use the existing canonical helper for identifying module functions rather than
checking owner name string manually.

## 13.2 Keep exact invocation semantics

`InvokeResolvedAssociated` currently:

1. reads exact target;
2. binds exact method + receiver;
3. inserts receiver before args;
4. calls Method directly.

That is exactly the desired same-module/imported exact module-call shape.

No hierarchy walk.

No dNU.

No exported-value forwarding.

## 13.3 Apply runtime call environment

Ensure generic exact module calls install the projected
`RuntimeCallEnvironmentRecipe` before calling the method.

Do not assume `call_method` reconstructs specialization.

Trace the ordinary generic invoke path and use the same helper that prepares
runtime type/conformance bindings.

If needed, change the executable descriptor from:

```text
target only
```

to:

```text
target + optional call_environment_recipe
```

while preserving portable artifact encoding.

## 13.4 First executable gates

### Same module

```telos
fn add(_ a: Int, _ b: Int) -> Int {
    a + b
}

let result = add(2, 3)
```

Assert runtime:

```text
result == 5
```

Disassembly should show exact resolved invocation, not:

```text
GetGlobal add
Invoke call
MakeFamily
MakeBoundMethod
```

### Current module identity

```telos
fn owner() -> Module {
    module
}

let same = owner() === __module__
```

Assert true.

### Getter

```telos
fn version -> Int {
    7
}

let result = version
```

Assert 7.

### Generic

```telos
fn identity<T: Type>(_ value: T) -> T {
    value
}

let a = identity(1)
let b = identity("hello")
```

Assert both.

### Imported exact

Provider:

```telos
export fn add(_ a: Int, _ b: Int) -> Int {
    a + b
}
```

Client:

```telos
from .provider import add(_)
let result = add(2, 3)
```

### Qualified exact

```telos
import .provider as provider
let result = provider.add(2, 3)
```

## 13.5 Performance assertion at this stage

For same-module exact call:

```text
Family allocation      0
BoundMethod allocation 0
export map lookup      0
selector decode        0
forwarding frame       0
authored call frame    1
```

Instrumentation may use existing allocation counters if available; otherwise
assert bytecode/lowering structure and add runtime counters only if they fit
existing test infrastructure.

## Suggested commit

```text
lang014: execute exact module function calls
```

---

# 14. P7 — synthetic per-module runtime holder

P6 proves execution without waiting for the full dynamic object-model cutover.
P7 now gives modules ordinary behavioral identity.

## 14.1 Add holder to ModuleObject

Add:

```rust
pub behavior_class: Option<ClassId>
```

or another explicit holder field.

Prefer an invariant-strengthened accessor:

```rust
pub fn behavior_class(&self) -> ClassId
```

that fails internally if materialization incorrectly skipped holder creation.

Do not overload `module.class` terminology in the Rust struct if it becomes
confusing with source `Module#class`; choose one name and use it consistently.

## 14.2 Factor class-pair allocation

Current `VM::create_class` mixes:

```text
class/metaclass allocation
superclass wiring
field layout
ClassKey registration
typing nominal registration
```

Extract a lower-level helper.

Example:

```rust
fn create_runtime_class_pair(
    &mut self,
    display_name: &str,
    superclass: ClassId,
) -> ClassId
```

Behavior:

```text
allocate metaclass
metaclass.class = Metaclass
metaclass.superclass = superclass.class

allocate class
class.class = metaclass
class.superclass = superclass

no ClassKey insertion
no source field layout
no nominal declaration registration
no source global
```

Keep ordinary `create_class` implemented on top of it plus source-specific
registration.

## 14.3 Superclass choice

```text
ModuleKind::Module
    -> superclass = universe.classes.module_class

ModuleKind::Package
    -> superclass = universe.classes.package_class
```

## 14.4 Allocation phase

`materialize_program` currently allocates all ModuleObjects in Phase 1.

Add holder allocation immediately after all ModuleObjects exist and before any
initializer can run.

Recommended:

```text
Phase 1a allocate ModuleObjects
Phase 1b allocate module behavior class pairs
Phase 2  context intrinsics / ownership
...
```

The holder may depend on primordial `Module`/`Package` classes, not on source
module initializer state.

## 14.5 Universe artifact topology

Apply the same holder helper in:

```text
materialize_universe_artifact_topology
```

Do not make source-compiled programs and source-free Universe artifacts use
different module object models.

## 14.6 Value::class

Change:

```rust
Object::Module(module) => primordial Module/Package
```

to:

```rust
Object::Module(module) => module.behavior_class()
```

Any bootstrap-time exception must be narrowly localized and documented.

## 14.7 Install authored detached methods

After `compile_detached_methods` has produced the module function's MethodObject:

```text
selector symbol
-> Module⟨m⟩.methods
-> MethodObject
```

Set:

```text
method.holder = Some(module_holder)
```

Do not change canonical semantic `CallableId`.

Finalize/rebuild `base_names` for the holder using the existing class
finalization helper.

## 14.8 Access owner

Do not blindly set module function `access_owner` as though it were a source
class private/protected owner.

Preserve module/package runtime origin through the existing `RuntimeAccessOrigin`
machinery or a module-specific access descriptor.

Public export authorization is not the same as Method visibility.

## P7 tests

```text
every normal ModuleObject has behavior_class
ordinary holder superclass == Module
package holder superclass == Package
holder metaclass superclass follows parallel rule
Value::class(module) == holder
holder exists before initializer
same holder identity throughout module lifetime
authored method installed under exact selector
same-base distinct selectors coexist in holder table
```

Cycle test:

Two modules importing each other must see stable module objects/holders before
initializer execution according to existing module cycle rules.

## Suggested commit

```text
lang014: materialize per-module behavior classes
```

---

# 15. P8 — projection MethodKind and dynamic module-dispatch cutover

## Goal

Make module bindings/constants/declarations/children ordinary Method behavior
without compiling synthetic closures.

## 15.1 Add projection implementation kind

Recommended:

```rust
#[derive(Debug, Clone, Copy)]
pub enum ModuleProjection {
    BindingGet(BindingRef),
    BindingSet(BindingRef),
    StaticConstantGet(RuntimeStaticConstantRef),
    ModuleGet(ObjRef),
    DeclarationGet(RuntimeDeclarationRef),
}

pub enum MethodKind {
    Closure(ObjRef),
    Primitive(PrimitiveFn),
    ModuleProjection(ModuleProjection),
}
```

`RuntimeDeclarationRef` is illustrative. Reuse an existing canonical runtime
descriptor if one already represents declaration-backed module values.

Do not store source AST in a MethodObject.

## 15.2 Projection execution

Extend the central Method invocation path.

### Binding Getter

Arity:

```text
0
```

Operation:

```text
read target module global slot
return value
```

### Binding Setter

Arity:

```text
1
```

Operation:

```text
validate mutable route
write target slot
return language-defined assignment/setter result
```

Do not install Setter projection for immutable binding.

### Static constant Getter

Arity 0.

Operation:

```text
resolve/materialize RuntimeStaticConstantRef lazily
return cached canonical value
```

### Module Getter

Return canonical child/target ModuleObject.

### Declaration Getter

Return canonical runtime declaration value, commonly a class/data/trait
descriptor according to existing runtime representation.

Static nominal provenance remains semantic metadata; runtime projection returns
the runtime value only.

## 15.3 Install route Methods on holder

Materialize public exact routes from:

```text
LinkedModuleInterface.routes
```

under public selectors.

Authored functions exist on the holder under their canonical/internal
selectors.

Alias case:

```telos
export parse(_) as decode
```

may require a public holder entry for:

```text
#decode(_)
```

that forwards to canonical `#parse(_)` without inventing a new semantic
`CallableId`.

Prefer a compact forwarding projection/alias descriptor rather than Telos
closure bytecode.

## 15.4 Internal versus public behavior

The holder is the concrete behavioral class of the module, so authored internal
functions may be installed for exact internal/dynamic reflection.

However public dynamic access must still honor export authorization.

Do not make:

```text
installed on holder == externally public
```

the rule.

Use runtime origin/access checks or public route metadata so an external dynamic
send cannot invoke an unexported internal function merely because it exists in
the holder.

## 15.5 Delete legacy export send gateway

After dynamic holder tests are green, remove ordinary use of:

```text
try_module_export_send_with_environment
try_module_export_send_dynamic
```

from dispatch.

Delete or demote the implementation itself.

Normal dynamic send becomes:

```text
receiver module
-> Value::class = Module⟨m⟩
-> ordinary inline cache
-> method lookup
-> Closure / Primitive / ModuleProjection
```

## 15.6 Remove implicit Getter-then-call forwarding

Delete legacy semantics:

```telos
module.callback(args)
```

when only Getter `#callback` exists.

Final:

```telos
module.callback(args)
```

requires Method selector `#callback(_)`.

Explicit:

```telos
(module.callback)(args)
```

performs Getter then callable-value invocation.

## 15.7 Runtime export map

`ModuleObject.exports` must no longer be dynamic behavior authority.

Options after cutover:

1. remove it entirely if reflection can use route metadata;
2. keep a read-only compatibility metadata view temporarily, but no send path
   consults it.

Prefer deletion once all consumers migrate.

## P8 tests

Dynamic authored method:

```text
module value
-> ordinary Method lookup on holder
-> authored MethodObject
```

Projection tests:

```text
Getter binding
Setter binding
static constant Getter
child module Getter
declaration Getter
alias Method
```

Negative:

```text
unexported dynamic route denied externally
immutable binding has no Setter
Getter-only callable value is not forwarded as Method call
```

Dispatch instrumentation:

```text
legacy module-export gateway call count == 0
```

## Suggested commit

```text
lang014: cut module dispatch over to behavior holders
```

---

# 16. P9 — static exact route lowering and static-constant laziness

The holder completes dynamic behavior. Static known routes should be cheaper.

## 16.1 Static exact tiers

Implement:

```text
L0 exact ModuleDescriptor + exact route
    direct operation

L1 concrete runtime ModuleObject
    holder IC dispatch

L2 broad Module type / unknown concrete module
    only broad Module behavior
```

## 16.2 Direct Binding Getter

For exact route:

```rust
LinkedModuleRouteTarget::Binding {
    symbol,
    semantics,
    access: Getter,
}
```

lower to canonical linked slot read.

Do not send Getter through holder.

## 16.3 Direct Binding Setter

Exact mutable Setter route lowers to direct linked slot write.

Preserve access checks already proven semantically; runtime may keep a
defensive boundary.

## 16.4 Static constant

Retain:

```rust
RuntimeStaticConstantRef {
    module,
    name,
}
```

during linkage/materialization.

Do not call:

```rust
ensure_static_constant_materialized(...)
```

merely to create an export or linked read.

Materialize only on actual value read.

## 16.5 Declaration Getter

Exact known declaration Getter may lower to direct canonical declaration value
load.

Do not execute arbitrary authored Getter for type-position lookup.

## 16.6 Child module Getter

Exact route lowers to registered canonical child ModuleObject.

## 16.7 Exact authored function

Continue P6 exact invocation lane.

The holder remains the dynamic fallback; exact static call does not need a
Method lookup.

## Constant-laziness test

Provider:

```telos
export const expensive = expensiveConstComputation()
```

Consumer imports provider but never reads `expensive`.

Assert no runtime constant materialization occurred.

Then read once; assert materialized once.

Read again; assert same cached value/no second materialization.

## Performance gates

Static Binding Getter:

```text
heap allocations       0
method lookup          0
selector decode        0
closure frame          0
linked slot read       1
```

Static exact authored call:

```text
Family allocation      0
BoundMethod allocation 0
export map lookup      0
selector decode        0
```

## Suggested commit

```text
lang014: lower exact module routes directly and preserve lazy constants
```

---

# 17. P10 — native and intrinsic module-function executable authority

## Problem

Current semantic completeness effectively treats:

```text
non-executable source body
```

as:

```text
pending module function
```

That is wrong for valid `native` and implemented `intrinsic` declarations.

## 17.1 Make completeness implementation-kind aware

Target logic:

```text
Telos function:
    complete iff checked executable body exists

native function:
    complete iff exact registered native runtime implementation exists

intrinsic function:
    complete iff owning compiler/runtime intrinsic implementation exists

foreign:
    fail closed unless a separately implemented FFI module-function route exists
```

Do not use `body.is_executable()` alone.

## 17.2 Exact native identity

Native resolution must bind by canonical semantic identity.

Prefer:

```text
CallableId
```

or:

```text
stable module identity + exact Selector + implementation descriptor
```

Do not use base name alone.

## 17.3 Runtime MethodObject

For a valid native module function, create/install:

```rust
MethodKind::Primitive(...)
```

on `Module⟨m⟩`, with the same exact selector and semantic callable metadata.

Do not wrap primitive in a Telos closure.

## 17.4 Intrinsic authority

Compiler/runtime intrinsics must have explicit registered executable semantics.

An intrinsic declaration with no registered implementation remains incomplete
or unsupported according to the owning spec.

## 17.5 Bottom intrinsics belong to P3

The user's current request is to implement `unsupported()`, `unreachable()`,
and `unimplemented()`. Their source, semantic, runtime, and artifact contracts
belong to the separate
[P3 plan](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md) and its
canonical [specification](../../spec/lang/intrinsics/README.md). P2 owns module
function route and incrementality work; it must not model these reserved calls
as module functions or reintroduce the old unsupported singleton. P3 must
complete before P2 or P14 can claim final Universe or checkpoint certification.

## 17.6 Const native

A native function does not become statically callable merely because runtime
implementation exists.

`const native fn` requires:

```text
runtime native registration
+
static implementation registration/agreement
```

using the existing const-native architecture.

## Tests

```text
bodyful Telos fn complete
valid native bodyless fn complete
valid intrinsic bodyless fn complete
unregistered native fn incomplete/error
unregistered intrinsic fn incomplete/error
foreign unsupported
const native without static authority rejected for static call
const native with both authorities statically callable
```

## Suggested commit

```text
lang014: complete native and intrinsic module callable authority
```

---

# 18. P11 — production package artifact V8 cutover

### 2026-11-10 amendment: linked route authority and closure

This amendment supersedes the schema-7-only limit and the earlier instruction
to leave `unsupported()` unimplemented. The user's expanded requirements resolve
the P11 and P13 consultation gates and add intrinsic implementation to P2.

- P11: introduce a versioned package wire containing both unlinked route
  provenance and the linker's final canonical target. Each linked route records
  either its exact-route origin or a pattern origin with its matched remote
  selector. Validate exact-route coverage, pattern matching and rebasing,
  selector uniqueness, and target integrity. Pattern expansion produces linked
  keys absent from the V7 exact-route table, so whole-table parity is invalid.
  Old wires remain decodable but must fail closed
  when they lack the authority needed for source-free materialization. Prove
  the path through source-denied loading, including aliases and re-exports.
- P13: publish exact internal route and catalog query products over the existing
  behavior surface. Drive public exact-route invalidation from linked-route
  deltas, and normalize module-function changes into ordinary callable roots.
  Prove positive and negative lookup invalidation in workspace sessions.
- Intrinsic: implement the requested control semantics and remove the old
  sentinel only under an applicable language contract. Preserve the distinction
  between ordinary invocation failure and bilateral candidate decline.
- P14: certify the completed architectures and record the evidence; a codec
  round trip or direct query test alone does not close P11 or P13.

### 2026-11-10 amendment: selector-aware import authority

The P11 wire contract adds a dense selector-syntax sidecar to `ModuleWorldV8`,
keyed by module, import row, and item row. It covers every item in selective
imports and re-exports, retaining exact or pattern syntax and component spans.
The V7/V5 common rows stay unchanged. V8 validation checks full ordered
coverage, selector structure, ranges, and agreement with common names, aliases,
and spans. A V8 loader must not synthesize a Getter for a missing sidecar row or
relink from source.

Selector syntax participates in a new fingerprint domain/version. Existing
V2–V7 stored fingerprints keep their historical meaning. P11 projection/loading
owns serialization and materialization; `telos-modules/src/fingerprint.rs`
owns the source fingerprint change, coordinated with P13's exact-route delta
roots. Older schemas remain readable, but source-free materialization fails
closed when the operation requires route authority that the schema never
stored. This amendment supersedes the historical V7-only artifact instructions
and the earlier preliminary wire recommendation below.

### 2026-11-11 amendment: bottom-intrinsic work belongs to P3

This amendment supersedes the 2026-11-10 reference to adding intrinsic
implementation to P2 and the earlier `unsupported()` deferral in §0 and
§17.5. The user requested implementation of all three bottom forms. Their
canonical semantics are specified in
[`docs/spec/lang/intrinsics/README.md`](../../spec/lang/intrinsics/README.md), and
their implementation contract is
[`LANG014.C1.P3`](LANG014.C1.P3-bottom-intrinsics-implementation-plan.md).
P3 is a separate lane in `LANG014.C1`; P2 continues to own module-function
route, artifact, tooling, and incrementality closure. P2 and P14 may not claim
final Universe or checkpoint certification until P3 completes. General
bodyless `intrinsic fn` authority for ordinary module functions remains under
P2 §17.4 and its exact-registration rule.

## Problem

`telos-modules` can project schema 7, but the production package writer still
encodes schema 6 and therefore drops selector routes.

## 18.1 Writer migration

In:

```text
telos-core/src/modules/package_artifact.rs
```

replace:

```rust
project_package_module_world_v6(...)
MODULE_WORLD_SCHEMA_V6
```

with V7 equivalents.

Recommended flow:

```rust
let mut module_world_v7 =
    project_package_module_world_v7(...)?;

module_world_v7.module_world.external_projects.extend(...);
module_world_v7.module_world.refresh_portable_topology_fingerprint()?;
module_world_v7.validate(limits)?;

let module_world_bytes = module_world_v7.encode()?;
let semantic_module_world = module_world_v7.module_world.clone();
```

Existing semantic/query export APIs that consume `ModuleWorldV5` may continue
to receive the inner world while the module section itself stores full V7.

## 18.2 Container schema

Write:

```text
SectionKind::ModuleWorld
schema = MODULE_WORLD_SCHEMA_V7
```

Update package artifact reader/preflight code to accept V7.

Keep explicit compatibility reading for prior package artifacts if required by
current repository compatibility policy.

## 18.3 Do not casually migrate canonical Universe wire

`telos-core/src/modules/canonical_artifact.rs` currently has an older explicit
module-world schema path with its own historical ruling.

Do not silently change canonical Universe artifact schema merely because package
artifacts move to V7.

If source-free Universe requires selector-route persistence, open a separate
narrow consultation/amendment and prove compatibility requirements first.

## 18.4 Semantic artifact roots

Remove the stale exclusion:

```rust
is_module_behavior_callable(callable)
```

from semantic artifact root publication once selector route authority is
persisted.

Artifact semantic world must include module callable:

```text
CallableSemanticSignature
generic parameters
where clauses
const/static eligibility
documentation/provenance where retained
body/executable authority needed by package image
```

## 18.5 Executable capture

Ensure detached authored module MethodObjects or their reconstructible
executable products are captured by the package executable pipeline.

Do not serialize:

```text
ObjRef
ClassId
synthetic holder handle
process-local MethodObject pointer
```

Serialize stable semantic identity + executable representation.

## 18.6 Artifact materialization

On load:

1. reconstruct ModuleObjects;
2. reconstruct per-module holders;
3. reconstruct/install authored methods;
4. install projection methods from persisted routes;
5. preserve canonical alias targets;
6. run initializers under existing lifecycle rules.

## Source-denied E2E

Provider package:

```telos
export fn add(_ a: Int, _ b: Int) -> Int {
    a + b
}
```

Build `.telosc`.

Remove/deny provider source in test environment.

Consumer:

```telos
from provider import add(_)
let result = add(2, 3)
```

Compile/run from artifact only.

Assert:

```text
result == 5
canonical provider/selector identity preserved
```

Also test:

```text
Getter
Setter
alias
re-export
generic module function
static constant laziness
```

## Suggested commit

```text
lang014: persist module selector routes in package artifacts
```

---

# 19. P12 — reflection, LSP, and source tooling closure

## 19.1 Runtime reflection

After holder cutover, ordinary behavior reflection must see module Methods.

Required:

```telos
module.class.methods
```

or the current equivalent reflection surface must include:

```text
authored module functions
generated projection methods
public aliases as appropriate
```

Projection methods should expose generated/projection provenance rather than
pretending they are source `fn` declarations.

## 19.2 respondsTo / understands

Exact selector semantics:

```text
#value
#value=(_)
#value()
#value(_)
```

must remain distinct.

No base-name-only answer.

## 19.3 methodFor / bind

An authored module function Method should bind receiver:

```text
canonical ModuleObject
```

A generated projection Method should bind the same module receiver.

## 19.4 Export reflection

If the module reflection API reports public exports, derive it from public route
authority, not from holder method visibility.

Report:

```text
public selector
canonical target identity
alias/re-export provenance where specified
```

## 19.5 LSP import completion

Replace old `LinkedExportTarget` path completely.

Completion candidates derive from:

```text
LinkedModuleInterface.routes
```

Suggested presentation:

```text
value
value=(_)
parse(_)
parse(_, mode:)
```

Use the language's canonical selector spelling.

## 19.6 Definition/navigation

For:

```telos
export parse(_) as decode
```

navigation from `decode` should be able to reach:

```text
alias/export site
canonical parse declaration
```

according to existing LSP multi-target conventions.

## 19.7 Rename

Renaming canonical `parse` updates exact selector references that target the
canonical function.

Renaming only public alias `decode` does not rename `parse`.

## 19.8 Operator/subscript selector capabilities

Re-census selective import/export grammar.

If authored module operator/subscript functions can be declared but not
selectively imported/exported, close the grammar/tooling gap here or in a
dedicated syntax patch before P12 closes.

Reuse the existing selector parser; do not create another selector grammar.

## Suggested commit

```text
lang014: align module function reflection and tooling
```

---

# 20. P13 — incremental precision, GC, performance, and structural cleanup

## 20.1 Incremental exact route keys

Required invalidation behavior:

### Body-only edit

```text
selector/signature unchanged
```

must preserve exact route identity.

Invalidate executable/body products, not unrelated route consumers.

### Selector edit

```text
#parse(_)
-> #parse(_, mode:)
```

invalidates old route consumers and catalog lookup.

### Add previously missing selector

Consumers of failed lookup must recompute through catalog dependency.

### Export-only edit

Internal body consumers should not invalidate solely because external
authorization changed.

External public-route consumers must invalidate.

### Alias edit

Public alias consumers invalidate.

Canonical target `CallableId` remains stable.

## 20.2 GC

Add holder edge:

```text
ModuleObject -> behavior_class
```

to module tracing.

Add projection edges:

```text
BindingRef.module
RuntimeStaticConstantRef.module
ModuleGet ObjRef
Declaration runtime object reference, if any
alias Method reference, if design uses one
```

Do not create fake GC edges for stable semantic IDs.

ClassObject already traces installed Methods.

## 20.3 Detached method rooting

Ensure detached MethodObjects survive:

```text
compile
-> holder installation
```

and are not redundantly rooted forever after holder ownership becomes
sufficient.

Do not optimize root lifetime until tests prove capture/materialization
requirements.

## 20.4 Performance assertions

### Same-module exact call

```text
Family allocations              0
BoundMethod allocations         0
module export map lookup        0
selector string decode          0
extra forwarding call frame     0
ordinary authored frame         1
```

### Exact static Getter

```text
heap allocation                 0
Method lookup                   0
selector decode                 0
Telos closure frame             0
direct linked operation         1
```

### Warm dynamic projection

```text
ordinary IC hit                 yes
heap allocation                 0
projection ClosureObject        0
Telos bytecode frame            0
```

### Static constant

```text
route creation                  no materialization
import authority                no materialization
first actual read               <= 1 materialization
subsequent reads                cached
```

## 20.5 Remove transitional names and aliases

Once all downstream code is migrated, consider renaming legacy semantic aliases:

```text
ModuleFunctionTable
ModuleFunctionCollection
```

to behavior-surface terminology if they no longer aid compatibility.

Do this only after functional gates; do not mix mass renaming into execution
patches.

## 20.6 Dead-code grep gates

Production source should have no ordinary path through:

```text
LinkedExport
LinkedExportTarget
LinkedModuleInterface.exports
try_module_export_send_*
CurrentModuleUnsupported
ModuleFunctionUnsupported for supported module functions
module_value_exports as behavior authority
```

Versioned legacy artifact readers may retain explicitly version-namespaced old
wire structs.

## Suggested commit

```text
lang014: certify module behavior incrementality gc and performance
```

---

# 21. P14 — final certification and checkpoint closure

## 21.1 Focused gates first

### AST

```sh
RUSTFLAGS='' cargo test -j 2 -p telos-ast --test integration module_functions:: -- --nocapture
```

### Module interface/linker

```sh
RUSTFLAGS='' cargo test -j 2 -p telos-modules --test interface_extraction -- --nocapture
```

Add exact linker/import tests as needed.

### Semantic

```sh
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --test semantic module_function -- --nocapture
```

Also run exact route/incremental tests added by P3/P13.

### Compiler/core

Run focused module-function test names individually first:

```text
same-module call
Getter
module identity
generic exact call
selective import
qualified call
holder
projection
dynamic dispatch
callable-valued Getter negative
```

### Artifact

Run:

```text
module_world_v7
package artifact section schema
source-denied module-function dependency
```

### LSP

Run import completion/navigation tests.

## 21.2 Crate gates

```sh
RUSTFLAGS='' cargo check -j 2 -p telos-modules
RUSTFLAGS='' cargo check -j 2 -p telos-semantic
RUSTFLAGS='' cargo check -j 2 -p telos-core
RUSTFLAGS='' cargo check -j 2 -p telos-lsp
```

Then targeted full crate tests according to repository resource guidance.

## 21.3 Workspace gate

Run the repository's canonical verification command. If no stronger current
instruction exists, use the standard workspace test/verify script with bounded
concurrency.

Classify every remaining failure.

Do not label a failure "baseline" without reproducing it on the actual baseline
revision/worktree required by repository policy.

## 21.4 Universe gate last

Only after all LANG014-focused gates are green, run canonical Universe
certification.

Expected known blocker may remain:

```telos
export intrinsic unsupported() -> Never
```

If it is still deliberately without executable authority:

```text
LANG014 implementation may be complete
Universe full certification remains blocked by explicitly accepted
unsupported intrinsic authority
```

The checkpoint must state this precisely.

Do not weaken completeness to turn this red gate green.

## 21.5 Required durable records

Update:

```text
docs/implementation/LANG014/CHECKPOINT.md
```

Create, following repository conventions:

```text
LANG014.C1.P2-walkthrough.md
LANG014.C1.P2-handoff.md
LANG014.C1.P2-verification-ledger.md
```

If repository conventions prefer a different location/name, follow the current
LANG014 layout.

## Final checkpoint state

Only mark:

```text
status: COMPLETE
completion: IMPLEMENTED
```

when the feature definition of done below is satisfied.

Verification may truthfully distinguish:

```text
FOCUSED_TESTED
WORKSPACE_TESTED
UNIVERSE_BLOCKED_BY_ACCEPTED_UNSUPPORTED_INTRINSIC
```

rather than claiming a false global green state.

---

# 22. Patch-by-patch red/green acceptance matrix

| Patch | Red discriminator before work | Green discriminator after work |
|---|---|---|
| P0 | spec says no receiver/base-name duplicate | active spec says hidden module receiver/exact collision |
| P1 | stale Rust API errors | semantic/core/LSP compile against routes |
| P2 | surface/interface contribution drift | same selector set + deterministic collision |
| P3 | imported/qualified module funcs unresolved or value-forwarded | exact semantic callable/route selected |
| P4 | compiler has no exact module call fact | lowering contains exact resolved invocation |
| P5 | `module` compiler unsupported; module fn gets self ABI | hidden receiver + `module` lowering |
| P6 | detached Method exists but call unreachable | same/imported/qualified calls execute |
| P7 | Module value class is primordial Module/Package | per-module holder is runtime class |
| P8 | module send hits export gateway | ordinary holder dispatch/projections |
| P9 | exact route still dynamic/eager constant | direct static route + lazy constant |
| P10 | all bodyless fn pending | native/intrinsic authority classified exactly |
| P11 | package artifact writes schema 6 | schema 7 source-denied execution |
| P12 | reflection/LSP use old export model | exact selector tooling parity |
| P13 | missing GC/perf/invalidation evidence | structural gates pass |
| P14 | partial checkpoint | truthful closure record |

---

# 23. Detailed test corpus required before closure

## 23.1 Same-module Method

```telos
fn add(_ a: Int, _ b: Int) -> Int {
    a + b
}

let result = add(2, 3)
```

Expected:

```text
result == 5
```

## 23.2 Getter versus zero-argument Method

```telos
fn value -> Int {
    1
}

fn value() -> Int {
    2
}

let a = value
let b = value()
```

Expected:

```text
a == 1
b == 2
selectors distinct
```

## 23.3 Current module identity

```telos
fn owner() -> Module {
    module
}

let same = owner() === __module__
```

Expected true.

## 23.4 Source-self rejection

Inside module function:

```telos
fn bad() -> Object {
    self
}
```

reject.

Likewise `Self` and `super`.

## 23.5 Same-base disjoint behavior

```telos
class Config {}

fn Config=(_ other: OtherConfig) -> Unit {
    ...
}
```

accept.

## 23.6 Exact collision

```telos
class Config {}

fn Config -> Type {
    ...
}
```

reject.

## 23.7 Binding + Method coexistence

```telos
let parse = 1

fn parse(_ source: String) -> Int {
    2
}
```

accept.

## 23.8 Selective exact import

Provider:

```telos
export fn add(_ a: Int, _ b: Int) -> Int {
    a + b
}
```

Consumer:

```telos
from .provider import add(_)
let result = add(2, 3)
```

No eager callable wrapper.

## 23.9 Qualified exact call

```telos
import .provider as provider
let result = provider.add(2, 3)
```

Static exact route.

## 23.10 Getter import only

Provider:

```telos
export let mut value = 1
```

Consumer imports Getter only:

```telos
from .provider import value
let x = value
```

Assignment through unimported Setter must fail.

## 23.11 Setter import only

```telos
from .provider import value=(_)
value = 2
```

Read through unimported Getter must fail.

## 23.12 Alias

```telos
export parse(_) as decode
```

Consumer invokes `decode`.

Assert:

```text
public selector   #decode(_)
canonical target  #parse(_)
canonical CallableId unchanged
```

## 23.13 Re-export

A -> B -> C must retain original provider identity.

## 23.14 Callable-valued Getter

Provider:

```telos
let callback = &handler(_)
export callback
```

Consumer:

```telos
api.callback(1)
```

must not mean Getter-then-call.

Explicit:

```telos
(api.callback)(1)
```

may call returned value.

## 23.15 Generic

```telos
fn identity<T: Type>(_ value: T) -> T {
    value
}
```

Execute at at least two concrete types and verify call environment.

## 23.16 Static constant laziness

Exported but unread constant remains unmaterialized.

## 23.17 Dynamic holder reflection

Inspect module class and exact method selectors.

## 23.18 Artifact-only

Provider source unavailable; imported function works from `.telosc`.

---

# 24. Compiler implementation notes for Luna

## 24.1 Do not resolve names in the compiler

The compiler must consume:

```text
semantic CallableId
semantic ModuleDescriptor
linked route
lowering target
```

It must not independently decide whether `foo` is a module function.

If a compiler branch needs to ask:

```rust
if name == "foo" { ... }
```

the patch is probably at the wrong layer.

## 24.2 Reuse `InvokeResolvedAssociated`

The existing bytecode already provides the required exact call property:

```text
exact target
exact receiver
exact method
no hierarchy search
no dNU
```

Generalize its binding semantics first.

Only introduce a new opcode if an existing portable descriptor cannot carry
required call-environment data without violating another invariant.

## 24.3 Keep detached MethodObjects

Do not remove the detached lane merely because holder installation later gives
the Method a home.

A useful lifecycle is:

```text
compile detached
-> register exact CallableId -> MethodObject
-> install same MethodObject on Module⟨m⟩
```

The detached index remains valuable for exact direct calls and artifact
reconstruction.

## 24.4 Holder is not semantic identity

Do not use synthetic holder `ClassId` as the semantic owner of module function.

Semantic owner remains:

```text
Declaration(module, "<module-behavior>")
```

Runtime holder is materialization.

---

# 25. Module/linker implementation notes for Luna

## 25.1 Public selector and canonical selector are distinct

Alias route needs:

```text
public selector
canonical target module
canonical target selector
```

Do not rewrite target `CallableId.selector` to alias spelling.

## 25.2 Getter helpers are narrow adapters

`getter_route(name)` is acceptable where the language construct is explicitly
Getter-shaped.

It is not a replacement for exact route lookup.

## 25.3 Function imports do not need linked read slots

Preserve:

```rust
SymbolicImportTarget::Function -> None
```

in linked read projection.

If runtime execution seems to require a global value slot, fix exact invocation
lowering instead.

---

# 26. Runtime implementation notes for Luna

## 26.1 Module holder allocation must precede initializer

Never emit source prologue bytecode such as:

```text
create module class
install functions
```

The holder is runtime topology, not user code.

## 26.2 Projection execution must not allocate wrappers

For a binding Getter, the steady-state operation is just:

```text
load target slot
```

A MethodObject may exist as metadata/dispatch entry; each call must not allocate
a ClosureObject.

## 26.3 Public authorization cannot equal holder membership

Internal methods may be holder Methods.

External access still requires public route authorization.

Keep this distinction explicit in method origin/access metadata.

## 26.4 Dynamic sends should become boring

After P8, Module should not require a special send branch before ordinary
dispatch.

That is the architectural success criterion.

---

# 27. Artifact implementation notes for Luna

## 27.1 Preserve stable identities only

Persist:

```text
ModuleId stable form
Selector
CallableId stable form
route target
binding semantics/access
alias/re-export provenance
callable semantic metadata
portable executable products
```

Never persist:

```text
ObjRef
ClassId
MethodObject address
runtime synthetic holder identifier
```

## 27.2 V8 is the current package authority (amended)

The P11 amendment introduces schema 8 because V7 cannot preserve both the
linker's final route targets and selector-aware import/re-export syntax.
Schema 7 remains an unchanged compatibility/provenance layer inside V8.
Materializers must fail closed when an older schema lacks authority required
for the requested operation.

## 27.3 Compatibility readers are allowed

A reader may lift V2-V7 to a modern inspection model if compatibility policy
requires; it must not invent missing linked targets or selector syntax.

A writer must not continue emitting V6 once LANG014 requires selector routes.

---

# 28. Incremental implementation notes for Luna

The desired query graph separates:

```text
route existence/target
callable signature
callable body
public authorization
```

Do not make all of these depend on one whole-module fingerprint.

Recommended dependency examples:

### Internal call

```text
ModuleBehaviorRoute(m, #f(_))
CallableSignature(m::<module-behavior>#f(_))
```

### External call

```text
PublicModuleRoute(m, #f(_))
CallableSignature(provider::<module-behavior>#canonical(_))
```

### Missing external route

```text
PublicModuleRouteCatalog(m)
```

### Function body edit

No public route invalidation if selector/signature unchanged.

---

# 29. Expected file touch set

The exact diff will evolve, but the following is the expected primary touch
set.

## Governance/docs

```text
docs/spec/lang/callables/functions.md
docs/decisions/accepted/<new-amendment>.md
docs/implementation/LANG014/CHECKPOINT.md
docs/implementation-spec/type-system-and-callables/module-functions.md
```

## AST/parser

Probably no core AST redesign.

Possible selective capability grammar/tooling edits only if operator/subscript
selector imports remain incomplete.

## Modules/linker

```text
telos-modules/src/interface.rs
telos-modules/src/linker.rs
telos-modules/src/compiler_artifact.rs
telos-modules/src/fingerprint.rs       # only if contribution/query identity changes
telos-modules/src/lib.rs               # V7 export if needed
```

## Semantic

```text
telos-semantic/src/module_functions.rs
telos-semantic/src/checker/context.rs
telos-semantic/src/checker/expression.rs
telos-semantic/src/checker/body.rs
telos-semantic/src/checker/call.rs     # only if publication seam needs adjustment
telos-semantic/src/checker/analysis.rs # likely no new identity needed
telos-semantic/src/session.rs
telos-semantic/src/resolver.rs
telos-semantic/src/phase_evidence.rs
telos-semantic/src/db/key.rs
telos-semantic/src/db/product.rs
telos-semantic/src/db/query.rs
telos-semantic/src/db/fingerprint.rs
telos-semantic/src/artifact/projection.rs
telos-semantic/src/artifact/roots.rs
telos-semantic/src/artifact/query_import.rs
telos-semantic/src/artifact/static_dependency_import.rs
```

## Core lowering/compiler

```text
telos-core/src/modules/semantic_lowering.rs
telos-core/src/compiler/lib/mod.rs
telos-core/src/compiler/lib/state.rs
telos-core/src/compiler/lib/expr.rs
telos-core/src/compiler/lib/impl_decl.rs
telos-core/src/compiler/lib/error.rs
telos-core/src/diagnostics/compiler.rs
```

## Runtime

```text
telos-core/src/heap/module.rs
telos-core/src/heap/class.rs            # only if helper belongs here
telos-core/src/heap/trace.rs
telos-core/src/method/object.rs
telos-core/src/value/mod.rs
telos-core/src/vm/api.rs
telos-core/src/vm/associated.rs
telos-core/src/vm/send.rs
telos-core/src/vm/dispatch.rs
telos-core/src/modules/materialize.rs
telos-core/src/modules/linkage.rs
telos-core/src/modules/static_constant.rs
```

## Artifact package

```text
telos-core/src/modules/package_artifact.rs
telos-core/src/modules/package_image.rs
telos-core/src/modules/package_executable.rs
telos-core/src/modules/telosc_compiler_wire.rs
telos-compiler-artifact/src/module_world_v7.rs   # only if validation gaps exist
```

## LSP

```text
telos-lsp/src/import_completion.rs
semantic navigation/rename files discovered by route references
```

## Tests

At minimum:

```text
telos-ast/tests/module_functions.rs
telos-modules/tests/interface_extraction.rs
telos-modules/tests/linker.rs
telos-semantic/tests/semantic/integration/advisory_analysis.rs
telos-semantic/tests/semantic/families/invocation.rs
telos-semantic/tests/export_invalidation.rs
telos-core/tests/core/language/compiler/lowering.rs
telos-core/tests/core/modules/linking.rs
telos-core/tests/core/modules/parity.rs
telos-compiler-artifact/tests/module_world_v7_test.rs
package-artifact/source-denied tests
LSP import completion/navigation tests
```

Touch only files required by the live trace. Do not edit all listed files
mechanically.

---

# 30. Anti-requirements

A patch is architecturally invalid if it does any of the following.

## AR-01 — Restores dual export authority

Invalid:

```rust
LinkedModuleInterface {
    routes: ...,
    exports: ...
}
```

as two permanent semantic truths.

## AR-02 — Adds free-function identity

Invalid:

```text
FunctionId
GlobalFunctionTable
```

for module functions.

## AR-03 — Adds a parallel generic engine

Module functions use ordinary callable inference and `CallSpecialization`.

## AR-04 — Treats hidden receiver as source self

Slot 0 does not imply `self`.

## AR-05 — Uses base-name collision

Only exact selector collision is authoritative.

## AR-06 — Uses dNU for statically known module members

Known route lookup is not dynamic failure recovery.

## AR-07 — Reifies every import as callable object

Exact function imports remain capabilities.

## AR-08 — Synthesizes a closure per projection

Use `MethodKind::ModuleProjection`.

## AR-09 — Makes holder source-visible

No source declaration, global binding, or `ClassKey` for `Module⟨m⟩`.

## AR-10 — Makes every holder method externally public

Export authorization remains separate.

## AR-11 — Preserves implicit Getter-to-call forwarding

`module.foo(args)` is Method syntax.

## AR-12 — Eagerly materializes constants on route creation

Authority is not value read.

## AR-13 — Serializes runtime handles

Artifacts store stable semantic identity.

## AR-14 — Marks unsupported intrinsic complete for convenience

The user now requires all three bottom intrinsics. Until P3 provides their
specified executable authority, `unsupported()` remains unresolved; do not
restore the old singleton behavior or mark it complete as an ordinary
module-function intrinsic.

---

# 31. Suggested commit sequence

Keep commits reviewable.

```text
1. docs(lang014): reconcile hidden module receiver and exact selector authority
2. lang014: finish selector route consumer migration
3. lang014: unify module selector contribution authority
4. lang014: consume exact module routes in semantic resolution
5. lang014: project exact module invocation lowering
6. lang014: add hidden module receiver activation mode
7. lang014: execute exact module function calls
8. lang014: materialize per-module behavior classes
9. lang014: cut module dispatch over to behavior holders
10. lang014: lower exact module routes directly and preserve lazy constants
11. lang014: complete native and intrinsic module callable authority
12. lang014: persist module selector routes in package artifacts
13. lang014: align module function reflection and tooling
14. lang014: certify module behavior incrementality gc and performance
15. docs(lang014): close module function implementation checkpoint
```

If a patch is too large, split by layer while preserving the dependency order.

Do not squash evidence-producing fixes into one giant commit before review.

---

# 32. Stop/consult conditions

Luna should continue without clarification for ordinary source movement or
mechanical conflicts. Stop and produce a bounded consultation only if one of
these occurs:

1. current accepted governance explicitly forbids superseding TDR-0099's
   no-runtime-receiver statement;
2. exact selector coexistence conflicts with another accepted declaration
   namespace invariant that cannot be locally amended;
3. the existing exact invocation bytecode cannot carry required generic call
   environment without changing executable artifact ABI in a way that exceeds
   LANG014 scope;
4. synthetic holder creation cannot be separated from nominal class
   registration without changing core object-model invariants;
5. public dynamic access cannot distinguish exported from internal holder
   methods under the current runtime access model;
6. schema 7 is insufficient to preserve canonical alias/function route
   identity;
7. native module functions lack any exact implementation descriptor that can
   be keyed by canonical module callable identity;
8. a required change would force implementation of the intentionally
   unsupported Universe `unsupported()` intrinsic.

A consultation must include:

```text
exact source anchor
observed invariant conflict
minimal reproducer
options
recommended option
scope impact
tests blocked
```

---

# 33. Definition of done

`LANG014.C1` is implementation-complete only when all statements below are
true.

## Language / semantic

- [ ] Top-level module `fn` uses ordinary `BehaviorMember`.
- [ ] Canonical callable identity is `<module-behavior>` + exact `Selector`.
- [ ] Getter, zero-arg Method, Setter, Method, and index shapes remain distinct.
- [ ] Exact selector is collision authority.
- [ ] Same-base disjoint declaration/function routes coexist.
- [ ] Current-module bare Method calls resolve exactly.
- [ ] Current-module bare Getter functions resolve exactly.
- [ ] Exact imported function capabilities resolve.
- [ ] Exact qualified module Methods resolve.
- [ ] Exact qualified Getter/Setter routes resolve.
- [ ] Type qualification preserves declaration provenance.
- [ ] Public alias preserves canonical target identity.
- [ ] `module` has exact current `ModuleId` denotation.
- [ ] `module === __module__`.
- [ ] `self`, `Self`, `super` unavailable in module functions.

## Compiler / execution

- [ ] Module function activation has hidden ModuleObject receiver.
- [ ] Hidden receiver is not source `self`.
- [ ] Nested closures do not inherit class self from module function.
- [ ] `Expr::CurrentModule` compiles.
- [ ] Same-module module function call executes.
- [ ] Selectively imported module function call executes.
- [ ] Qualified exact module function call executes.
- [ ] Generic module function call carries checked runtime specialization.
- [ ] Exact calls allocate no Family/BoundMethod wrappers.

## Runtime object model

- [ ] Every ModuleObject has one synthetic holder.
- [ ] Ordinary holder `<: Module`.
- [ ] Package holder `<: Package`.
- [ ] Holder metaclass obeys parallel inheritance.
- [ ] Holder exists before initializer.
- [ ] `Value::class(module)` returns holder.
- [ ] Authored module functions are Methods on holder.
- [ ] Binding/constant/declaration/module projections are compact Methods.
- [ ] Dynamic module sends use ordinary method dispatch.
- [ ] Legacy export-send gateway no longer participates.
- [ ] Callable-valued Getter forwarding is removed.
- [ ] External dynamic access honors export authorization.

## Static exact routes

- [ ] Exact binding Getter uses direct linked read.
- [ ] Exact Setter uses direct linked write.
- [ ] Exact static constant route remains lazy.
- [ ] Exact declaration Getter can lower directly.
- [ ] Exact child module route can lower directly.
- [ ] Exact authored call bypasses dynamic lookup.

## Implementation provenance

- [ ] Telos body completeness uses body product.
- [ ] Native module function completeness uses registered native authority.
- [ ] Intrinsic module function completeness uses explicit intrinsic authority.
- [ ] Foreign remains fail-closed unless separately implemented.
- [ ] `const native` requires static agreement.
- [ ] P3 implements the reserved bottom intrinsics under its normative
      specification; none are modeled as ordinary module functions.

## Artifacts

- [ ] Production package writer emits module-world schema 8.
- [ ] Reader validates V8 linked-route and selector-syntax authority, and fails
      closed for older schemas when materialization requires absent authority.
- [ ] Module callable semantic rows are exported.
- [ ] Executable authored methods survive source-denied load.
- [ ] Holder/projections are reconstructed, not serialized as raw handles.
- [ ] Aliases retain canonical target identity.
- [ ] Source-denied exact imported call passes.

## Tooling / reflection

- [ ] Module Method reflection uses holder behavior.
- [ ] Selector-aware `respondsTo`/equivalent distinguishes operation shapes.
- [ ] Public export reflection derives from route authority.
- [ ] LSP import completion uses routes.
- [ ] Definition/navigation follows aliases to canonical targets.
- [ ] Rename distinguishes alias from provider declaration.

## Incremental / GC / performance

- [ ] Exact route dependency does not impersonate callable signature for projections.
- [ ] Negative route lookup invalidates when route appears.
- [ ] Body-only edit preserves route identity.
- [ ] Alias/export edits invalidate only relevant public consumers.
- [ ] Module GC traces holder.
- [ ] Projection MethodKind traces all heap edges.
- [ ] Same-module exact call has no wrapper allocation.
- [ ] Static exact Getter has no method lookup.
- [ ] Dynamic projection is ordinary IC dispatch.
- [ ] Export/import authority does not materialize static constants.

## Repository truth

- [ ] No stale live `LinkedExportTarget` consumer.
- [ ] No live `.interface.exports` current-model consumer.
- [ ] No old tuple `SymbolicImportTarget::Binding(...)`.
- [ ] No normal module send calls legacy export interceptor.
- [ ] Active specs match hidden-receiver/exact-selector semantics.
- [ ] Checkpoint accurately records completed and blocked gates.
- [ ] Walkthrough and verification ledger exist.

---

# 34. Final architecture after P14

A finished implementation should be explainable in one sentence:

> A Telos module function is an authored exact-selector Method on the canonical
> module behavior surface, semantically owned by the module's synthetic
> `<module-behavior>` declaration, executed with the canonical ModuleObject as a
> hidden receiver, installed on that module's synthetic runtime behavior class,
> exported/imported through selector-capability routes, and directly callable
> without first-class wrapper allocation when the target module is statically
> known.

The corresponding concrete flow is:

```text
source:
    fn sqrt(_ value: Float) -> Float { ... }

AST:
    FunctionDef {
        behavior: BehaviorMember::Method(...)
    }

semantic contribution:
    #sqrt(_) -> Callable(module::<module-behavior>#sqrt(_))

public route:
    #sqrt(_) -> Function {
        module: defining module,
        selector: #sqrt(_)
    }

semantic call:
    exact CallableId
    exact signature
    exact specialization

lowering:
    ExecutableInvocationTarget::Behavioral
    + optional RuntimeCallEnvironmentRecipe

runtime exact call:
    canonical ModuleObject
    + detached/installed exact MethodObject

dynamic reflection/send:
    ModuleObject.class == Module⟨m⟩
    ordinary inline-cache Method lookup

inside method:
    slot 0 == module
    module === __module__
    self/Self/super unavailable
```

That is the closure target for `LANG014.C1`.
