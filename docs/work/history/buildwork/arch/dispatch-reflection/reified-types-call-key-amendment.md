# Proposed Amendment to `reified-types.md` — Canonical `CallKey` Reification

**Status:** Proposed normative amendment.
**Target:** `reified-types.md`.
**Purpose:** Close the gap between ground runtime `Site`/`Arm` type parameters and the descriptor model by giving `CallKey` an explicit canonical reflected form.

## 1. Add `CallKeyDescriptor`

```telos
intrinsic data CallKeyDescriptor(
  receiver: TypeDescriptor,
  selector: Selector,
  typeArguments: TypeArgumentView,

  /// Monomorphic application signature after the generic environment has
  /// already been fixed. Parameters encode the CallKey's Arguments and result
  /// encodes its Result.
  call: CallableSignature,
)
```

`TypeArgumentView` is the named immutable native primitive reflection-view type proposed in `reflection-views-and-snapshots.md`. Its wrapper identity is nonsemantic and its backing may be allocation-free if that proposal is adopted.

## 2. Add a `TypeDescriptor` case

Conceptually:

```telos
intrinsic data TypeDescriptor {
  // existing cases ...

  CallKey(_ key: CallKeyDescriptor)
}
```

Add:

- **REIFY-CALLKEY.** Every ground `CallKey<S,Sel,G,A>` has a total canonical `TypeDescriptor::CallKey` representation.
- **REIFY-CALLKEY-RECEIVER.** `receiver` is the canonical descriptor of `S`.
- **REIFY-CALLKEY-SELECTOR.** `selector` is the exact call selector, including when the underlying declaration was rest-capable.
- **REIFY-CALLKEY-G.** `typeArguments` contains the already-fixed `G` in canonical order.
- **REIFY-CALLKEY-CALL.** `call` describes the instantiated application: no free generic binder remains for the fixed `G`; parameters represent `A`/`Arguments`, and result represents `ResultFor<S,Sel,G,A>`.

## 3. Route-arm evidence is not another descriptor form

Do **not** add `TypeDescriptor` cases for:

```text
Call
RouteArm
Intercepted
Applies
Rekey
```

These are semantic relations/evidence/type computations.

Add:

- **REIFY-EVIDENCE-NOT-TYPEFORM.** Derived conformance evidence does not create a second runtime descriptor wrapper around a `CallKey`.
- **REIFY-REKEY-NORMALIZES.** `Rekey<C,T>` must normalize to its concrete resulting type before reification; when that result is a call key it reifies as `CallKey`.

## 4. `Site` / `Arm` totality

Typed interception already requires `S`, `Site`, and `Arm` to be ground at runtime.

Add:

- **REIFY-INTERCEPT-KEYS.** `TypeDescriptor.reflect<Site>()` and `TypeDescriptor.reflect<Arm>()` are total inside a handler and return canonical call-key descriptors.
- **REIFY-ARM-NO-IMPL.** Reifying `Arm` reveals its call contract/type identity, not the target/proxy implementation body, route-head pointer, or proceed captures.

## 5. Callable/route-set descriptors remain structural

Preserve:

```text
TypeDescriptor::Callable(signature)
TypeDescriptor::Routes(_ arms: CallableSignatureView)
```

and clarify:

- `Callable` / `Routes` describe callable types only;
- one canonical route arm uses `Callable`;
- two or more canonical admitted arms use `Routes`;
- `CallableSignatureView` is the named immutable projection used for multi-arm route signatures;
- holder/source/world/`Method` identity is excluded.

## 6. Canonicalization

`CallKeyDescriptor` participates in ordinary descriptor canonicalization:

- receiver descriptor canonical identity;
- exact selector semantic identity;
- canonical fixed type-argument descriptors;
- canonical instantiated call signature.

Equivalent ground call keys normalize to the same canonical descriptor representation within the supported canonical fragment.

No process-local view pointer, `DispatchWorld` identity, method handle, or heap allocation identity participates in call-key descriptor equality.

## 7. Artifact portability

Portable artifacts persist semantic `CallKey` structure using portable descriptor/type identities and selector encoding. They must not encode:

- runtime interner numeric IDs unless the artifact format makes them portable;
- reflection wrapper addresses;
- dynamic world pointers;
- method-body pointers;
- continuation captures.

## 8. Invariants

| ID | Statement |
|---|---|
| REIFY-CALLKEY | every ground call key has canonical total reification. |
| REIFY-CALLKEY-RECEIVER | receiver surface/type is explicitly represented. |
| REIFY-CALLKEY-SELECTOR | the exact call selector is preserved. |
| REIFY-CALLKEY-G | the already-fixed generic environment is reflected. |
| REIFY-CALLKEY-CALL | call signature is monomorphic with respect to fixed G. |
| REIFY-EVIDENCE-NOT-TYPEFORM | capability/evidence traits do not add descriptor cases. |
| REIFY-REKEY-NORMALIZES | `Rekey` reifies only after normalizing to its result type. |
| REIFY-INTERCEPT-KEYS | `Site` and `Arm` are totally reflectable as call keys. |
| REIFY-ARM-NO-IMPL | arm type reflection exposes no executable/proceed internals. |
