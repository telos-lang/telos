# Wave A shadow audit

## Scope

`wave-a/` is a source-shaped proposal mirroring ten current Universe foundation files. `wave-a.patch` is the normalized diff against production.

## Non-comment source changes

An automated patch filter found only these non-comment changes:

```diff
- primitive hash -> Int
+ primitive identityHash -> Int

- native superclass -> Option<Class>
+ native superclass -> Option<Behavior>

- intrinsic type Any

- export TypeForm, AnyForm, Type, SubtypeOf, TestOf, Narrow, Meta, Any, Never
+ export TypeForm, AnyForm, Type, SubtypeOf, TestOf, Narrow, Meta, Never
```

`Boundary { Dynamic }` is also expanded from one line to block form solely to attach a variant doc comment; its semantics are unchanged.

## Interpretation

These are exactly the confirmed Wave A prerequisites:

1. `Object.identityHash` follows the accepted class-tower/hash split.
2. `Behavior.superclass` can represent both class and metaclass superclasses.
3. `Any` has one declaration and one runtime type value: the root class object.

No method bodies or runtime algorithms were edited in the shadow.

## Remaining implementation requirements

The shadow is intentionally ahead of production implementation:

- native/runtime surface must provide/rename `identityHash` consistently;
- compiler/native signature ownership for `Behavior.superclass` must accept `Behavior` results;
- the bootstrap/type-form registry must resolve canonical root-class `Any` after the duplicate intrinsic declaration disappears;
- stale authoritative type-value inventories must be reconciled.

## Promotion caution

`wave-a.patch` is a review artifact, not an immediately applicable patch. Apply only together with the runtime/compiler/spec changes above and then regenerate/check the native surface.