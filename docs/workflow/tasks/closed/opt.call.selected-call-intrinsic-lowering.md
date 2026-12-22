---
ticket_code: T0010
---

# opt.call.selected-call-intrinsic-lowering — Generic selected-call intrinsic lowering

Priority: **P1**  
State: **CLOSED / VERIFIED**  
Depends on: opt.proof.runtime-intrinsic-identity-and-proof, opt.bytecode.bytecode-and-vm-execution, opt.artifact.artifact-validation-and-parity, opt.bytecode.scratch-free-hot-lowering.  
Blocks: opt.runtime.immediate-value-fast-paths ordinary immediate calls, opt.data.structural-stdlib-fast-paths structural calls, opt.runtime.source-wrapper-intrinsics wrappers, Float unary predicates in opt.runtime.numeric-int-float-fast-paths, opt.bytecode.predicate-branch-fusion fusion.

## 1. Objective

Make runtime intrinsics a property of the **selected callable edge**, not of bilateral operator syntax.

After this ticket, the same RIF lowering substrate must support:

- bilateral operators;
- ordinary binary operators;
- unary methods;
- normal statically selected calls;
- certified source wrappers.

The compiler must not need operation-specific syntax cases to obtain intrinsic execution.

---

## 2. Problem

The first forcing slice can be integrated through `compile_bilateral_binary`, but many high-value operations do not use that path.

Examples include:

```text
<
<=
>
>=
Float.isFinite
Bool.not
List.rawLength
String.rawByteCount
```

If RIF remains bilateral-only, the architecture fragments into multiple special-case fast paths.

This ticket removes that fragmentation.

---

## 3. Normative references

- [../ARCHITECTURE.md](../../plans/optimization/runtime/intrinsics/ARCHITECTURE.md)
- [../SEMANTIC-AUTHORITY.md](../../plans/optimization/runtime/intrinsics/SEMANTIC-AUTHORITY.md)
- [../LOWERING-CFG.md](../../plans/optimization/runtime/intrinsics/LOWERING-CFG.md)
- [../DATA-MODEL.md](../../plans/optimization/runtime/intrinsics/DATA-MODEL.md)

---

## 4. Semantic publication

opt.proof.runtime-intrinsic-identity-and-proof's `RuntimeIntrinsicSiteKey` / `RuntimeIntrinsicLoweringSpec` must be publishable for ordinary selected calls.

The semantic layer, not the compiler, decides:

- exact callable;
- operation;
- representation proof;
- authority;
- coverage;
- call-site identity.

No compiler selector lookup.

---

## 5. Identify selected-call compiler hooks

At implementation time, inspect current compiler paths for:

- resolved unqualified calls;
- associated/trait-selected invocations;
- ordinary operator sends;
- unary method calls;
- exact selected native calls.

Choose one shared hook as close as practical to “operands have been evaluated, selected invocation is about to be emitted.”

Do not duplicate the RIF test in five syntax-specific code paths if one common resolved-invocation helper can own it.

---

## 6. Required lowering helper

Introduce a compiler helper conceptually:

```rust
fn try_emit_runtime_intrinsic_for_selected_call(
    &mut self,
    site: &LoweringSite,
    arity: u8,
    range: SourceRange,
) -> Result<RuntimeIntrinsicEmission, CompilerError>
```

Possible outcome semantics:

```text
NotIntrinsic
EmittedUnconditional
EmittedConditional { deferred_fallback }
```

Exact type naming may differ.

The helper consumes existing published semantics only.

---

## 7. Operand evaluation

The call's receiver/arguments remain evaluated exactly once in the ordinary language-defined order.

The RIF instruction consumes those already-evaluated stack values.

On genuine miss, the same values must feed the ordinary selected/generic invocation fallback.

Do not reconstruct/re-evaluate arguments.

---

## 8. Conditional selected-call fallback

Reuse opt.bytecode.scratch-free-hot-lowering's deferred cold-block infrastructure.

Hot:

```text
<receiver/args>
TryRuntimeIntrinsic miss -> cold_selected_fallback
<continuation>
```

Cold:

```text
<preserve/rearrange already-evaluated receiver/args only if required>
<existing selected/generic invocation emission>
Jump continuation
```

Do not require bilateral scratch if the selected-call fallback ABI can consume the original stack directly.

The cold fallback should use the minimum preservation machinery required by that invocation path.

---

## 9. Unconditional selected call

For a no-miss `RuntimeIntrinsic` site:

```text
<receiver/args>
RuntimeIntrinsic
<continuation>
```

No fallback block.

This is the preferred lowering for `Guaranteed` representations and total/covered canonical operations.

---

## 10. Exact activation boundary

Only emit RIF when semantic authority says activation may be bypassed.

If selected-call lowering knows the target exactly but activation carries required semantics, emit the existing exact selected invocation instead.

The hierarchy remains:

```text
RuntimeIntrinsic
> TryRuntimeIntrinsic
> exact selected invocation
> generic invocation
```

according to proof strength.

---

## 11. Ordinary comparison operators

Migrate:

```text
<
<=
>
>=
```

to consume RIF semantic facts through the selected-call hook.

Do not move them into bilateral lowering merely to use RIF.

This is a primary acceptance use case.

---

## 12. Unary predicates

Enable ordinary selected unary operations such as:

```text
Float.isFinite
Float.isNaN
Float.isInfinite
Bool.not
Char.codePoint
```

through the same helper.

No unary-specific portable bytecode.

---

## 13. Structural calls

Enable exact raw structural operations:

```text
List.rawLength
String raw byte count
Tuple raw projection
...
```

where semantic analysis publishes the site.

Public source wrappers still require opt.runtime.source-wrapper-intrinsics.

---

## 14. Certified wrappers

opt.runtime.source-wrapper-intrinsics publishes `CertifiedWrapper` authority into the same selected-call path.

The compiler helper must not special-case wrapper source syntax.

To the bytecode layer:

```text
native exact callable
certified source wrapper
```

are both validated runtime-intrinsic sites.

---

## 15. Call environment exclusion

If the ordinary selected call has an invocation-dependent call environment and RIF authority did not prove it irrelevant, the helper must decline RIF emission.

Do not emit the intrinsic and then attempt to reconstruct the call environment only on some paths.

Semantic publication should normally have excluded the site already; compiler assertion/debug validation may enforce this invariant.

---

## 16. Interception/checked boundaries

Same rule:

- no RIF if activation boundary is semantically required;
- existing selected/generic invocation remains.

The compiler must not treat “exact selected target” as equivalent to “intrinsic eligible.”

---

## 17. Result stack parity

For every selected-call site:

```text
hot intrinsic result stack
==
cold ordinary invocation result stack
```

at the continuation.

This includes runtime type retention/checked return semantics where the intrinsic descriptor proves they can be bypassed or reproduces them.

Add CFG validation tests.

---

## 18. Errors

Intrinsic errors retain original call-site source range.

Cold selected-call fallback errors retain ordinary activation semantics.

Do not wrap/relabel errors merely because the call went through the generic RIF lowering helper.

---

## 19. Tests — comparisons

Compile exact canonical Int comparisons and assert:

- semantic RIF site exists;
- selected-call compiler hook emits `TryRuntimeIntrinsic`/appropriate form;
- generic operator send is only in cold fallback where required;
- immediate hit skips activation;
- non-covered representation uses fallback/slow lane correctly.

---

## 20. Tests — unary

For `Float.isFinite` and `Bool.not`:

- receiver evaluated once;
- intrinsic emitted through generic selected-call hook;
- no method-name pattern matching;
- exact same result/error as ordinary call;
- zero allocation.

---

## 21. Tests — unrelated same selector

A user method with the same selector/name must compile through ordinary invocation.

This test must exercise the same compiler syntax path as the canonical intrinsic to prove no syntax-based recognition exists.

---

## 22. Structural counters

For selected-call intrinsic hits assert:

```text
ordinary Invoke/selected Invoke execution = 0
method lookup = 0
native/source activation = 0
argument ABI construction = 0
```

where the operation itself is nonallocating.

---

## 23. Non-goals

opt.call.selected-call-intrinsic-lowering does not:

- add new semantic operations;
- certify wrappers;
- add producer quickening;
- add branch fusion;
- optimize arbitrary virtual calls;
- implement protocol witness specialization;
- add current-world speculative targets.

---

## 24. Exit criteria

opt.call.selected-call-intrinsic-lowering is complete when one shared selected-call lowering mechanism emits the same RIF bytecodes for:

1. an ordinary comparison;
2. a unary canonical operation;
3. a structural raw call;

without selector inference, while preserving exact cold fallback/activation semantics for ineligible or missed sites.

## Planning links

- [optimization/runtime/intrinsics/MILESTONES.md](../../plans/optimization/runtime/intrinsics/MILESTONES.md)
