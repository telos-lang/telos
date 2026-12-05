# Authority under the hood

**Guide 13.7 · compiler evidence, generated objects and activation**

The source model is deliberately simple: acquire authority where it is permitted, pass the resulting value, and activate only what that value carries.

Under the hood, Telos preserves that model by making authority provenance part of capability identity rather than rediscovering permission from names at the point of use.

## 1. Live operation acquisition

Consider:

```telos
class Vault {
  init Self() {}
  private secret -> Int = 42

  grant() -> Dynamic {
    &self.secret
  }
}
```

The acquisition path is conceptually:

```text
&self.secret
     |
     v
resolve selector and route
     |
     v
check access from the acquisition viewer
     |
     v
construct Family with
  - hidden receiver
  - selector-domain specification
  - immutable authority provenance
     |
     v
return / store / pass Family
```

Later activation uses authority already carried by the `Family`. It does not require the recipient to have private access to `Vault#secret`.

Live `Family` activation is still a fresh live send. The runtime regression suite demonstrates this by replacing a private implementation after acquisition and observing the replacement through the existing family.

## 2. Attenuation creation evidence

Given:

```telos
Capability.attenuate<Reader, File>(file)
```

the semantic/compiler path proves that `File::Surface` covers `Reader::Requirements::Open` and projects the admitted required selector scope.

The compiler-side creation record is `ProxyCreationSpec`. For attenuation, the important data is the certified selector projection; there is no interception handler.

```text
source call
  Capability.attenuate<Reader, File>(file)
                |
                v
semantic coverage proof
                |
                v
project required routable selectors
                |
                v
ProxyCreationSpec
  selectors = [...]
  handler   = none
  transform = none
```

The native boundary fails closed when that creation evidence is absent. It does not accept a `Dynamic` target and "figure it out later."

## 3. Generated capability representation

Attenuation reuses generated-proxy machinery, but chooses an attenuating mode.

```text
Generated capability instance
+----------------------------------+
| TARGET_SLOT -> hidden target     |
|                                  |
| read() -> ProxyStub / Forward    |
| ...                              |
|                                  |
| no interceptor slot              |
+----------------------------------+
```

An intercepting proxy has both a target and an interceptor. An attenuated capability has the hidden target only.

```text
Proxy
  ProxyStub -> Intercept -> handler -> proceed

Capability attenuation
  ProxyStub -> Forward -> hidden target
```

This shared machinery is an implementation detail; the semantics remain different. Proxy mediation answers "how should this admitted operation be handled?" Attenuation answers "which operations does this holder receive at all?"

## 4. Capability activation remains live

For an admitted call:

```text
reader.read()
     |
     v
method lookup on generated capability
     |
     v
forwarding ProxyStub
     |
     v
load hidden target
     |
     v
fresh ordinary target send
```

"Fresh ordinary send" matters. Attenuation normally carries operation authority, not one frozen target implementation. Current dispatch rules, overrides and world publication still govern the target send within the retained authority.

To freeze implementation discovery, acquire snapshot or exact implementation authority explicitly.

## 5. Omitted operations fail before the target

```text
dynamicCapability.write(99)
          |
          v
lookup on generated capability
          |
          v
no stub
          |
          v
terminal miss
```

The hidden target is not consulted. There is no target fallback.

That one property turns a generated wrapper from "a nicer static API" into a runtime confinement mechanism.

## 6. Reflection is descriptive unless acquisition succeeds

Telos separates method-table metadata from executable method capabilities.

`Behavior.methods` and related tables expose `MethodDescriptor` information. Exact implementation authority requires a separate checked acquisition that produces `DynamicMethod` or a typed `Method`.

```text
reflection
    |
    v
MethodDescriptor
    |
    | explicit authorized acquisition
    v
DynamicMethod / Method
```

The metadata edge is intentionally one-way unless the acquisition check succeeds.

## 7. Authority does not ride on arbitrary structural types

A protocol or `Family<P>` type describes a behavioral contract. It does not encode the creator's private-module authority as a generic type argument.

The runtime capability value carries provenance opaquely.

```text
same behavioral type
        !=
same authority provenance
```

Two values can have compatible callable shapes while one was legitimately acquired from a private resource and the other was not.

## 8. Fail-closed boundaries

Several implementation rules exist specifically to avoid accidental authority synthesis:

- attenuation requires compiler-certified creation evidence;
- dynamic targets cannot stand in for the static target proof;
- family restriction requires certified non-expansion evidence;
- exact implementation acquisition is separate from descriptors;
- proxy/capability reflection does not unwrap hidden target or handler state.

These rules preserve the semantic invariant that authority is acquired deliberately and cannot be recreated from descriptive information alone.

## Implementation references

Developer-facing APIs:

- `packages/universe/src/proxy.telos`;
- `packages/universe/src/callable/family.telos`;
- `packages/universe/src/callable/method.telos`;
- `packages/universe/src/behavior.telos`.

Compiler/runtime implementation is centered around `ProxyCreationSpec` in `telos-core/src/modules/semantic_lowering.rs`, attenuation creation in `telos-core/src/primitive/proxy.rs`, and generated proxy/capability dispatch in `telos-core/src/vm/proxy.rs`.

Normative contracts remain [authority](../../../../../../docs/spec/lang/dispatch/authority.md), [capabilities](../../../../../../docs/spec/lang/dispatch/capabilities.md), and [typed callables](../../../../../../docs/spec/lang/dispatch/typed-callables.md).
