# FrozenOrder runtime integration design

This companion grounds `ordered-evidence.md` against the live semantic/compiler/runtime pipeline inspected on 2026-11-30.

## Key conclusion

`FrozenOrder<K>` should **not** invent an ordering witness representation.

The repository already has the exact layers needed to construct one:

```text
ConformanceEvidence / GenericConformanceEvidence
        ↓
TraitDispatchSelection
        ↓
TraitInvocationSpec
        ↓
ExecutableTraitInvocationSpec
        ↓
RuntimeConformanceSlot
        ↓
FrozenMethodBinding + exact type/conformance environments
```

The missing capability is retaining that proven orientation together with the rest of ordinary bilateral dispatch under one immutable DispatchWorld.

## Existing reusable semantic products

### ConformanceEvidence

`telos-semantic::impls::ConformanceEvidence` is the exact target/TraitRef proof.

It owns:

- source conformance head/impl;
- exact target and exact TraitRef;
- exact impl type environment;
- instantiated requirement views;
- selected requirement templates;
- associated type bindings;
- header conformance proofs;
- dependency fingerprint.

This is semantic authority. It is not copied wholesale into runtime.

### TraitDispatchSelection

`telos-semantic::trait_dispatch::TraitDispatchSelection` is the per-expression proven requirement selection.

It retains:

- exact target/TraitRef;
- selected requirement;
- exact callable/selection template;
- canonical GenericConformanceEvidence;
- complete requirement-target map;
- evidence fingerprint.

This is the right semantic input when the direct `<=>` orientation resolves through generic `PartialOrd` evidence.

### TraitInvocationSpec

`telos-core::modules::semantic_lowering::TraitInvocationSpec` is already the compiler projection of a proven semantic trait selection.

It includes:

- selection;
- requirement slot;
- all requirement slots;
- antecedent conformance slots;
- runtime type bindings;
- method-local call environment recipe.

The compiler explicitly documents that it performs **no trait discovery** from this point onward.

### ExecutableTraitInvocationSpec

`telos-core::chunk::ExecutableTraitInvocationSpec` strips checker-only proof/search state and retains the exact executable target plus runtime recipes needed by the VM and artifacts.

This should be reused directly by frozen bilateral capture rather than creating a parallel frozen-order lowering type for trait invocation.

## Existing reusable runtime products

### RuntimeConformanceSlot

`RuntimeConformanceSlot` already contains:

```text
method
optional frozen route-arm array
canonical selection identity
type_environment
nested conformance_environment
```

`RuntimeConformanceSlot::from_binding` converts a `FrozenMethodBinding` into precisely this representation.

`world_binding()` recovers the frozen binding.

Therefore a proven direct `<=>` candidate can be materialized once at FrozenOrder capture time and retained as a RuntimeConformanceSlot.

### DispatchWorld

`vm::dispatch_world::DispatchWorld` is an immutable behavior snapshot stored behind `Arc`.

`DispatchWorldCapture` is the current runtime handle for retaining that Arc.

The world already freezes:

- exact method dictionary rows;
- rest methods;
- typed-route head + arm arrays through FrozenMethodBinding.

Retaining the world is what makes residual reflected lookup stable across later publication.

## Why Ord evidence alone is insufficient

`Ord` inherits `PartialOrd`, and `PartialOrd` owns direct selector `<=>(_)`.

But the language defines comparison as a **bilateral** ordinary operator whose reflected selector is `<=>(from:)`.

The reflected candidate may arise through ordinary behavior lookup rather than the selected Ord/PartialOrd witness.

So the capability must retain two things:

1. proven generic/direct evidence where available;
2. the captured behavior world for residual direct/reflected lookup and runtime preference.

Freezing only the direct requirement slot would be semantically incomplete.

## Existing bilateral compiler behavior

`compile_bilateral_binary` already implements the required execution model:

- publishes direct/reflected executable/refuted state from `BilateralDispatchPlan`;
- when both exist, runs runtime `BilateralPreferReflected`;
- arms each candidate with private `unsupported()` decline control;
- uses `emit_proven_invoke_if_present` for evidence-bearing candidates;
- otherwise emits residual `TryInvokeExact`/ordinary invocation;
- attaches orientation-specific `ExecutableSendSite` metadata;
- validates compare results with `ValidateOrdering`.

The frozen capability path should be factored from this behavior, not reimplemented independently.

## Generalized lower-layer capability

See `frozen-bilateral.md`.

Runtime should materialize a generic `FrozenBilateralCapability` with:

- one retained DispatchWorldCapture;
- direct/reflected candidate recipes;
- selectors;
- caller-boundary metadata;
- reflected transform;
- materialized proven conformance slots where applicable.

`FrozenOrder<K>` then wraps the compare instance and applies the stronger Ord law.

## Capture path

Required source-to-runtime flow:

```text
FrozenOrder<K>.capture() where K |= Ord
        ↓
semantic capture site establishes hypothetical K <=> K operation
        ↓
BilateralDispatchPlan
        ↓
orientation-specific executable lowering
        ↓
materialize proven TraitInvocationSpec/RuntimeConformanceSlot against caller env
        ↓
capture one current DispatchWorld
        ↓
FrozenBilateralCapability
        ↓
FrozenOrder<K>
```

Do not reconstruct `K |= Ord` from runtime reflection.

Do not look up the `PartialOrd` conformance by selector at runtime.

## Semantic capture-site implementation

The clean implementation is a small generalization of existing bilateral analysis.

Add a semantic/compiler helper capable of projecting a bilateral plan for known static operand types without requiring an actual source binary-expression AST node.

Conceptual input:

```text
left type   = K
right type  = K
operator    = BinaryOp::Compare
caller generic evidence environment
```

Conceptual output:

```text
FrozenBilateralCaptureSpec
```

This helper must call the same resolution/proof machinery as normal bilateral expressions.

Do not synthesize dummy source text or construct fake AST expressions.

## Capture timing and generic environments

Capture occurs when a new sorted collection establishes its ordering relation.

At that point the caller may satisfy `K |= Ord` through:

- exact concrete conformance;
- derived conformance;
- forwarded generic/assumed evidence.

The capture lowering must therefore use the same `RuntimeConformanceSlotRecipe`/caller environment machinery used by ordinary generic calls.

For forwarded evidence, materialize the forwarded caller slot once and retain the resulting RuntimeConformanceSlot.

## Invocation

`FrozenOrder.compare(left,right)` calls the generic frozen-bilateral VM helper.

The helper must:

1. validate/admit operands against the retained call boundary as ordinary lowering would;
2. execute runtime reflected preference using the captured world;
3. activate a proven candidate through its retained RuntimeConformanceSlot or exact binding;
4. activate a residual candidate through captured-world lookup;
5. preserve private `unsupported()` decline semantics;
6. apply reflected result transform;
7. return the ordinary bilateral result.

FrozenOrder then:

8. requires an Ordering value;
9. treats Ordering::Unordered as an Ord invariant violation.

## Preference helper extraction

`BilateralPreferReflected` currently owns runtime preference behavior in bytecode execution.

Refactor its underlying decision into a VM helper callable by:

- Bytecode::BilateralPreferReflected;
- invoke_frozen_bilateral.

Do not duplicate subclass/preference logic.

## Private-decline helper extraction

Likewise, frozen invocation must reuse the same control stack/probe ownership used by:

- ArmBilateralCandidate;
- DisarmBilateralCandidate;
- unsupported() transfer handling.

This part is control-flow sensitive and should not be modeled as ordinary Error catching.

## World retention and GC

A long-lived FrozenOrder may retain an old DispatchWorld indefinitely.

Expected:

- maps captured in the same world share Arc rows;
- retired method/route handles remain alive through existing world tracing;
- persistent descendants share the same FrozenOrder;
- empty sorted collections also retain their evidence/world.

Measure retained-world memory before considering weak interning/canonicalization.

Potential later optimization key:

```text
(DispatchWorld identity, exact K runtime type, compare capture spec)
```

using weak interning.

## Publication behavior

Expected semantics under retained-world design:

```text
W1: map1 = BTreeMap<K,V>()
W1: map2 = map1.setting(...)

publish W2 comparison behavior

map1/map2 comparisons -> W1
new BTreeMap<K,V>()     -> W2
```

`thaw` and ordinary `freeze` retain the originating collection's ordering capability.

## Explicit reindexing

A future explicit operation may rebuild under current behavior:

```text
map.reindexed() -> BTreeMap<K,V>
```

It must acquire new FrozenOrder evidence and reinsert every entry because Equal classes/order may have changed.

Never silently reindex during thaw/freeze/copy.

## Artifact boundary

Raw DispatchWorld Arc identity is not portable.

Initial acceptable policy:

- BTreeMap/FrozenOrder are not artifact static constants.

Future artifact support must serialize stable executable evidence identities/recipes plus logical entries and reconstruct equivalent frozen capability state under artifact validation.

Do not serialize runtime generation integers as semantic identity.

## Source draft

`source/telos-core/vm/frozen_bilateral.rs` now records the expected runtime data shape and implementation seam.

It is rustfmt-valid but intentionally does not fake VM stack/control-flow activation code.

## C01 implementation sequence

1. add unit tests around a factored runtime preference helper;
2. factor candidate activation/private-decline helpers without changing existing bytecode behavior;
3. add semantic capture-plan projection for static L/R + operator;
4. add executable/artifact projection for FrozenBilateralCaptureSpec;
5. materialize proven RuntimeConformanceSlot candidates against caller environment;
6. retain DispatchWorldCapture;
7. implement invoke_frozen_bilateral through factored helpers;
8. implement FrozenOrder.capture/compare facade;
9. add W1/W2 publication tests;
10. add generic/derived/forwarded Ord evidence tests;
11. only then unblock C03 BTreeMap production promotion.
