---
id: LANG014.C1-integrated-closure-revised
category: LANG
program: LANG014
checkpoint: LANG014.C1
kind: implementation-plan
executor: advanced-reasoning implementer
status: PROPOSED
completion: NOT_STARTED
verification: UNVERIFIED
repository: telos-lang/telos
branch: next
prepared_against_revision: 1187cc442af727637f00dcf5dbb26f5f9ee129ec
prepared_at: 2026-11-11
---

# LANG014.C1 — Revised Integrated Closure Implementation Plan

## 0. Executive directive

This plan owns the remaining implementation and verification work needed to truthfully close `LANG014.C1` on branch `next`. It is intentionally **not** a redesign of module functions. The front half of the architecture is already established; the remaining work is a convergence problem across four partially independent correctness domains:

1. **P13 exact incrementality** — exact internal/public route facts exist, but the current acceptance suite does not exercise the production delta-driven workspace path, range/provenance identity remains too broad, bounded retirement is not proven, rollback coverage is incomplete, and artifact dependency closure remains only partially demonstrated.
2. **P3 bottom intrinsics** — the normative contract is ratified, but the implementation is still split between an early semantic scaffold and the old `unsupported` sentinel/runtime behavior. All three forms must become compiler-owned bottom intrinsics with distinct catchable/decline/fatal runtime semantics.
3. **P11 V8 package authority** — the V8 wire/projector/loader architecture is largely in place, but production source-denied package-chain runtime proof remains the decisive acceptance gate.
4. **P14 certification** — must remain last. It is evidence over a completed architecture, not a place to finish implementation.

The plan is grounded against the exact pushed head:

```text
repository: telos-lang/telos
branch: next
HEAD: 1187cc442af727637f00dcf5dbb26f5f9ee129ec
parent: 59e9d73dd6631465531fa9ca4a634d60cf8ab345
```

The `next` branch currently points to commit `1187cc4` (`lang014: add V8 routes and record partial closure`). The delta from its parent is one commit containing the V8 artifact work, P13 exact-route scaffolding/tests, P3 specification/implementation plan, and related documentation. Treat those changes as a **partial committed takeover state**, not as already accepted closure.

---

# 1. Source-reference convention

All source links below are commit-pinned to:

```text
1187cc442af727637f00dcf5dbb26f5f9ee129ec
```

so the plan remains reviewable even after `next` advances.

Use live source when implementing. If a later commit moves symbols mechanically while preserving the architecture, update the local anchors and continue. If the architecture itself has changed, stop and reconcile the contradiction before proceeding.

Canonical source-link prefix:

```text
https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/
```

---

# 2. Non-negotiable architecture

## 2.1 Four distinct authorities must remain distinct

LANG014 now has four different authority layers. The implementation must not collapse them merely because they often describe the same member.

### A. Internal module behavior authority

`ModuleBehaviorSurface` is the canonical internal semantic route surface.

Source:

- [`telos-semantic/src/module_functions.rs#L35-L39`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/module_functions.rs#L35-L39)
- [`telos-semantic/src/module_functions.rs#L69-L73`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/module_functions.rs#L69-L73)

```rust
pub struct ModuleBehaviorRoute {
    pub selector: Selector,
    pub target: ModuleBehaviorTarget,
    pub source_range: SourceRange,
    pub name_range: SourceRange,
}

pub struct ModuleBehaviorSurface {
    module: ModuleId,
    by_selector: BTreeMap<Selector, ModuleBehaviorRoute>,
    by_base: BTreeMap<SelectorBase, Box<[Selector]>>,
}
```

This answers:

> What exact behavior does this module itself define?

It is **not** the public export surface.

### B. Public authorization authority

`LinkedModuleInterface.routes` is the final source/linker public authorization surface.

Source:

- [`telos-modules/src/interface.rs#L94-L98`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-modules/src/interface.rs#L94-L98)
- [`telos-modules/src/interface.rs#L407-L420`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-modules/src/interface.rs#L407-L420)
- [`telos-modules/src/interface.rs#L549-L558`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-modules/src/interface.rs#L549-L558)

The source classifier is already selector-aware:

```rust
pub fn module_source_contributions(program: &Program)
    -> ModuleSourceContributionCollection
```

The linked interface must remain the answer to:

> What exact selector is publicly authorized, and to what canonical linked target?

Do not reconstruct or resurrect a name-keyed `exports` authority.

### C. Callable semantic authority

Module functions are ordinary behavior callables, using the existing callable pipeline and synthetic module behavior owner. They are not a separate free-function system.

Relevant lowering:

- [`telos-core/src/modules/semantic_lowering.rs#L750-L754`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/semantic_lowering.rs#L750-L754)
- [`telos-core/src/modules/semantic_lowering.rs#L765-L769`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/semantic_lowering.rs#L765-L769)
- [`telos-core/src/compiler/lib/expr.rs#L44-L70`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/compiler/lib/expr.rs#L44-L70)

```rust
ModuleFunction {
    module: ModuleId,
    selector: Selector,
}

pub struct ResolvedInvocationSpec {
    pub target: ExecutableInvocationTarget,
    pub arity: u8,
    pub call_environment_recipe: Option<Arc<RuntimeCallEnvironmentRecipe>>,
}
```

and:

```rust
Bytecode::InvokeResolvedAssociated {
    target: target_idx,
    arity: spec.arity,
}
```

Do not create:

```text
FunctionId
CallFunction
free-function ABI
module-function-only specialization machinery
```

### D. Artifact/runtime materialization authority

`ModuleWorldV8` owns the **portable final linked route authority** required for source-free reconstruction.

Source:

- [`telos-compiler-artifact/src/module_world_v8.rs#L1-L16`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/module_world_v8.rs#L1-L16)
- [`telos-compiler-artifact/src/module_world_v8.rs#L18-L99`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/module_world_v8.rs#L18-L99)

```rust
pub const MODULE_WORLD_SCHEMA_V8: u32 = 8;

pub struct ModuleWorldV8 {
    pub module_world: ModuleWorldV7,
    pub linked_routes: Vec<LinkedModuleRouteV1>,
    pub selector_imports: Vec<ImportSelectorItemV1>,
}
```

The architecture is deliberately split:

```text
V7:
    authored/unlinked provenance

V8 sidecars:
    final linked target
    selector-aware import/re-export syntax
```

Do not collapse V7 provenance into V8 targets, and do not reconstruct V8 targets from source during loading.

---

# 3. Core architectural invariants

The implementer must preserve the following invariants throughout the work.

| ID | Invariant |
|---|---|
| `INV-MF-01` | Internal module behavior is selector-exact and owned by `ModuleBehaviorSurface`. |
| `INV-MF-02` | Public authorization is selector-exact and owned by `LinkedModuleInterface.routes`. |
| `INV-MF-03` | Export changes do not redefine internal behavior identity. |
| `INV-MF-04` | Module-function signatures/bodies remain ordinary callable products. |
| `INV-MF-05` | Module functions use the synthetic `<module-behavior>` owner; there is no parallel function identity family. |
| `INV-MF-06` | Static exact calls consume semantic resolution rather than compiler-side re-resolution. |
| `INV-MF-07` | Runtime module-function receiver is the canonical module object. |
| `INV-MF-08` | Artifact loaders never guess a selector, target, access kind, or pattern expansion. |
| `INV-MF-09` | Source ranges/provenance are preserved where diagnostics/artifacts need them but are not semantic route identity unless a consumer demonstrably depends on them. |
| `INV-MF-10` | Negative exact lookups are first-class query facts, not broad module invalidations. |
| `INV-BI-01` | `unimplemented()`, `unsupported()`, and `unreachable()` are compiler-owned reserved call forms, not module functions. |
| `INV-BI-02` | All three have type `Never`, no normal continuation, and no `CallableId`. |
| `INV-BI-03` | Bilateral candidate decline is private control state, never a Telos `Value`. |
| `INV-BI-04` | `unimplemented()` always raises a catchable structured error. |
| `INV-BI-05` | `unsupported()` raises `Unsupported::Member` ordinarily and declines only within an active bilateral probe. |
| `INV-BI-06` | `unreachable()` is a fatal drive-level VM outcome, not `PhError`, not a guest transfer, and not catchable. |
| `INV-BI-07` | Probe identity is dynamic and fiber-local; closures never capture a `ControlId`. |
| `INV-BI-08` | Source and native candidate refusal use one private decline channel. |
| `INV-BI-09` | Portable executable artifacts encode semantics, never a live probe/decline/sentinel identity. |
| `INV-P13-01` | Production correctness is proven through the delta-driven workspace path, not only through `SemanticWorkspaceSession::update`. |
| `INV-P13-02` | Query retirement is bounded and transactional. Failed publication cannot leave partially retired current state. |
| `INV-P13-03` | Required portable semantic roots must never acquire an unpersistable route-query dependency accidentally. |

---

# 4. Critical audit findings that change execution

## 4.1 The existing P13 f1–f6 suite does not exercise production delta semantics

The current test helper builds `SemanticWorkspaceInput` directly:

- [`telos-semantic/tests/semantic/incremental/module_functions.rs#L128-L175`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L128-L175)

and revisions call:

```rust
session.update(v1)
```

for example:

- [`.../module_functions.rs#L349-L357`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L349-L357)

But the implementation explicitly defines:

- [`telos-semantic/src/session.rs#L1711-L1715`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1711-L1715)

```rust
pub fn update(&mut self, input: SemanticWorkspaceInput)
    -> Result<SemanticWorkspaceUpdate, SemanticUpdateFailure>
{
    self.update_with_delta(input, None)
}
```

and later branches on:

- [`telos-semantic/src/session.rs#L1826-L1834`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1826-L1834)

```rust
let delta_driven = module_delta.is_some();
```

The production linked-workspace path builds an actual `SemanticModuleDelta` and passes `Some(delta)`:

- [`telos-semantic/src/session.rs#L1647-L1677`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1647-L1677)

This is not merely a test-harness quality issue. It is a **correctness-boundary gap**. The delta-driven path controls structural-shard reuse, removal behavior, and exact changed-module worklists. Therefore:

> P13 cannot close until an equivalent mutation matrix runs through the production module-session APIs.

Keep f1–f6. They remain useful DB-transition tests. Add a second production-path acceptance layer rather than replacing them.

---

## 4.2 Range/provenance currently leaks into exact route invalidation

The exact public route fact correctly excludes source ranges:

- [`telos-semantic/src/db/product.rs#L218-L231`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/product.rs#L218-L231)

```rust
pub enum PublicExportFact {
    Absent,
    Present(LinkedModuleRouteTarget),
}
```

However session invalidation currently does:

- [`telos-semantic/src/session.rs#L1880-L1900`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1880-L1900)

```rust
if old_target != new_target {
    exact_route_roots.insert(...);
} else if old.routes.get(&selector) != new.routes.get(&selector) {
    provenance_roots.insert(...);
}
```

`LinkedModuleRoute` equality includes provenance/range state. Thus a span-only move can invalidate a route even when public semantic authorization is unchanged.

Internal route fingerprints have the same problem at a different layer. `ModuleBehaviorRoute` carries source ranges, and:

- [`telos-semantic/src/db/fingerprint.rs#L3926-L3939`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/fingerprint.rs#L3926-L3939)

uses an `include_ranges` switch, with route input fingerprints including ranges while semantic/product fingerprints omit them.

Architectural requirement:

```text
semantic identity != provenance freshness
```

Keep current ranges in linked interfaces, diagnostics, source maps and V8 rows. Stop treating pure source movement as semantic route mutation.

---

## 4.3 P13 artifact persistence is intentionally incomplete and must remain fail-closed

The current policy explicitly marks:

```text
PublicExport
ModuleBehaviorCatalog
ModuleBehaviorRoute
```

as unsupported canonical persistence:

- [`telos-semantic/src/artifact/query_policy.rs#L220-L248`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/artifact/query_policy.rs#L220-L248)
- [`telos-semantic/src/artifact/query_policy.rs#L279-L287`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/artifact/query_policy.rs#L279-L287)

and the artifact manifest marks the corresponding rows unsupported/intentionally omitted:

- [`telos-semantic/src/artifact/manifest.rs#L707-L714`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/artifact/manifest.rs#L707-L714)

The exporter enforces dependency closure:

- [`telos-semantic/src/artifact/export.rs#L6338-L6363`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/artifact/export.rs#L6338-L6363)

including current fingerprints, representable portable ownership, and reusable-policy admissibility.

Do **not** simply flip exact route queries to reusable. First prove whether any required portable root actually depends on them. The intended design is that body-level analysis may observe route queries while required declaration/signature roots remain independent.

---

## 4.4 P3 semantic recognition exists only for `unsupported()`

The closed registry already exists:

- [`telos-semantic/src/bottom_intrinsic.rs#L4-L22`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/bottom_intrinsic.rs#L4-L22)

```rust
pub enum BottomIntrinsic {
    Unimplemented,
    Unsupported,
    Unreachable,
}
```

and the typed expression carrier already exists:

- [`telos-semantic/src/checker/typed_expr.rs#L24-L32`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/checker/typed_expr.rs#L24-L32)

But the current checker hardcodes only `Unsupported`:

- [`telos-semantic/src/checker/expression.rs#L5462-L5484`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/checker/expression.rs#L5462-L5484)

and variable-position rejection likewise only checks:

- [`telos-semantic/src/checker/expression.rs#L393-L405`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/checker/expression.rs#L393-L405)

```rust
if value == "unsupported" { ... }
```

So P3 T1 is genuinely partial.

---

## 4.5 Compiler lowering explicitly refuses bottom intrinsics

The compiler sees semantic bottom-intrinsic metadata but currently stops:

- [`telos-core/src/compiler/lib/expr.rs#L799-L807`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/compiler/lib/expr.rs#L799-L807)

```rust
if self.lowering()
    .and_then(|lowering| lowering.bottom_intrinsics.get(&call.range))
    .is_some()
{
    return Err(CompilerError::Message(
        "bottom intrinsic executable lowering is not yet available".into()
    ));
}
```

This is a clean implementation seam. Preserve it conceptually: the compiler should consume the semantic intrinsic kind, not reparse or re-resolve the spelling.

---

## 4.6 The old unsupported sentinel architecture is still live end-to-end

VM root:

- [`telos-core/src/vm/mod.rs#L181-L191`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/mod.rs#L181-L191)

Bootstrap lookup:

- [`telos-core/src/vm/bootstrap.rs#L380-L394`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/bootstrap.rs#L380-L394)

GC root:

- [`telos-core/src/vm/gc.rs#L181-L188`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/gc.rs#L181-L188)

Native candidate return:

- [`telos-core/src/primitive/int.rs#L49-L57`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/primitive/int.rs#L49-L57)
- [`telos-core/src/primitive/number.rs#L386-L394`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/primitive/number.rs#L386-L394)

Bytecode comparison:

- [`telos-core/src/vm/dispatch.rs#L3829-L3839`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/dispatch.rs#L3829-L3839)

```rust
Bytecode::JumpIfUnsupported(offset) => {
    let value = self.pop()?;
    let unsupported = self.require_semantic_roots()?.unsupported;
    if value.same_as(&unsupported) {
        ...
    }
}
```

The P3 implementation is therefore a true representation migration, not a small semantic patch.

---

## 4.7 Private decline scaffolding exists and should be reused if it remains private

`Transfer` already contains:

- [`telos-core/src/vm/control.rs#L42-L54`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/control.rs#L42-L54)

```rust
OperatorDecline { target: ControlId }
```

with:

- [`telos-core/src/vm/control.rs#L19-L23`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/control.rs#L19-L23)
- [`telos-core/src/vm/control.rs#L214-L218`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/control.rs#L214-L218)

The VM already deliberately refuses to let an unmatched decline escape:

- [`telos-core/src/vm/dispatch.rs#L1095-L1103`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/dispatch.rs#L1095-L1103)

This is useful infrastructure. Do not remove `OperatorDecline` merely because it shares the `Transfer` enum. First trace whether the enum itself is strictly internal. If it is, this representation is compatible with the normative requirement that decline remain private and non-value.

---

## 4.8 `unreachable()` requires a new drive-level error boundary

Current core error APIs still center on:

- [`telos-core/src/error.rs#L7-L15`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/error.rs#L7-L15)
- [`telos-core/src/error.rs#L31-L35`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/error.rs#L31-L35)

```rust
pub type PhResult<T> = Result<T, PhError>;
```

The normative spec requires:

- [`docs/spec/lang/intrinsics/README.md#L114-L122`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/docs/specs/bottom-intrinsics.md#L114-L122)

```text
VmDriveError::Guest(PhError)
VmDriveError::Fatal(FatalVmFault)
```

A fatal `unreachable()` outcome cannot be faithfully represented as `PhError` without becoming guest-like/catchable somewhere in the stack. The public guest-drive boundary must therefore become sum-typed.

---

## 4.9 Portable bytecode ABI V4 is required because an existing opcode changes meaning

Current executable compatibility only defines V2/V3 portable bytecode ABI constants:

- [`telos-compiler-artifact/src/executable/mod.rs#L20-L28`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/executable/mod.rs#L20-L28)
- [`telos-compiler-artifact/src/executable/compatibility.rs#L1-L8`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/executable/compatibility.rs#L1-L8)

Portable instruction tags already encode:

- [`telos-compiler-artifact/src/executable/instruction.rs#L452-L458`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/executable/instruction.rs#L452-L458)

```text
JumpIfUnsupported
RaiseUnsupported
```

The core bytecode comment currently defines `JumpIfUnsupported` as a stack `Value` comparison:

- [`telos-core/src/bytecode.rs#L680-L701`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/bytecode.rs#L680-L701)

Changing that same instruction to inspect private probe outcome is a semantic ABI break even if the numeric tag stays constant. Therefore V4 is not optional.

Do not automatically bump the executable *schema* unless representation layout also changes. The required bump is the portable bytecode ABI; schema versioning should follow actual wire-layout requirements.

---

# 5. Bounded baseline blocker lane

Before the runtime gates can become meaningful, remove canonical Universe blockers that prevent tests from reaching LANG014 assertions.

## U1 — duplicate `Message`

Current source contains both:

- [`packages/universe/src/message.telos#L7-L20`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/message.telos#L7-L20)

```telos
native class Message is Object { ... }
```

and:

- [`packages/universe/src/message.telos#L25-L35`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/message.telos#L25-L35)

```telos
intrinsic data Message<A: CompletePack<Type>, R> internal(...)
```

### Required approach

Trace the current typed-dispatch/reified-message specification and runtime consumers. Select one canonical source identity or a deliberate renamed separation if the specification actually defines two distinct concepts.

Do **not** rename one declaration merely to silence duplicate indexing.

This fix belongs to a minimal baseline/Universe commit, not to P13 or P3 architecture.

## U2 — reserved `trait` component name

Current:

- [`packages/universe/src/type/descriptor.telos#L7-L15`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/type/descriptor.telos#L7-L15)

```telos
Existential(_ trait: TypeConstructor, ...)
```

Prefer a local field rename such as `traitType` / repository-conventional equivalent.

Do not weaken parser keyword rules just for this declaration unless the language specification independently requires contextual-keyword behavior.

## U3 — any remaining canonical kind/bootstrap blocker

If another blocker remains:

1. reproduce against the current `next`;
2. reproduce against the appropriate predecessor;
3. classify as current regression vs inherited baseline;
4. fix only the bounded issue needed to unblock LANG014 evidence.

Do not let this lane become a general Universe cleanup.

---

# 6. P13 implementation sequence — exact route incrementality

## P13.1 Compile existing f1–f6 unchanged first

Current tests:

- f1 starts at [`module_functions.rs#L179`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L179)
- f4 starts at [`#L632`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L632)
- f6 starts at [`#L906`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L906)

Run:

```sh
RUSTFLAGS='' cargo test -j 2 \
  -p telos-semantic \
  --test semantic incremental::module_functions \
  -- --nocapture
```

Use `-- --list` first if the filter registration is uncertain.

Do not weaken or rewrite the suite before establishing what actually compiles/fails.

### Important harness caveat

The collision helper intentionally filters colliding function statements out of the AST used by `InterfaceBuilder` while retaining full source for semantic collision analysis:

- [`module_functions.rs#L124-L132`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L124-L132)

This is acceptable as a semantic-DB fixture, but it is not production interface-admission proof. Add a production-path collision regression later.

---

## P13.2 Add the production-delta acceptance matrix

Use the real module-session mutation path, not `SemanticWorkspaceInput` reconstruction.

The implementation already exposes production entry points including:

- [`telos-semantic/src/session.rs#L1522-L1530`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1522-L1530)
- [`telos-semantic/src/session.rs#L1543-L1561`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1543-L1561)
- [`telos-semantic/src/session.rs#L1647-L1677`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/session.rs#L1647-L1677)

The new suite must drive source mutations through whichever existing public test-facing API most directly exercises `WorkspaceModuleSession` and produces `WorkspaceModuleUpdate`/`SemanticModuleDelta`.

Required matrix:

| Change | Exact expected invalidation |
|---|---|
| module-function body only | `CallableBody` only; route/public facts reusable |
| signature only | exact callable signature/body dependents; route identity reusable unless selector changes |
| previously absent internal route becomes present | only observers of `(module, selector)` wake |
| previously absent public route becomes present | only `PublicExport(module, selector)` observers wake |
| public export removed but internal function retained | external consumers wake; internal consumers reuse |
| unrelated export added/removed | exact unrelated consumers reuse |
| selector rename | old exact route becomes absent/retired; new exact route becomes present |
| alias retarget | exact alias/public consumer wakes; internal provider route unaffected |
| collision introduced | exact collided route becomes unavailable according to semantic rules |
| collision removed | exact route republishes |
| module removed | all provider-owned current route/callable facts retire |
| module re-added | new current products publish and agree with cold analysis |

For every case assert both:

```text
query recomputation/reuse
```

and:

```text
consumer callable-analysis identity/reuse
```

where meaningful.

The suite should expose the difference between a merely correct final snapshot and a correctly bounded dependency graph.

---

## P13.3 Refactor route identity away from source ranges

### Public route delta

Current session code compares targets first, then full routes. Replace this with an explicit semantic/provenance split.

Recommended local design:

```rust
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
struct PublicRouteSemanticIdentity<'a> {
    target: &'a LinkedModuleRouteTarget,
}
```

or a helper equivalent.

The semantic invalidation rule is:

```text
old target != new target
    => invalidate exact PublicExport

same target, different source range
    => refresh provenance-bearing source structures only
       do not invalidate semantic PublicExport
```

Do not remove `range` from `LinkedModuleRoute`.

### Internal behavior fingerprints

Current route product model:

- [`telos-semantic/src/db/product.rs#L235-L248`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/product.rs#L235-L248)

already supports exact positive/negative facts.

Change route/catalog input fingerprinting so a pure range move does not make the route query stale **unless a proven semantic consumer uses that range as query input**.

Keep source ranges available through the surface/source structures for diagnostics.

### Required regression

Make a revision that changes only leading whitespace/comment/source position around a module function/export while leaving selector/target unchanged.

Assert:

```text
ModuleBehaviorRoute exact fact reused
ModuleBehaviorCatalog reused
PublicExport reused
current linked/source ranges updated
```

This test is essential because it proves semantic identity and source provenance are independently modeled.

---

## P13.4 Audit all exact dependency capture

`SemanticDependency` → `QueryKey` replay is centralized at:

- [`telos-semantic/src/db/query.rs#L167-L199`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/query.rs#L167-L199)

and callable-body edges are rebuilt at:

- [`telos-semantic/src/db/query.rs#L201-L220`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/query.rs#L201-L220)

The exact route query itself is at:

- [`telos-semantic/src/db/query.rs#L4261-L4269`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/db/query.rs#L4261-L4269)

Audit every checker observation site for:

```text
module-qualified Method
Getter
Setter
missing Method
missing Getter
missing Setter
module-function unqualified/implicit lookup where applicable
selective import
alias/re-export consumer
family/catalog enumeration
synthetic <main> body
generated/advisory callable bodies that can observe routes
attribute argument/body analysis
```

Rule:

```text
exact selector question
    => exact route/public dependency

enumeration/family question
    => catalog dependency
```

Never add a catalog dependency "just in case." That defeats exact invalidation.

---

## P13.5 Prove retirement after the last observer disappears

Current f4 re-observes the removed selector and therefore cannot prove bounded retirement.

Add a separate churn scenario:

```text
R1:
  provider.foo exists
  consumer_a observes foo
  consumer_b observes missing

R2:
  consumer_a no longer observes foo
  consumer_b still observes missing

R3:
  provider.foo removed
```

At R3 assert:

```text
foo route/public product no longer retained as an active observed product
missing negative lookup remains current
unrelated provider route remains current
consumer_b does not recompute because foo disappeared
```

Audit both:

```text
published callable-analysis dependency edges
direct DB reverse dependents
```

A route can be observed by more than ordinary callable bodies. Retirement must be based on actual DB ownership/dependencies, not a hardcoded `CallableBody` assumption.

---

## P13.6 Repeated module removal/re-addition must be bounded

Extend f6 or add a dedicated bounded-churn test:

```text
add provider
remove provider
add provider
remove provider
...
```

After each removal assert:

```text
provider ModuleBehaviorRoute keys are non-current/retired
provider PublicExport keys are non-current/retired
provider-owned callable products do not remain accidentally current
LKG state, if retained internally, cannot satisfy currentness checks
reverse dependency/index counts remain bounded
```

After re-add:

```text
current products republish
new consumer result == cold analysis
```

Prefer owner-scoped counts over total global DB size so the test remains robust as unrelated query families evolve.

---

## P13.7 Strengthen cold-vs-incremental equivalence

Current helper begins at:

- [`module_functions.rs#L68-L84`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/tests/semantic/incremental/module_functions.rs#L68-L84)

and compares diagnostics/tables/signatures/analyses.

Extend it with **selected observable query facts**, not raw DB equality:

```text
ModuleBehaviorRoute(module, selector)
ModuleBehaviorCatalog(module)
PublicExport(module, selector)
selected negative route facts
current/non-current status of retired keys
```

Then add explicit edge assertions separately.

Do not require byte-identical caches between cold and incremental sessions; cache topology may legitimately differ.

---

## P13.8 Transactional rollback

Use existing semantic publication failpoints to force an update failure after invalidation/retirement has begun.

Minimum scenario:

```text
R1 publishes
R2 removes or retargets exact route
fail after retirement/invalidation but before commit
```

Then assert the externally observable semantic state is still R1:

```text
exact route facts
callable analyses
dependency graph
currentness
snapshot
```

Disable failpoint and retry R2:

```text
R2 publishes successfully
R2 incremental == R2 cold
```

Prefer the production delta-driven API so `pending_semantic_delta` recovery is also exercised.

---

## P13.9 Artifact closure proof

The exporter rejects reusable roots whose dependencies are not portable/reusable:

- [`telos-semantic/src/artifact/export.rs#L6338-L6363`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-semantic/src/artifact/export.rs#L6338-L6363)

Prove the desired architecture:

```text
required root:
    DeclarationShell / DeclarationSurface / CallableSignature
does not depend on:
    ModuleBehaviorRoute / ModuleBehaviorCatalog / PublicExport
merely because the callable body uses a module route
```

Body-level route dependencies may remain session-only/open-world.

If a required reusable root actually has such a dependency, do not paper over the failure by marking route queries portable. Escalate with:

```text
root key
dependency key
edge origin
why the edge is semantically unavoidable
```

Only then design a stable portable representation.

---

# 7. P13 acceptance gates

## G-P13-1 — exact product unit mechanics

Pass focused tests for:

```text
present ModuleBehaviorRoute
absent ModuleBehaviorRoute
catalog
PublicExport
range-insensitive semantic fingerprint behavior
```

This gate does not close P13.

## G-P13-2 — compatibility-path f1–f6

Existing direct-input matrix passes, including new span/churn additions.

## G-P13-3 — production delta path

The real module mutation/update matrix passes and proves exact recomputation/reuse.

This is the decisive P13 gate.

## G-P13-4 — bounded retirement + rollback

Repeated removal/re-addition remains bounded, and failed publication restores the pre-update semantic state.

## G-P13-5 — artifact dependency closure

Required portable roots export without needing unsupported route-query persistence.

Only then set P13 to:

```yaml
completion: IMPLEMENTED
verification: FOCUSED_TESTED
```

---

# 8. P3 implementation sequence — bottom intrinsics

The normative contract is:

- [`docs/spec/lang/intrinsics/README.md#L12-L26`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/docs/specs/bottom-intrinsics.md#L12-L26)
- [`docs/spec/lang/intrinsics/README.md#L30-L38`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/docs/specs/bottom-intrinsics.md#L30-L38)
- [`docs/spec/lang/intrinsics/README.md#L148-L160`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/docs/specs/bottom-intrinsics.md#L148-L160)

The three forms must remain distinct along **three independent context axes**:

```text
lexical member context
    holder + selector + receiver metadata

dynamic candidate-probe context
    current fiber's active bilateral attempt

VM drive state
    normal / fatal-terminal
```

This separation is the key architectural requirement.

`unimplemented()` uses lexical context only.

`unsupported()` uses lexical context plus dynamic probe state.

`unreachable()` ignores guest error/probe semantics and transitions the VM drive to fatal-terminal state.

Do not encode all three through one generic exception mechanism.

---

## P3.1 Complete closed semantic recognition

Refactor `synthesize_unqualified_call` to classify every registry entry before ordinary lookup.

Target shape:

```rust
if let Some(intrinsic) = BottomIntrinsic::from_name(&call.name) {
    return synthesize_bottom_intrinsic(ctx, intrinsic, call, expected);
}
```

The helper should own:

```text
zero-argument shape
trailing-closure rejection
Never result
non-continuation publication
bottom_intrinsic kind
no CallableId
lexical member-context requirement where applicable
```

Replace special-case `value == "unsupported"` with registry-based reserved-name handling.

Negative tests:

```telos
let f = unsupported
let f = unimplemented
let f = unreachable

let unsupported = ...
fn unsupported() ...
import ... as unsupported
```

must fail under the exact language rules.

Positive non-intrinsic tests:

```telos
receiver.unsupported()
receiver.unimplemented()
Type::unsupported
```

must remain ordinary dispatch/associated lookup.

---

## P3.2 Preserve latent closure semantics

A closure containing a bottom form is not itself bottom until invoked.

Test:

```telos
fn make() -> Closure {
    { unsupported() }
}
```

Closure creation must continue normally.

When invoked:

- inside an active bilateral probe: `unsupported()` declines that probe;
- after escape with no active probe: raises `Unsupported::Member`;
- on another fiber: cannot target the origin fiber's probe.

The closure retains lexical member metadata needed for error construction, not a dynamic probe ID.

---

## P3.3 Static evaluation must stop as static-evaluation failure

If const/static evaluation reaches any bottom intrinsic:

```text
fail static evaluation
```

Do not execute runtime semantics.

In particular:

```text
unsupported() during static eval != candidate decline
unreachable() during static eval != fatal VM terminalization of compiler host
```

Untaken branches remain unevaluated normally.

---

## P3.4 Canonicalize Universe error identities

Current structured `Unsupported` already exists:

- [`packages/universe/src/unsupported.telos#L5-L34`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/unsupported.telos#L5-L34)

but it incorrectly begins with:

```telos
export intrinsic unsupported() -> Never
```

Remove that declaration.

Current legacy singleton sources remain:

- [`packages/universe/src/diagnostic/unsupported.telos#L8-L16`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/diagnostic/unsupported.telos#L8-L16)
- [`packages/universe/src/diagnostic/unimplemented.telos#L8-L16`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/diagnostic/unimplemented.telos#L8-L16)
- [`packages/universe/src/diagnostic/.telos#L13-L18`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/packages/universe/src/diagnostic/.telos#L13-L18)

Replace the singleton architecture with canonical structured error data:

```telos
Unsupported::Member(
    receiver: TypeDescriptor,
    selector: Selector,
)

Unsupported::Operands(
    operator: Selector,
    left: TypeDescriptor,
    right: TypeDescriptor,
)
```

and:

```telos
Unimplemented(
    holder: TypeDescriptor,
    selector: Selector,
)
```

There must be one canonical language-visible identity for each error concept.

---

## P3.5 Do not broaden ordinary `intrinsic fn` completeness

Reserved bottom forms are compiler-owned because the registry explicitly grants them semantics. This must not turn into:

```text
intrinsic modifier => executable
```

Add a regression showing an unrelated bodyless `intrinsic fn` remains incomplete without exact implementation authority.

This preserves P2's existing module-function completeness model.

---

## P3.6 Finish fiber-local candidate probes

Reuse `ControlId` / `ControlStack` if their scope remains private.

Each candidate **orientation attempt** needs a dynamic probe record, independent of how the candidate was selected:

```text
runtime lookup
statically proven exact call
generic-specialized call
native call
direct orientation
reflected orientation
```

Optimization may eliminate lookup; it may not eliminate probe semantics.

### Decline sources

The following decline:

```text
missing candidate
failed operand/admission check
source unsupported() under active probe
native candidate refusal
```

The following do not decline:

```text
access violation
ordinary raised guest error
unimplemented()
unreachable()
explicit receiver send
```

### Selected-arm rule

If ordinary route selection chose one candidate arm and that arm declines, abandon the orientation. Do not retry a less-specific arm from the same orientation.

### Ensure/catch rule

`OperatorDecline` passes through catch handlers without matching them.

`ensure` cleanup still runs.

If cleanup raises a real guest error, that error supersedes the pending decline.

Only the matching probe consumes the decline.

---

## P3.7 Replace native sentinel returns

Audit all `require_semantic_roots()?.unsupported` returns, especially numeric primitives.

Change the native invocation contract so a candidate may report private refusal without creating a guest `Value`.

Do not introduce a second public error enum for native refusal. The native boundary should translate refusal into the same active probe decline path used by source `unsupported()`.

After all native users migrate, remove:

```text
SemanticRoots.unsupported
bootstrap lookup of diagnostic.unsupported
GC tracing of unsupported root
sentinel equality tests
```

The only remaining semantic roots should be genuinely language-value roots.

---

## P3.8 Construct structured catchable errors in runtime

### Ordinary `unsupported()`

No active probe:

```text
raise Unsupported::Member(
    descriptor(lexical receiver),
    lexical exact selector
)
```

For a module function, the lexical receiver is the canonical module object.

### `unimplemented()`

Always:

```text
raise Unimplemented(
    descriptor(exact declaring holder),
    exact selector
)
```

Even if invoked as an operator candidate.

### Exhausted bilateral operation

After all eligible orientations are absent/declined:

```text
raise Unsupported::Operands(
    canonical direct operator selector,
    descriptor(original left),
    descriptor(original right)
)
```

The current host-side `UnsupportedOperationContext`:

- [`telos-core/src/error.rs#L192-L213`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/error.rs#L192-L213)
- [`telos-core/src/error.rs#L280-L288`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/error.rs#L280-L288)

must no longer be the language-level final representation once Universe-owned structured errors are available. It may remain only as an internal bootstrap/diagnostic adapter if strictly necessary and non-observable.

---

## P3.9 Introduce fatal drive outcome for `unreachable()`

Recommended public shape:

```rust
pub enum VmDriveError {
    Guest(PhError),
    Fatal(FatalVmFault),
}
```

`FatalVmFault` should carry enough stable diagnostic context:

```text
fault kind
intrinsic source range
executing callable/member identity if available
stack/frame context if available
```

Do not route fatal state through `Transfer::Raise`.

### Propagation audit

Trace every guest-drive boundary:

```text
VM::run
VM::run_until
nested drive
native re-entry
scheduler/fiber driver
reactor/event-loop driver
CLI/top-level runner
test execution helpers
```

If any boundary currently returns `PhResult<T>` but can re-enter guest execution, migrate it or introduce a fatal-aware internal result.

A helper may remain `PhResult<T>` only if it cannot encounter a fatal guest-drive outcome.

### Terminalization

Once fatal reaches the root driver:

```text
stop scheduler
stop reactor
do not resume another fiber
mark VM terminal
return Fatal to host
```

A later `run`/`run_until` must immediately fail without advancing guest work.

---

## P3.10 Lower from semantic intrinsic kind

Use the existing semantic-lowering side table/carrier that caused the current compile-time rejection.

Do not inspect source names again in the compiler.

Add explicit executable semantics for:

```text
Unimplemented
Unsupported
Unreachable
```

The exact instruction design can be compact, but the semantics must remain closed and versioned.

---

## P3.11 Reinterpret bilateral bytecodes under ABI V4

Current core bytecodes:

- [`telos-core/src/bytecode.rs#L667-L701`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/bytecode.rs#L667-L701)

Current VM handlers:

- [`telos-core/src/vm/dispatch.rs#L3133-L3141`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/dispatch.rs#L3133-L3141)
- [`telos-core/src/vm/dispatch.rs#L3198-L3208`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/dispatch.rs#L3198-L3208)
- [`telos-core/src/vm/dispatch.rs#L3829-L3839`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/vm/dispatch.rs#L3829-L3839)

Required V4 semantics:

### `JumpIfUnsupported`

No stack sentinel.

It branches because the immediately preceding candidate invocation completed with private decline state.

Successful value stack shape must remain exactly as expected by the surrounding bilateral lowering.

### `RaiseUnsupported`

Construct and raise `Unsupported::Operands` through normal guest error machinery.

Do not emit a host-only `RuntimeError::UnsupportedOperation` as the language-visible result.

---

## P3.12 Portable executable ABI V4

Add:

```rust
pub const PORTABLE_BYTECODE_ABI_V4: u32 = 4;
```

Update current executable compatibility emission/validation.

Rule:

```text
V4 executable:
    accepted under new semantics

V2/V3 executable:
    may remain decodable/inspectable if compatibility promises it
    must not execute using old sentinel semantics
```

Fail closed at executable admission.

Do not serialize:

```text
ControlId
active probe
pending decline
unsupported sentinel
fake decline constant
source reconstruction recipe
```

If executable wire layout itself does not change, do not mechanically bump `EXECUTABLE_SCHEMA_V3`. The semantic ABI bump is sufficient when the tag/layout is unchanged but interpretation differs.

---

# 9. P3 acceptance matrix

| Scenario | Required result |
|---|---|
| bare `unimplemented()` | `Never`; raises structured `Unimplemented` |
| bare ordinary `unsupported()` | `Never`; raises `Unsupported::Member` |
| `unsupported()` in active bilateral candidate | private decline |
| bare `unreachable()` | `Never`; fatal VM drive result |
| explicit `x.unsupported()` | ordinary dispatch |
| nested closure under probe | declines active probe |
| escaped closure after probe | `Unsupported::Member` |
| closure on another fiber | cannot decline parent-fiber probe |
| cleanup raises while decline unwinds | cleanup error supersedes decline |
| direct declines, reflected succeeds | reflected result |
| selected candidate raises | error propagates; no fallback |
| selected candidate `unimplemented()` | `Unimplemented`; no fallback |
| all candidates absent/decline | `Unsupported::Operands` |
| native refusal | same private decline channel |
| artifact execution | same behavior as source |
| old ABI executable | fail closed |
| post-`unreachable()` drive | immediate terminal-state failure |

Negative proof:

```text
no CallableId for bottom form
no ModuleBehaviorRoute
no PublicExport
no import/re-export route
no decline Value
no unsupported singleton root
no serialized ControlId
no broad intrinsic completeness shortcut
```

---

# 10. P11 V8 artifact/runtime closure

## 10.1 Preserve V8 representation

V8 validates:

- strict `(module, Selector)` route order;
- exact V7 route coverage;
- pattern origin validity;
- pattern rebasing;
- pattern/exact collision;
- target validity;
- selector-import ordered coverage.

Core validator:

- [`telos-compiler-artifact/src/module_world_v8.rs#L190-L276`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/module_world_v8.rs#L190-L276)

Selector-import validation begins at:

- [`module_world_v8.rs#L278-L320`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-compiler-artifact/src/module_world_v8.rs#L278-L320)

Do not redesign this schema unless a source-denied production test exposes missing information.

---

## 10.2 Projector and source-free loader are already correctly separated

Projection:

- [`telos-modules/src/compiler_artifact.rs#L1065-L1083`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-modules/src/compiler_artifact.rs#L1065-L1083)

Loading:

- [`telos-modules/src/compiler_artifact.rs#L2540-L2584`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-modules/src/compiler_artifact.rs#L2540-L2584)

Package writer:

- [`telos-core/src/modules/package_artifact.rs#L146-L160`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/package_artifact.rs#L146-L160)
- [`telos-core/src/modules/package_artifact.rs#L379-L387`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/package_artifact.rs#L379-L387)

The package interface digest is already over V8 bytes:

- [`package_artifact.rs#L360-L368`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/package_artifact.rs#L360-L368)

Treat this as established architecture.

---

## 10.3 Old-schema compatibility must remain fail-closed

The staged loader distinguishes V8 from historical loaders:

- [`telos-core/src/modules/telosc_compiler_wire.rs#L760-L800`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/src/modules/telosc_compiler_wire.rs#L760-L800)

The comment is already correct:

```text
older schemas may materialize only authority actually present
incomplete route maps fail rather than being inferred
```

Preserve that rule.

Inspection compatibility is not execution/materialization authority.

---

## 10.4 Production source-denied package-chain proof

The current matrix already contains real source removal.

Helper:

- [`telos-core/tests/core/modules/package_chain_matrix.rs#L91-L101`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/tests/core/modules/package_chain_matrix.rs#L91-L101)

Alias/re-export case:

- [`package_chain_matrix.rs#L148-L231`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/tests/core/modules/package_chain_matrix.rs#L148-L231)

Static constant laziness:

- [`package_chain_matrix.rs#L235-L290`](https://github.com/telos-lang/telos/blob/1187cc442af727637f00dcf5dbb26f5f9ee129ec/telos-core/tests/core/modules/package_chain_matrix.rs#L235-L290)

The decisive P11 proof is not another codec test. It is:

```text
build package graph
delete source tree
load package bytes only
install into VM
execute through module routes
```

Required runtime matrix:

```text
local Method
Getter
Setter
exact selective import
aliased Method
transitive re-export
external target
generic module function / call environment
child module Getter
lazy static constant Getter
imported Setter
```

P11 is complete only when this matrix actually executes after Universe/P3 blockers are removed.

---

# 11. Cross-lane ordering

Recommended implementation order:

```text
S0  baseline census
 |
 +--> U1/U2 bounded Universe blockers
 |
 +--> P13.1 compile existing f1-f6
       |
       v
     P13.2 production delta suite
       |
       v
     P13.3 range/provenance split
       |
       v
     P13.4 dependency audit
       |
       v
     P13.5/P13.6 retirement + bounded churn
       |
       v
     P13.7/P13.8 cold equivalence + rollback
       |
       v
     P13.9 artifact closure
       |
       +---- P13 focused gate
       |
       v
     P3 semantic + Universe error identity
       |
       v
     P3 probe/native migration
       |
       v
     P3 fatal drive boundary
       |
       v
     P3 compiler/ABI V4
       |
       +---- P3 focused gate
       |
       v
     P11 source-denied production runtime
       |
       v
     P14 certification
```

### Why P13 before deep P3 runtime work

`session.rs`, semantic dependency recording, artifact policy and checker files are shared/adjacent areas. Exact invalidation is the most delicate correctness work. Stabilize it before broad P3 runtime/compiler changes so the implementation does not repeatedly rebase half-finished transaction logic.

### Why P11 runtime after P3

The P11 wire can be tested earlier, but final package-runtime certification depends on a Universe/runtime that no longer contains an intentionally transitional unsupported sentinel and that can successfully compile bottom-intrinsic-containing Universe/package source.

---

# 12. Verification strategy

## Build mode

After each focused slice, run the narrowest discriminator.

Examples:

```sh
RUSTFLAGS='' cargo test -j 2 -p telos-semantic --lib \
  module_behavior_route_products_track_present_and_absent_selectors \
  -- --nocapture

RUSTFLAGS='' cargo test -j 2 -p telos-semantic \
  --test semantic incremental::module_functions \
  -- --nocapture

RUSTFLAGS='' cargo test -j 2 -p telos-compiler-artifact \
  module_world_v8 \
  -- --nocapture

RUSTFLAGS='' cargo test -j 2 -p telos-modules \
  --test inline_exports v8_source_denied \
  -- --nocapture
```

For P3, use the filters defined by its implementation plan, but first confirm registration with `-- --list`.

Do not count a zero-test filter as a pass.

## Stabilize mode

After a lane becomes coherent:

```sh
RUSTFLAGS='' cargo check -j 2 \
  -p telos-semantic \
  -p telos-core \
  -p telos-compiler-artifact \
  -p telos-modules \
  --lib --tests
```

Then add the lane's integration tests.

## Final mode

Only after P13, P3 and P11 focused gates are green:

```sh
RUSTFLAGS='' cargo check -j 2 \
  -p telos-ast \
  -p telos-modules \
  -p telos-semantic \
  -p telos-compiler-artifact \
  -p telos-core \
  -p telos-lsp \
  -p telos-cli \
  --lib --tests
```

Then run the canonical Universe and LANG014/P14 acceptance suites.

---

# 13. Decision/escalation rules

An advanced implementer should proceed autonomously on mechanical details. Escalate only for an actual architecture contradiction.

## D1 — required portable semantic root depends on exact route query

Escalation packet must show:

```text
required root QueryKey
route dependency QueryKey
edge origin
why the dependency cannot be moved to body/open-world analysis
why existing V8/module authority cannot satisfy it indirectly
```

Do not simply mark the route query reusable.

## D2 — `OperatorDecline` is not actually private

If `Transfer` crosses a guest/public API boundary in a way that exposes all variants, split internal decline from public transfer outcome.

If `Transfer` remains VM-internal, keep and complete `OperatorDecline`.

## D3 — fatal drive migration has broader public API consequences

Trace every caller of `run`/`run_until` and native re-entry. Migrate the real API boundary rather than wrapping `Fatal` back into `PhError`.

The spec requires semantic separation; avoiding call-site edits is not sufficient reason to collapse it.

## D4 — two competing `Unsupported` / `Unimplemented` language identities remain

Resolve ownership before further runtime code. Do not retain two public classes/data types and translate between them.

## D5 — V8 lacks necessary source-free information

First produce a minimal failing package-chain case proving the loader cannot reconstruct a required semantic fact.

Only then evolve V8. Do not add redundant fields speculatively.

---

# 14. Prohibited shortcuts

Do not:

```text
replace exact route dependency with LinkedInterface(module)
force all module consumers to recompute on any route edit
make source range part of semantic route identity
mark route queries portable only to satisfy artifact export
retain unsupported singleton as a hidden compatibility Value
encode decline as a Value or constant
represent unreachable as PhError
let explicit operator sends establish bilateral probes
capture ControlId in closures
retry a less-specific arm after a selected arm declines
execute V2/V3 artifacts under V4 semantics by silent translation
relink old artifacts from source
turn bottom intrinsics into module functions
treat `intrinsic` modifier as implementation authority
start P14 while any architecture lane remains partial
```

---

# 15. Suggested commit boundaries

Prefer coherent commits:

```text
lang014: clear bounded universe source blockers

lang014: prove production exact-route delta scheduling

lang014: separate route semantics from source provenance

lang014: bound route retirement and rollback

lang014: close exact-route semantic artifact dependencies

lang014: complete bottom intrinsic semantic recognition

lang014: canonicalize bottom intrinsic errors

lang014: replace unsupported sentinel with private probe decline

lang014: add fatal vm drive boundary for unreachable

lang014: lower bottom intrinsics and add portable bytecode abi v4

lang014: prove source-free bottom intrinsic execution

lang014: close v8 source-denied package execution

lang014: certify LANG014.C1
```

Adjust grouping if needed, but keep architecture transitions individually reviewable.

---

# 16. Checkpoint/documentation obligations

`docs/implementation/LANG014/CHECKPOINT.md` remains the durable checkpoint truth.

Update it only at meaningful durable events:

```text
P13 production-delta matrix green
P13 range/provenance invariant established
P13 bounded-retirement/rollback gate green
P13 artifact closure proven

P3 semantic registry complete
P3 singleton removed
P3 private decline established
P3 fatal drive boundary established
P3 ABI V4 established
P3 source-free parity green

P11 source-denied production package-chain green
```

At completion, produce/update the required walkthrough and handoff.

Do not claim tests that did not actually run.

---

# 17. Final acceptance checklist

## P13

- [ ] Existing f1–f6 compile and pass.
- [ ] A second suite exercises real delta-driven module workspace updates.
- [ ] Exact positive and negative route dependencies are proven.
- [ ] Span-only edits do not invalidate semantic routes.
- [ ] Export-only edits do not alter internal route identity.
- [ ] Body-only edits do not invalidate route/public facts.
- [ ] Selector rename/remove/re-add behaves exactly.
- [ ] Collision behavior is proven on production admission path.
- [ ] Consumer disappearance permits bounded retirement.
- [ ] Repeated module remove/re-add remains bounded.
- [ ] Cold and incremental results agree on selected semantic facts.
- [ ] Failed publication rolls back exact current state.
- [ ] Required portable roots do not accidentally depend on unsupported route query families.

## P3

- [ ] Closed registry handles all three names.
- [ ] All three are `Never`.
- [ ] All three terminate normal control flow.
- [ ] No bottom form receives a `CallableId`.
- [ ] Reserved names cannot be ordinary unqualified bindings.
- [ ] Explicit receiver sends stay ordinary.
- [ ] Static evaluation fails safely if it reaches a bottom form.
- [ ] Canonical structured `Unsupported` exists.
- [ ] Canonical structured `Unimplemented` exists.
- [ ] Old `export intrinsic unsupported()` declaration is removed.
- [ ] Old diagnostic singleton unsupported/unimplemented surfaces are reconciled.
- [ ] `SemanticRoots.unsupported` is removed.
- [ ] Native sentinel returns are removed.
- [ ] `JumpIfUnsupported` no longer consumes/compares a `Value`.
- [ ] Source/native decline share one private path.
- [ ] Nested closure decline works.
- [ ] Escaped closure uses ordinary `Unsupported::Member`.
- [ ] Probe state is fiber-local.
- [ ] Ensure precedence is correct.
- [ ] `unimplemented()` never declines.
- [ ] Exhaustion raises `Unsupported::Operands`.
- [ ] `unreachable()` produces `VmDriveError::Fatal`.
- [ ] Fatal outcome terminalizes VM.
- [ ] Later drives fail immediately.
- [ ] ABI V4 is emitted/validated.
- [ ] V2/V3 execution fails closed.
- [ ] Source-free execution matches source.
- [ ] Unknown bodyless `intrinsic fn` remains incomplete without exact authority.

## P11

- [ ] V8 validation tests pass.
- [ ] Exact V7 coverage validation passes.
- [ ] Pattern provenance/rebase validation passes.
- [ ] Selector-import sidecar coverage passes.
- [ ] V8 source-denied projection tests pass.
- [ ] Production package-chain source-denied runtime tests pass.
- [ ] Alias/re-export keeps canonical origin owner.
- [ ] Generic module-function call environment survives.
- [ ] Getter/Setter distinction survives.
- [ ] Static constants remain lazy.
- [ ] External package target identity survives.
- [ ] Old schemas remain inspectable where promised.
- [ ] Missing old-schema authority fails closed.
- [ ] No loader guesses/relinks missing selector authority.

## Universe/P14

- [ ] Duplicate `Message` source collision is resolved according to canonical spec.
- [ ] Reserved `trait` component source blocker is resolved.
- [ ] Any remaining bootstrap blocker is classified and bounded.
- [ ] Relevant crate checks pass.
- [ ] Canonical Universe gate reaches and passes LANG014 behavior.
- [ ] Legacy authority grep is clean or each survivor is justified.
- [ ] `git diff --check` passes.
- [ ] P14 broad certification is run after implementation closure.
- [ ] `CHECKPOINT.md`, walkthrough and handoff match actual executed evidence.

---

# 18. Expected final architecture

The completed module-function authority chain should remain:

```text
source AST
  |
  v
module_source_contributions
  |
  +---------------------------+
  |                           |
  v                           v
internal behavior             authored public routes
ModuleBehaviorSurface         UnlinkedModuleInterface
  |                           |
  |                           v
  |                         linker
  |                           |
  |                           v
  |                     LinkedModuleInterface.routes
  |                           |
  +-----------+---------------+----------------------+
              |                                      |
              v                                      v
       semantic exact query                    ModuleWorldV8
              |                                      |
              v                                      v
      ordinary CallableId                    source-free loader
              |                                      |
              v                                      |
     ResolvedInvocationSpec                          |
              |                                      |
              v                                      |
   InvokeResolvedAssociated                          |
              |                                      |
              +------------------+-------------------+
                                 v
                         canonical ModuleObject
                         + synthetic behavior class
```

Incrementality overlays that chain through **exact observation products**:

```text
ModuleBehaviorRoute(module, selector)
ModuleBehaviorCatalog(module)
PublicExport(module, selector)
CallableSignature(callable)
CallableBody(callable)
```

without creating a second route authority.

Bottom intrinsics remain orthogonal:

```text
bare reserved call
      |
      v
BottomIntrinsic
      |
      +------------------+------------------+
      |                  |                  |
      v                  v                  v
unimplemented        unsupported        unreachable
      |                  |                  |
      v                  v                  v
structured guest     guest error OR      fatal drive
error                private decline     terminal VM
```

The strongest architectural result of LANG014 is not merely "module functions work." It is that **module behavior, public authorization, incremental observation, executable runtime dispatch, source-free artifact authority, and bottom-producing control forms each have one explicit owner and compose without duplicating authority**.

That is the condition P14 should certify.
