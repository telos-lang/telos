# Direct native Tuple members

**Status:** Draft implementation specification  
**Depends on:** `10-typed-tuple-public-api.md`
**Owns:** Direct native binding, ABI and actual specialized native result obligations.

## Purpose

This document defines when Tuple operations should be directly native and eliminates the current raw-native/public-wrapper pattern.

A native member is justified when the operation is fundamentally a primitive observation or construction over Tuple representation and a Telos source body would merely forward to an internal primitive.

## Core rule

Prefer:

```telos
native size -> Int
```

over:

```telos
internal native rawSize -> Int
size -> Int = self.rawSize
```

when the public operation has exactly the native primitive's semantics.

The same applies to lane projection and primitive dynamic access.

## Mandatory direct-native members

The initial direct-native set should include:

```text
size
positionalSize
labeledSize
positionals
labeled
labelAt(_)
at(_ Int)
get(_ Symbol)
[_ Int]
[_ Symbol]
[_ Range]
```

Some of these may share host kernels. Sharing a Rust kernel does not require sharing or hiding their public semantic signatures.

## Public selector identity

The native catalog should bind the canonical public callable identity directly.

For example, Tuple size authority is the exact public `Tuple::size` callable, not an internal `Tuple::rawSize` callable plus a separately certified source wrapper.

This simplifies:

- native-surface identity;
- runtime-intrinsic authority;
- wrapper analysis;
- source semantics;
- artifact callable identity;
- traceback/boundary reasoning.

## Typed source signatures and native binding authority

The **Universe source declaration** is the authoritative typed language contract. A direct native implementation must not force that source API to become `Dynamic` merely because the Rust primitive receives generic `Value` operands internally.

For example, the source contract is conceptually:

```text
Tuple::size
    () -> Int

Tuple::at(_)
    (Int) -> Option<Tuple::Element>

Tuple::get(_)
    (Symbol) -> Option<Tuple::Labeled::Element>
```

Owner specialization supplies associated result types; mandatory static-key refinement and specialized Option construction are governed by spec 25. Native metadata erasure is not a proof that a broadly reified result can be relabeled.

The current native metadata language cannot itself spell arbitrary dependent associated-type projections such as `Tuple::Element` or `Self::Positionals`: `TypeExprSpec` supports nominal/application/tuple forms but no general type-member projection. Existing Tuple raw primitives therefore use `Unknown` native metadata for several dependent slots, and native/source contract matching treats that as a wildcard.

Stable Tuples must not confuse this host-metadata limitation with an untyped public API. There are two valid implementation paths:

1. extend native type metadata with authenticated canonical type-member projection terms and make the native row fully dependent-typed; or
2. keep the exact dependent contract source-owned and bind the native implementation through an authenticated source anchor/ABI contract whose erased or unknown host slots cannot weaken the source signature.

The first is preferable if the native metadata extension is broadly useful; the second is sufficient to remove pointless `rawX` wrappers without blocking on a native-meta redesign. In either case, selector spelling alone is never binding authority.

## Representation independence

Every direct native Tuple operation must accept every published runtime representation of semantic Tuple that the operation can observe (spec 14, with metadata backing from 22):

- Unit;
- compact Tuple root;
- Tuple slice/view;
- metadata-backed Tuple where applicable.

The primitive must not assume that every nonempty Tuple is today's `Object::Tuple` root.

This is a prerequisite for later lazy-reflection and slice work.

## Host kernel factoring

Primitive implementations should factor semantic kernels below selector registration.

For example:

```rust
tuple_size_kernel(...)
tuple_positional_size_kernel(...)
tuple_value_at_kernel(...)
tuple_label_lookup_kernel(...)
tuple_slice_kernel(...)
```

can be reused by:

- native callable activation;
- runtime-intrinsic execution;
- structural bytecode;
- VM internal operations.

The host kernel is the reusable implementation unit; a duplicate source `rawX` member is not.

## Error ownership

A direct native operation owns the public operation's ordinary semantic errors.

For example:

- integer subscript produces `IndexError`;
- Symbol subscript produces `KeyError`;
- `labelAt` produces the canonical index error;
- range slicing preserves the canonical Range coordinate failures and Tuple descending-empty behavior (spec 13).

Internal impossible states remain internal runtime errors.

## Source-composite methods

A method should remain in Telos when its body expresses useful semantic composition rather than primitive representation access.

For example:

```telos
first -> Option<Self::At<0>> = self.at(0)
last -> Option<Self::At<-1>> = self.at(-1)
```

are ordinary source composition. Their dependent result is checked symbolically under canonical at specialization, independent of whether the optimizer removes invocation overhead.

Likewise equality, hashing, iteration, formatting, and zip behavior may remain source-defined unless profiling motivates native kernels.

## Wrapper removal

When a public member is converted to direct native:

1. move native surface registration to the public selector;
2. preserve the public typed callable identity;
3. delete the internal raw declaration;
4. delete the Telos forwarding body;
5. update native conformance tests;
6. update runtime intrinsic binding if applicable;
7. remove wrapper-certification special cases that existed only to recover the raw primitive;
8. verify traceback and visibility behavior.

## Existing runtime-intrinsic wrapper certification

The current runtime-intrinsic machinery includes special proof logic for trivial collection-size wrappers such as public Tuple `size` delegating to internal `rawSize`.

Once `size` is directly native, that proof layer is unnecessary for Tuple size.

Stable Tuples should remove Tuple-specific wrapper certification after the new public native authority is established.

Generic wrapper-intrinsic infrastructure may remain for unrelated APIs that intentionally use semantic wrappers.

## Visibility

The direct primitive is public because it is the public API.

Internal helper kernels remain Rust-private or crate-private.

There is no requirement to expose implementation helper selectors into the Universe just to invoke native code.

## Native context

Primitive Tuple observations should not require a native call environment or caller authority unless the semantic operation genuinely needs it.

Simple root/view size and fixed storage reads should be context independent where qualified. Public operations that instantiate result recipes or reify metadata may need the runtime context described below.

Native metadata should state these properties so the runtime-intrinsic system can select the cheapest lane.

## Allocation properties

The direct-native contract should describe whether an operation can allocate.

Examples:

```text
size               no allocation
positionalSize     no allocation
labeledSize        no allocation
labelAt            no allocation on qualified root/view shapes
integer subscript  no Tuple carrier allocation solely for the read; metadata reification may allocate
positionals        may allocate a small view, never copy elements
labeled            may allocate a small view, never copy elements
range subscript    may allocate a small view, never copy elements
```

The optimizer may eliminate even the small view allocations.

## Unit behavior

Direct-native operations must recognize Unit as the zero-entry Tuple representation.

They should not route Unit through a separate non-Tuple protocol path merely because it is immediate.

## Testing

Native-surface tests must prove:

- public selector identity;
- exact typed **source** signature;
- authenticated native/source contract, including any explicitly erased dependent host slots;
- visibility;
- purity/effect metadata;
- all supported Tuple representations;
- no stale raw selector remains;
- public source does not wrap the primitive trivially.

Runtime tests should compare native results across root and slice representations.

## Dependent native result boundary

A native safe lookup is selected by exact canonical owner, dispatch side, selector/arm and validated source signature. Its checked result contract includes the receiver authority and appropriate payload/result type recipe, including symbolic generic substitution where required. The ordinary erased callable boundary uses the broad declared result; the specialized canonical site uses the refined result defined in 25.

At activation, the recipe is instantiated in the authenticated owner/function type environment. Successful lookup constructs Some with a payload admitted by the instantiated result contract; absence constructs a compatible None without attempting to infer its specialization from a nonexistent payload. When Option is invariant or reified, this requires explicit construction or certified adaptation to the checked Option type. Nested Some(None) must remain distinct from None. A union payload must not be confused with a union of incompatible Option instantiations. Both baseline and intrinsic executions satisfy this contract, including source-free imported calls.

The implementation baseline is exact source-owned signatures with authenticated native ABI binding and an explicit result recipe; if that mechanism cannot establish equivalence, extend dependent native metadata before publishing the operation. This is a choice of implementation encoding, not permission to use a wildcard host binding. Missing recipe/environment, incompatible payload and malformed authority fail closed at the relevant validation boundary.

Simple root/view size and fixed physical reads need not allocate or carry a full call environment. Safe Option construction, generic recipe instantiation and lazy metadata element reification may require runtime context, rooting or allocation. Context-independence and no-allocation claims therefore apply only to qualified carrier/operation combinations, not to all observations of the same public selector.
