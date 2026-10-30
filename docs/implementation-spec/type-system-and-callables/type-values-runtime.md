# Type values at runtime: implementation draft

**Status:** Draft  
**Implements:** [TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md)  
**Normative owners:** [Type Values](../../specs/typing/type-values.md), [`type.type-value`](../../specs/typing/type/type.type-value.md) (T1080–T1091), [Runtime Typing Reflection](../../specs/typing/runtime-reflection.md)

## 1. Current state

| Concern | Today | Location |
|---|---|---|
| Reification | nominal form returns the class object (`reify(Int) === Int`); other forms use a weak descriptor cache scoped to one `TypingContext`, producing `Object::Typing` with `TypingPayload::Descriptor { context, handle }` | [`telos-core/src/typing/reify.rs:15`](../../../telos-core/src/typing/reify.rs) |
| Runtime type handles | `RuntimeTypeRef { Base { pool, node }, Overlay(RuntimeOverlayTypeId) }`, `RuntimeKindRef`, and related refs | [`telos-core/src/typing/handle.rs:19`](../../../telos-core/src/typing/handle.rs) |
| Overlays | runtime-constructed forms | [`telos-core/src/typing/overlay.rs`](../../../telos-core/src/typing/overlay.rs), [`registry.rs`](../../../telos-core/src/typing/registry.rs) |
| Value layout | 16 bytes: `payload: u64` plus a meta word with an 8-bit tag; tags 0..=13 in use (Nil, Unit, Bool, Int, Float, Symbol, Obj, None, AdtSingleton, DataSingleton, EmptyRecord, UninitializedBinding, EmptyPack, Char) | [`telos-core/src/value/repr.rs:19`](../../../telos-core/src/value/repr.rs) |
| Facade | empty marker classes `TypeDescriptor`, `AppliedType`, `UnionType`, `TupleType`, `RecordType`, `CallableType`, `TypeLambda`, `SpecialType`, `SelfType` | [`packages/universe/src/reflection/typing/type-descriptor.telos`](../../../packages/universe/src/reflection/typing/type-descriptor.telos) |

Findings:

- Identity is canonical per context, not per VM: two contexts can produce distinct descriptors for one type. Semantic `==` must therefore never be object identity (it already is not), but per-VM interning removes the duplicate allocation.
- Tag 14 is free, and a 64-bit payload fits an interned canonical id.

## 2. Representation

| Form | Representation | Allocation |
|---|---|---|
| non-generic nominal type | the class object (`ValueTag::Obj`) | none |
| type known at compile time (base pool) | `ValueTag::TypeForm` (14), payload = `CanonicalTypeId` (u64) | none after first intern |
| type built at runtime (overlay) | heap `Object::Typing` with `TypingPayload::Overlay(RuntimeOverlayTypeId)`, hash-consed | one per distinct live form |

`CanonicalTypeId` indexes a per-VM `TypeInternTable`:

```rust
struct TypeInternTable {
    /// (pool, node) of a base-pool form -> canonical id.
    by_base: HashMap<(PoolId, TypeNodeIndex), CanonicalTypeId>,
    /// canonical fingerprint -> ids with that fingerprint (collision chain).
    by_fingerprint: HashMap<Fingerprint128, SmallVec<[CanonicalTypeId; 1]>>,
    /// id -> entry (base ref, fingerprint, lazily attached plan and shape).
    entries: Vec<TypeInternEntry>,
}

struct OverlayInternTable {
    /// fingerprint -> weak overlay objects (traced weakly; swept by the collector).
    by_fingerprint: HashMap<Fingerprint128, SmallVec<[WeakObjRef; 1]>>,
}
```

GC soundness: immediates refer to metadata pools that live as long as their module, so the collector need not trace them ([TDR-0047](../../decisions/accepted/0047-non-moving-mark-sweep-collector.md)). Overlay forms are ordinary heap objects. The heap has no weak-reference machinery: `Heap::collect` ([`telos-core/src/heap/mod.rs:635`](../../../telos-core/src/heap/mod.rs)) retains marked slots of a generational `SlotMap`, so a swept `ObjRef` stops resolving. The overlay intern table is therefore not a root, and the VM prunes entries whose `ObjRef` no longer resolves right after each collection.

Unloading: if modules can ever be unloaded, `TypeInternEntry` must pin its pool or be invalidated with it. Today's modules are never unloaded, so pinning by module lifetime is sufficient; record that as an invariant in the loader.

## 3. Equality and hashing

```text
eq(a, b):
    same tag and same payload/object  -> true
    both nominal class objects        -> identity
    otherwise                          -> fp(a) == fp(b) && structurally_equal(a, b)   // confirm on fingerprint match
hash(a) = low 64 bits of fp(a)
```

`fp` is the canonical `Fingerprint128` that already exists in metadata (`KindNodeEntry::structural_fingerprint` and the type-node equivalent). For class objects it is the declaration fingerprint, so `hash(Int)` is stable across runs.

## 4. Lazy materialization

1. Static evaluation produces `StaticValueData::Type(TypeId)`.
2. The materialization descriptor emits `TypeConstant(RuntimeTypeRef::Base { pool, node })` into the chunk constant table.
3. New bytecode `LoadTypeConst k`: on first execution, `intern(pool, node)` returns a `CanonicalTypeId` (or the class object for nominal forms), and the constant slot is patched in place (inline-cache style), so later executions are a plain constant load.
4. `shape`, `display`, and reflective accessors build their payloads lazily by id and cache them in `TypeInternEntry`.

Use-site laziness: in receiver position (`List<Int>.new()`) the compiler emits a send to the origin class, as today; `LoadTypeConst` is emitted only when a type expression escapes as a value. Check in lowering: a type expression whose consumer is a send receiver, an annotation, or an `is` right side with a static plan does not materialize.

## 5. Protocol natives

All type-value natives are `native` methods on the `universe.typing` facades. Their implementations call shared algebra functions in `telos-type-meta`, so the compiler, the static evaluator, and the VM run one implementation:

| Native | Shared function |
|---|---|
| `TypeForm.kind` | kind of a canonical node |
| `TypeForm.shape` | one-level `TypeShape` builder over metadata nodes |
| `Type.|`, `Type.&` | closed union/intersection normalizer ([TDR-0088](../../decisions/accepted/0088-native-type-operations-use-closed-compiler-normalization.md)) |
| `Type.isSubtype(of:)`, `.isEquivalent(to:)` | closed-form subtype/equivalence decision |
| `SubtypeOf<B>.testable` | testability classification; returns the interned plan wrapper as `Testable<B>`, or `None` |
| `Testable.admits`, `.narrow` | the membership kernel ([Membership kernel](membership-kernel.md)) |
| arrow `apply` | kind-checked application typed by the arrow result; `KindError` on mismatch |
| `Meta.constructor` | declaration-level form of a class object; a generic origin's constructor value is a separate interned immediate |

The normalizer and closed subtype decision live today in `telos-semantic` over `TypeStore` (`TypeStore::union`, `types/relation.rs`), and no intersection node exists. Plan [P4](plans/P4-type-values.md) §5.3 fixes the shape: one generic algebra in `telos-type-meta::algebra` over a `TypeGraph` trait, implemented by the compiler's `TypeStore` and by the VM's runtime type arena, with the compiler's union and closed-form subtype paths delegating to it.

Each of these natives also gets a `NativeIntrinsicId` and is declared `const native` in the facade ([Static data and the `const` contract](static-data-and-const-contract.md) §5).

## 6. Capabilities

- Construction from held type values (`|`, `&`, `apply`) needs no capability check.
- `shape` checks visibility of the declaration it would reveal. Without the needed grant it returns `TypeShape::Nominal(declaration)`, never private fields.
- `CONSTRUCT_TYPE_FORMS` still gates `TypingContext` construction from declaration references or symbols.

## 7. Facade migration

| Remove | Add |
|---|---|
| `reflection/typing/kind.telos` | `typing/domain.telos` (`Kind`, `Parameter`, `BinderMode`, `BoundType`) |
| public marker classes in `reflection/typing/type-descriptor.telos` (keep `TypeDescriptor` internal) | `typing/type.telos` (`TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `Testable`, `Any`, `Never`, protocol) |
| — | `typing/boundary.telos` (`Boundary`), `typing/shape.telos` (`TypeShape`, `Argument`) |

Prelude exports: `Type`, `Kind`, `Any`, `Never`, `Dynamic`, `SubtypeOf`, `Testable`, `Meta`.

## 8. Tests and benchmarks

- Round trip: `const t = List<Int>`; `t == List<Int>`; `t.hash` stable across two VM runs; `t.kind == Kind::Type`.
- Identity across representations: an immediate `List<Int>` equals an overlay `List.apply(Int)`.
- `reify(Int) === Int` is preserved.
- Allocation bench: a loop over a compile-time type value allocates nothing (`scripts/bench.sh vm` lane with an allocation counter).
- GC: overlays built in a loop are collected; their intern-table entries are swept.
