# Type values at runtime: implementation draft

**Status:** Draft

**Implements:** [TDR-0096](../../decisions/accepted/0096-types-are-lazily-reified-runtime-values.md), with type-test capability as amended by [TDR-0103](../../decisions/accepted/0103-compiler-owned-type-tests-retain-testable-refinement.md)

**Normative owners:** [Type Values](../../spec/lang/typing/type-values.md), [`type.type-value`](../../spec/lang/typing/type/type.type-value.md) (T1080–T1091), [Runtime Typing Reflection](../../spec/lang/reflection/runtime-typing.md)

The type-value ontology retains `Testable<B>` as a proper refinement and adds `TypeTest<B>`
as an orthogonal trait capability. The canonical conformance is
`Testable<B> |= TypeTest<B>`; it carries no second membership relation and does not require
existential trait values.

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

`CanonicalTypeId` indexes a per-VM `TypeInternTable`. Canonical type interning is
authority-independent:

```rust
struct TypeInternTable {
    /// (pool, node) of a base-pool form -> canonical id.
    by_base: HashMap<(PoolId, TypeNodeIndex), CanonicalTypeId>,
    /// canonical fingerprint -> ids with that fingerprint (collision chain).
    by_fingerprint: HashMap<Fingerprint128, SmallVec<[CanonicalTypeId; 1]>>,
    /// id -> entry (canonical form, fingerprint, authority-neutral lazy data).
    entries: Vec<TypeInternEntry>,
}

struct TypeInternEntry {
    canonical: RuntimeTypeRef,
    fingerprint: Fingerprint128,

    // Safe to share across observation contexts:
    kind: OnceCell<RuntimeKindRef>,
    shape_skeleton: OnceCell<InternalTypeShape>,
    membership_plan: OnceCell<Option<RuntimePlanId>>,

    // Do not store an unqualified privileged public TypeShape here.
}

struct OverlayInternTable {
    /// fingerprint -> weak overlay objects (traced weakly; swept by the collector).
    by_fingerprint: HashMap<Fingerprint128, SmallVec<[WeakObjRef; 1]>>,
}
```

GC soundness: immediates refer to metadata pools that live as long as their module, so the collector need not trace them ([TDR-0047](../../decisions/accepted/0047-non-moving-mark-sweep-collector.md)). Overlay forms are ordinary heap objects. The heap has no weak-reference machinery: `Heap::collect` ([`telos-core/src/heap/mod.rs:635`](../../../telos-core/src/heap/mod.rs)) retains marked slots of a generational `SlotMap`, so a swept `ObjRef` stops resolving. The overlay intern table is therefore not a root, and the VM prunes entries whose `ObjRef` no longer resolves right after each collection.

Unloading: if modules can ever be unloaded, `TypeInternEntry` must pin its pool or be invalidated with it. Today's modules are never unloaded, so pinning by module lifetime is sufficient; record that as an invariant in the loader. An internal shape skeleton may retain non-public semantic structure, but trusted runtime code must project it through current observation authority before producing `TypeShape`. An alternative public-result cache must include every authority-relevant input in its key. `TypingContextId` is never part of canonical type identity.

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
4. `shape`, `display`, and reflective accessors build their payloads lazily from canonical data. `shape` caches only an authority-neutral skeleton in `TypeInternEntry` and projects it through current authority on every observation. Any cached public result must use an authority-complete key.

Use-site laziness: in receiver position (`List<Int>.new()`) the compiler emits a send to the origin class, as today; `LoadTypeConst` is emitted only when a type expression escapes as a value. Check in lowering: a type expression whose consumer is a send receiver, an annotation, or an `is` right side with a static plan does not materialize.

## 5. Protocol natives

All type-value natives are `native` methods on the `universe.typing` facades. Their implementations call shared algebra functions in `telos-type-meta`, so the compiler, the static evaluator, and the VM run one implementation:

| Native | Shared function |
|---|---|
| `TypeForm.kind` | kind of a canonical node |
| `TypeForm.shape` | one-level `TypeShape` builder over metadata nodes |
| `Type.|`, `Type.&` | closed union/intersection normalizer ([TDR-0088](../../decisions/accepted/0088-native-type-operations-use-closed-compiler-normalization.md)) |
| `Type.isSubtype(of:)`, `.isEquivalent(to:)` | closed-form subtype/equivalence decision |
| `SubtypeOf<B>.testable` | testability classification; returns the same type value with `Testable<B>` evidence when a complete plan exists, or `None` |
| `Testable.admits`, `.narrow` | the membership kernel ([Membership kernel](membership-kernel.md)) |
| arrow `apply` | kind-checked application typed by the arrow result; `KindError` on mismatch |
| `Meta.constructor` | declaration-level form of a class object; a generic origin's constructor value is a separate interned immediate |

The normalizer and closed subtype decision live today in `telos-semantic` over `TypeStore` (`TypeStore::union`, `types/relation.rs`), and no intersection node exists. Plan [P4](plans/P4-type-values.md) §5.3 fixes the shape: one generic algebra in `telos-type-meta::algebra` over a `TypeGraph` trait, implemented by the compiler's `TypeStore` and by the VM's runtime type arena, with the compiler's union and closed-form subtype paths delegating to it.

Each of these natives also gets a `NativeIntrinsicId` and is declared `const native` in the facade ([Static data and the `const` contract](static-data-and-const-contract.md) §5).

## 6. Capabilities

- Construction from held type values (`|`, `&`, `apply`) needs no capability check.
- `shape` checks visibility of each declaration or structural fact it would reveal. It returns only the observation permitted by the current context; an implementation must not expose a declaration identity or nested structure when that fact is not visible.
- `CONSTRUCT_TYPE_FORMS` still gates `TypingContext` construction from declaration references or symbols.
- A `Testable<B>` membership plan may be used without exposing its private structural inputs through `shape`.
- `Testable<B>` is membership evidence for the same canonical type value, not a wrapper that changes semantic type identity; attaching or discovering a plan must preserve `==`, hashing, and kind.
- Audit `display` separately: if it can reveal private declaration names, aliases, or source spelling, apply the same per-observation authority projection. Record the decision in P4.

## 7. Facade migration

| Remove | Add |
|---|---|
| `reflection/typing/kind.telos` | `typing/domain.telos` (`Kind`, `Parameter`, `BinderMode`, `BoundType`) |
| public marker classes in `reflection/typing/type-descriptor.telos` (keep `TypeDescriptor` internal) | `typing/types.telos` (`TypeForm`, `AnyForm`, `Type`, `SubtypeOf`, `Testable`, `Any`, `Never`, `TypeTest` trait, protocol, and `Testable<B> |= TypeTest<B>`) |
| — | `typing/boundary.telos` (`Boundary`), `typing/shape.telos` (`TypeShape`, `Argument`) |

Prelude exports: `Type`, `Kind`, `Any`, `Never`, `Dynamic`, `SubtypeOf`, `Testable`, `TypeTest`, `Meta`.

## 8. Tests and benchmarks

- Round trip: `const t = List<Int>`; `t == List<Int>`; `t.hash` stable across two VM runs; `t.kind == Kind::Type`.
- Share one canonical type value across at least two authority contexts. Observe its private shape with stronger authority, then with `RuntimePublic`; the latter stays redacted. Run the reverse order too. Identity, hash, kind, and membership results remain the same in both orders.
- A `Testable<B>` value can run its certified membership operation without revealing the private structure used by its plan.
- Identity across representations: an immediate `List<Int>` equals an overlay `List.apply(Int)`.
- `reify(Int) === Int` is preserved.
- Allocation bench: a loop over a compile-time type value allocates nothing (`scripts/bench.sh vm` lane with an allocation counter).
- Benchmark repeated public shape queries and alternating public/privileged queries. Canonical lookup stays O(1); the internal skeleton is built at most once, and authority changes do not cause unbounded allocation.
- GC: overlays built in a loop are collected; their intern-table entries are swept.
