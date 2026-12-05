# Compiler lowering and CFG integration

## 1. Current insertion point

The current binary bilateral path is:

```text
Compiler::compile_bilateral_binary
  -> evaluate lhs once into $bilateral_left
  -> evaluate rhs once into $bilateral_right
  -> inspect lowering.bilateral_plans[range]
  -> if one orientation survives:
       GetLocal(receiver_slot)
       GetLocal(argument_slot)
       emit_bilateral_candidate(...)
       ...
```

This is an ideal insertion point because operands are already evaluated once and preserved in scratch locals.

## 2. Do not create a parallel binary compiler

Add a small helper:

```rust
fn runtime_intrinsic_for_bilateral(
    &self,
    range: SourceRange,
    orientation: BilateralOrientation,
) -> Option<RuntimeIntrinsicLoweringSpec>
```

It only reads `ModuleLoweringSemantics.runtime_intrinsics`.

Do not recompute types, callable identity, or intrinsic operation inside `telos-core/src/compiler/lib/expr.rs`.

## 3. First single-candidate CFG

Current one-candidate emission roughly does:

```text
GetLocal receiver
GetLocal argument
<generic candidate>
[ValidateOrdering]
Jump success
unsupported:
  ...
success:
```

Change to:

```text
GetLocal receiver
GetLocal argument
TryRuntimeIntrinsic(site, operands=2, miss -> generic)
Jump success

generic:
  <existing emit_bilateral_candidate on the same stack operands>
  [ValidateOrdering]
  Jump success

unsupported:
  <existing RaiseUnsupported path>

success:
  <existing scratch release>
```

Important: on intrinsic miss, the stack still contains `receiver, argument`, exactly what `emit_bilateral_candidate` expects. Do not pop/reload them.

## 4. Why this preserves evaluation order

The current compiler evaluates both source operands exactly once before candidate ordering.

The intrinsic path uses the existing scratch-loaded values; it never recompiles/re-evaluates AST operands.

Therefore side effects and exceptions during operand evaluation are unchanged.

## 5. Compiler helper split

Recommended implementation:

```rust
fn emit_runtime_intrinsic_candidate(
    &mut self,
    spec: &RuntimeIntrinsicLoweringSpec,
    range: SourceRange,
) -> Result<Option<usize>, CompilerError>
```

Behavior:

1. add `ExecutableRuntimeIntrinsicSite` to the active chunk semantic pool;
2. emit `TryRuntimeIntrinsic { site, operands: 2, miss_offset: 0 }`;
3. return instruction index for later miss patching.

Keep generic `emit_bilateral_candidate` unchanged.

## 6. Jump patching

The first implementation can use existing forward-jump utilities.

Pseudo-emission:

```rust
let try_intrinsic = emit TryRuntimeIntrinsic(... miss_offset: 0);
let intrinsic_success = emit_forward_jump(Jump);

let generic_label = chunk_len();
patch_forward_jump_to(try_intrinsic, generic_label);

let generic_miss = emit_bilateral_candidate(...)?;
...
let generic_success = emit_forward_jump(Jump);

let unsupported = chunk_len();
patch generic_miss -> unsupported;
emit RaiseUnsupported;

let cleanup = chunk_len();
patch intrinsic_success -> cleanup;
patch generic_success -> cleanup;
```

Because `TryRuntimeIntrinsic` is itself a relative branch, reuse/extend the same patch helper rather than calculating offsets manually.

## 7. Compare operator caveat

Do not make comparison the first intrinsic slice.

When `<=>` is added:

- operation descriptor must guarantee an Ordering result;
- reflected orientation transform must remain correct;
- decide whether `ValidateOrdering` is retained after the intrinsic or proven redundant.

Prefer retaining `ValidateOrdering` initially unless measurement proves it matters; removing it requires an explicit descriptor-level result proof.

## 8. Two-candidate sites

Do not place a fast numeric intrinsic before `BilateralPreferReflected` for arbitrary two-candidate sites in the first implementation.

That could suppress:

- strict-RHS-subtype preference;
- reflected overrides;
- private Unsupported decline.

Two-candidate quickening needs a separate design keyed by both operand behavior identities and world authority.

## 9. Non-bilateral calls

After numeric proof, ordinary exact native calls can consume the same `RuntimeIntrinsicLoweringSpec`.

Compiler insertion point should be the existing resolved invocation path before emitting `InvokeResolvedAssociated`/`InvokeTraitSelected`, but only when the semantic product explicitly publishes runtime-intrinsic eligibility.

Do not retrofit ordinary `Invoke` by selector inspection.

## 10. Source-wrapper path

RIF-006 should publish the same lowering spec at the wrapper call site.

The bytecode layer should not care whether the operation originated from:

- a native primitive;
- a source wrapper certificate;
- a later protocol specialization.

All converge on `ExecutableRuntimeIntrinsicSite`.
