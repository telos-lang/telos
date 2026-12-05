# Runtime intrinsic fast-path architecture

## 1. Architectural rule

A runtime intrinsic is an **execution projection of already-established semantics**.

It is not a second resolver and not an alternative definition of a standard-library operation.

The only legal direction is:

```text
canonical semantic/callable identity
  + exact operation contract
  + runtime authority
  + operand/result shape proof
        |
        v
ExecutableRuntimeIntrinsicSite
        |
        +-- guard required? -> guard
        |
        v
canonical VM/native kernel
```

No lowering step may start from a selector string such as `"+(_)"`, `"size"`, or `"isSome"` and decide that it "looks builtin".

## 2. Identity layers

Keep four identities distinct:

1. **Callable identity** — semantic identity of the canonical Telos/native callable.
2. **Runtime intrinsic identity** — executable operation to perform when that callable is proven.
3. **Dispatch-world authority** — whether the selected callable is still valid in the current/captured world.
4. **Operand representation shape** — e.g. Int/Int, Int/Float, Float/Float, immediate Option.

These may be stored together in an executable site but are not interchangeable.

## 3. Do not overload NativeIntrinsicId

Current `telos-native-meta::NativeIntrinsicId` contains:

```rust
BoolAnd,
BoolOr,
BoolNot,
```

and participates in native-surface semantic metadata.

Introduce a separate executable identity, conceptually:

```rust
pub struct RuntimeIntrinsicId(u16);
```

with a canonical descriptor table:

```rust
pub struct RuntimeIntrinsicDescriptor {
    pub id: RuntimeIntrinsicId,
    pub arity: RuntimeIntrinsicArity,
    pub operand_shape: RuntimeIntrinsicOperandShape,
    pub result_shape: RuntimeIntrinsicResultShape,
    pub kernel: RuntimeIntrinsicKernel,
}
```

The exact crate location must respect the dependency graph. The ID must live in a shared metadata layer reachable from semantic lowering, compiler artifact DTOs, and `telos-core`; it must not be a VM-only enum that artifacts cannot validate.

For native L1 kernels, native surface metadata may gain a separate optional `runtime_intrinsic` field. Do not reinterpret the existing `intrinsic` field.

## 4. Executable site

Conceptually:

```rust
struct ExecutableRuntimeIntrinsicSite {
    intrinsic: RuntimeIntrinsicId,
    canonical_callable: StableCallableRef,
    authority: RuntimeIntrinsicAuthority,
    guard: RuntimeIntrinsicGuard,
    fallback_kind: RuntimeIntrinsicFallbackKind,
}
```

Possible authority classes:

```text
LanguageOwned
ClosedInstalledCallable
CurrentWorldSelectedCallable
TraitSelectedCallable
AssociatedSelectedCallable
ValidatedCanonicalWrapper
```

The first implementation should need only the smallest subset required by the chosen numeric site.

## 5. Guard model

A guard exists only to prove that bypassing dispatch is still equivalent to the generic path.

Guard dimensions may include:

- current/captured dispatch generation;
- selected callable identity;
- receiver behavior identity / DispatchKey when RTO-010 exists;
- operand Value tags/representation class;
- required call-environment absence or validated reusable environment;
- native catalog/runtime-intrinsic fingerprint when relevant.

A guard must **not** perform the full generic resolver. If proving the hit requires hierarchy traversal or selector decoding, the fast path has failed architecturally.

## 6. Kernel rule

Every intrinsic calls or shares the same canonical semantic kernel as the ordinary implementation.

Examples:

- Int add/mul/sub uses the same exact arithmetic helper and BigInt promotion path;
- Float arithmetic uses the same IEEE-754 host operation/helper as the canonical Number primitive;
- Float predicates use the existing Float primitive helper;
- String length/indexing uses the same representation helper used by the native primitive;
- collection length/indexing uses the existing storage primitive;
- Option tag tests use the canonical Value representation helpers.

Do not duplicate arithmetic, bounds, Unicode, hashing, or error semantics inside bytecode handlers.

Where current primitive functions mix dispatch/ABI validation with the actual kernel, first factor an internal kernel helper and make both the ordinary primitive and intrinsic handler call it.

## 7. Activation boundary

RTO-004 removes target resolution while still entering a selected callable. Runtime intrinsics go one step further for eligible operations:

```text
ordinary send:
  resolve -> activate Telos/native callable -> kernel

RTO-004 selected call:
  selected target -> activate Telos/native callable -> kernel

runtime intrinsic:
  proven target -> kernel
```

Therefore RIF and RTO-004 compose:

- use RTO-004 for exact calls that still need callable activation semantics;
- use RIF when activation itself is semantically redundant and the canonical kernel can be executed directly.

## 8. Fallback rule

The slow path is the existing semantic implementation.

For bilateral operators, the fallback is the existing LANG003 bytecode sequence, not a new intrinsic resolver.

For ordinary method-shaped intrinsics, fallback is the existing selected/direct or ordinary send path appropriate to the site's authority.

A fast-path miss is not an error and must not alter observable program state before fallback begins.

## 9. Native versus source-wrapper intrinsics

### L1 native kernel intrinsic

The exact selected callable is a canonical native primitive and exposes a reusable kernel. This is the first implementation class.

### L2 validated source wrapper

A canonical source method such as:

```telos
size -> Int = self.rawLength
```

may later be replaced by a direct structural intrinsic, but only after semantic lowering publishes a validated wrapper equivalence. Do not infer this by AST text in `telos-core`.

The proof should bind to canonical callable identity plus the body/semantic fingerprint or another durable checker-owned certificate.

### L3 protocol/algorithm specialization

Map/Set hashing, equality witnesses, and iterator stepping specialize an internal repeated protocol. These are later work because they require generic/conformance evidence and may cross callback boundaries.

## 10. Quickening

Initial RIF sites are compiler-authorized, not speculative.

Future adaptive quickening may reuse the same `RuntimeIntrinsicId` and kernel registry, but mutable quickening state is disposable VM state and is never portable semantic authority.
