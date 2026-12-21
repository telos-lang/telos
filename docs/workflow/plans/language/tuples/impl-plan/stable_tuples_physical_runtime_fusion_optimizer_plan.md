# Stable Tuples Physical Runtime, Reflection Fusion & Product Optimizer — Patch-Grade Implementation Plan

**Baseline Revision:** `feat/const-data` (`d839d843e`)  
**Specification Coverage:** Specs 14–18, 21–23, 36–39, 42; Impl-Specs 06–07  
**Role Authority:** Full architectural authority across runtime physical carriers, heap/arena layouts, static-value interning, invocation/rest windows, dynamic dispatch, lazy metadata & reflection fusion, product optimization, direct native surfaces, and P01–P13 physical qualification.

---

## 1. Goal & Executive Architecture

This plan delivers the complete physical runtime, compiler product-optimization layer, reflection-fusion pipeline, static canonical tuple interning, and P01–P13 physical qualification harness required to graduate Stable Tuples in Telos without representation leaks, GC rooting hazards, O(N²) slicing traps, or observer-induced release regressions.

Across five tightly coupled subsystems, this architecture establishes one unified rule: **every Tuple operation executes at the minimal physical representation authorized by semantic proofs**, while preserving 100% observational parity across `Unit`, dense `TupleObject`, root-relative `TupleSliceObject`, lazy `MetadataTupleObject`, frame-local `ActiveRestWindow`, and static `StaticValueStore` views.

```mermaid
flowchart TD
    subgraph Semantic["Semantic & Static Value Layer (telos-semantic)"]
        SVS["StaticValueStore: TupleRoot / TupleSlice + 4B StaticValueId + Mersenne61 Visible Interner"]
        RIR["RuntimeIntrinsicRegistry: Direct Public Tuple Natives + Zero-Rot Catalog Validation"]
    end

    subgraph Compiler["Product Optimizer & Lowering (telos-core/compiler)"]
        PO["ProductPlanner: Fixed O-A01..O-A04 + ProjectionPlan + ProductOperationPlan"]
        RP["RestExecutionPlan: DirectLeafCount / VirtualWindow"]
        RF["Reflection Fusion: ReflectTupleCount / ReflectTupleLookup"]
    end

    subgraph Runtime["Physical VM Runtime (telos-core/heap, product, vm)"]
        OBJ["Compact 48B Object Arena: Tuple(32B) | TupleSlice(24B) | MetadataTuple(16B) | Box<Family>"]
        VIEW["Checked BorrowedTupleView + StableTupleSource + Shape Binary Search (L >= 12)"]
        RW["Pinned-Stack ActiveRestWindow + SmallLabelSlice(24B) + VirtualRestForwardDirect"]
        DSC["Bounded DynamicSelectorCache + Direct InvocationLayout (P08 & P09 Zero Round-Trip)"]
        META["Arc<MetadataSequenceBacking> + GC-Weak metadata_element_cache"]
        P13["Sealed CompletedArguments + TempRootGuard + from_two_lanes + all_value_layouts[17]"]
    end

    subgraph Qual["Qualification & Telemetry (Spec 42)"]
        CTR["#[cfg(feature = runtime-counters)] TuplePhysicalCounters"]
        WIT["P01-P13 Positive Witnesses + Negative Controls + Forced-GC & Release Benchmarks"]
    end

    RIR --> PO
    PO --> RP
    PO --> RF
    PO --> OBJ
    RP --> RW
    RW --> DSC
    RF --> META
    P13 --> OBJ
    OBJ --> VIEW
    META --> VIEW
    VIEW --> CTR
    RW --> CTR
    META --> CTR
    P13 --> CTR
    CTR --> WIT
```

---

## 2. Full Architectural Authority Rulings & Explicit Spec Overrides

Every ruling below supersedes or hardens existing draft specifications or live `feat/const-data` code where live-tree inspection proved a strictly superior memory, cache, GC, or semantic soundness design.

| # | Spec / Live Baseline | Authoritative Ruling (Override) | Memory / Cache / GC / Soundness Proof |
| --- | --- | --- | --- |
| **R1** | Spec 14 suggests `Object::TupleView(Box<TupleViewObject>)` to guard arena slot size; live `Object::Family(FamilyObject)` is unboxed (~128 B), bloating every arena slot in the VM; `Object::Pack(Box<PackObject>)` & `ValueTag::EmptyPack` remain live. | **Keep `Object::Tuple(TupleObject)` (32 B), `Object::TupleSlice(TupleSliceObject)` (24 B), and `Object::MetadataTuple(MetadataTupleObject)` (16 B) UNBOXED inline. Box `Object::Family(Box<FamilyObject>)`. Delete `Object::Pack(Box<PackObject>)` and `ValueTag::EmptyPack`.** Enforce `const _: () = assert!(size_of::<Object>() <= 48);`. | Boxing a 16–24 B view adds `malloc`/`free` + L1 cache miss on every O(1) slice/read while saving 0 B in `Object` (already dominated by `RangeObject` = 40 B and `TupleObject` = 32 B). Boxing `FamilyObject` shrinks `size_of::<Object>()` by >2.5× across the entire VM arena (~136 B -> 48 B), improving cache density for all heap objects. |
| **R2** | Live [store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs#L171-L185) interns `StaticTupleData` by `(backing_id, start, len)` (breaking `exact((10, 20, 30)[1..3]) <: exact((20, 30))` at [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301)), stores 16-byte `StaticValueRef` elements (4× bloat), attaches 20 B range fields to unsliced roots, and retains `StaticPack*`. | **Replace with Content-Addressed Backing-Shared Interning:** store 4-byte `StaticValueId` elements inside `Arc<StaticTupleBacking>` (4× denser), split `StaticValueData::TupleRoot(StaticTupleBackingId)` (4 B, 0 range tax) vs `StaticValueData::TupleSlice(StaticTupleSliceId)` (paid only by slices), attach a lazy `OnceLock<Box<TuplePrefixHashes>>` (Mersenne61 polynomial rolling hash, 0 B until first slice) to `StaticTupleBacking`, and intern ALL roots and slices through `tuple_visible_interner` keyed by canonical 64-bit visible content hash + verified by exact `&[StaticValueId]`/`&[StaticSymbolId]` slice equality. Delete `StaticPack*`. | Resolves BOTH cross-domain invariants simultaneously: (1) `exact((10, 20, 30)[1..3]) == exact((20, 30))` in O(1) via `StaticValueId` identity in [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1296) regardless of construction order; (2) slicing an `N`-element static Tuple `N` times takes O(N) total time (1 prefix build + `N` O(1) hash queries) and O(N) total memory (0 element copies, P12); (3) cuts element storage from 16 B -> 4 B per element (saving 24 KB on `N = 2048`). |
| **R3** | Live `try_elide_virtual_rest_count` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L520-L579)) scrapes raw bytecode & selector string names (`"size"`), conflates Split slots/counts, and miscomputes Complete slot when `fixed_labels > 0`. | **Delete `try_elide_virtual_rest_count` completely.** Replace with compiler-authenticated `Chunk::rest_plan` (`DirectLeafCount` proved by canonical `RuntimeIntrinsicOperation` + `VirtualWindow`) backed by **zero-heap-allocation pinned-stack `ActiveRestWindow`** (per-fiber `Vec<ActiveRestWindow>`, single 4-byte `Option<NonZeroU32>` on `Copy` `CallFrame`) + 5 validated `VirtualRest*` opcodes including `VirtualRestForwardDirect`. | Eliminates all 3 live soundness bugs, adds 0 B / 0-cycle runtime tax on non-rest calls, uses zero raw pointers (`usize` offsets immune to `Vec<Value>` reallocation), gives automatic GC rooting via `fiber.stack` + O(1) fiber-switch safety + stack-overlap immunity, and delivers true 0-allocation count, fixed slot, immediate, and loop-repeated forwarding (P08). |
| **R4** | Live `MetadataTupleObject { sequence_id: u32, start, len }` + `VM::metadata_sequences: Vec<MetadataSequencePlans>` leaks forever, deep-clones `DescriptorPlan` trees per element read, hardcodes `pools().first()`, fails across **12 live VM/membership/primitive/capture/render operations**, holds unrooted `lhs_vals` across allocating `materialize_metadata_tuple_all(rhs)` at [exactness.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/exactness.rs#L207-L225), and allocates carriers on P10 count. | **Replace `sequence_id` with inline `Arc<MetadataSequenceBacking>` in 16-byte `MetadataTupleObject`.** Add `CommittedPoolTypeArgs` (4 B `TypeNodeId`s, zero `DescriptorPlan` build at acquisition), explicit `MetadataPoolId` + traced `Option<ObjRef>` `viewer_module`, GC-weak `VM::metadata_element_cache` swept post-mark, compiler-authenticated `ReflectTupleCount` / `ReflectTupleLookup` (0-carrier P10, subset-k P11), and **close ALL 12 broken sites + `exactness.rs:208` GC rooting bug** through `StableTupleSource` + `TempRootGuard` + read-only `&VM` rendering. | Fixes permanent `metadata_sequences` leak, fixes cross-pool imported-type bug, fixes use-after-GC heap corruption in `exactness.rs:208`, enforces Spec 22's zero-retention GC law, replaces `(<metadata-tuple len=...>)` carrier leakage, cuts read cost to 1 atomic `Arc::clone`, and achieves 0-carrier P10 and exact-k P11. |
| **R5** | Live `TupleProductShape::new` does O(L²) label checking, unchecked `u32` casts/adds, and O(L) linear scan for dynamic Symbol lookup. | **Replace with checked `try_new` / `try_new_trusted_unique` (P13), and for `labels.len() >= 12` attach a compact sorted `Box<[(Symbol, u32)]>` binary-search table on `TupleProductShape`.** Never build per-value maps or reorder visible `labels`. | Eliminates O(L²) construction DoS and unchecked overflows, avoids `HashMap`/SipHash memory overhead, shares one cache-dense O(log L) table across all roots and slices of that shape, validated against visible `[lab_start .. lab_start + lab_len)`. |
| **R6** | Live `product_opt.rs` has baseline defects O-A01..O-A04 (double-offset nesting bug, silent `.unwrap_or(0)` at [expr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/expr.rs#L1955), `Disabled` ephemeral bypass, missing `GetTupleSlot` & `source_to_logical`, unguarded represented `Data` children). | **Fix O-A01..O-A04 atomically** (strict child-local offsets, `validate_invariants`, unified `ProjectionPlan`, strict `Disabled` gating, `source_to_logical`, `has_represented_storage` guard) and unify scalar/rest/reflection plans into `ProductOperationPlan` inside `product_opt.rs` (keeping bounded lexical pass). | Closes every confirmed memory-corruption and wrong-value optimizer defect before widening scalar replacement and producer-consumer fusion (P03/P04/P05). |
| **R7** | Live `FinishTuplePack` zips labels/values into transient `Vec<(Symbol, Value)>`, leaves values unrooted across `take_parts` -> `finish_tuple`, re-validates duplicates, and allocates `ProductLayoutSpec` per call; live `BuildStaticTuple` pops into a `Vec` and reverses it. | **Introduce irreversible single-use `CompletedArguments` token, RAII `TempRootGuard`, single-pass `ProductStorage::from_two_lanes`, and O(1) `ProductLayoutRegistry::all_value_layouts: [Option<ProductLayoutId>; 17]` cache (P13).** Encode `BuildStaticTuple` directly from `&vm.stack[base..base+count]` in place (0 `Vec`, 0 `reverse`, stack-rooted across `materialize_exact_type`). | Eliminates live GC unrooted-window hazard, eliminates zipped `Vec` + label re-split + duplicate re-check + `ProductLayout` map lookup for arities 0..=16, and eliminates `BuildStaticTuple` scratch `Vec` allocation. |
| **R8** | Live [tuple.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos#L58-L128) hides `rawSize`/`rawPositionalSize`/`rawLabelAt`/`rawPositionals`/`rawLabeled` behind Telos wrappers (requiring wrapper certification for `size`, leaving `positionalSize`/`labeledSize` uncertified, leaving `TupleLabeledSize` unwired, and lacking `TupleAt`); [runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L579) hardcodes `== 51`; `VM` holds always-on counters outside `runtime-counters`. | **Promote `size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, and `labelAt(_)` directly to public `native` methods on `Tuple`** (removing `raw*` wrappers and removing Tuple from `wrapper_delegate_binding` / `runtime_intrinsic_wrapper_target`). Wire `TupleLabeledSize` and `TupleAt` (`Tuple::at(Int)`). Update [patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L627-L1167) and [invariants.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/tests/core/object_model/invariants.rs#L1169-L1174). **Replace magic `== 51` with derived catalog-count validation (zero-rot Ticket 21).** Consolidate all physical counters under `#[cfg(feature = "runtime-counters")] TuplePhysicalCounters`. | Eliminates redundant wrapper frames and Tuple wrapper-certification machinery completely; gives direct canonical `RuntimeIntrinsicRegistry` hits for `size`, `positionalSize`, `labeledSize`, `labelAt(_)`, and `at(_)` (P05/P07); prevents silent bootstrap degradation when intrinsics change; guarantees zero instrumentation overhead in release builds. |
| **R9** | Live `InvokePack` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6553-L6589)) encodes `(base, kind, pos, labels)` into a heap `String` via `dynamic_pack_selector` only for `invoke_dynamic_selector` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L398-L409)) to immediately re-decode that `String` into `InvocationLayout` (allocating `Box<[Symbol]>`). | **Unify `SmallLabelSlice` (24 B: `Empty \| Inline([Symbol; 4], u8) \| Heap(Arc<[Symbol]>)`) across `InvocationLayout`, `ActiveRestWindow`, and `DynamicSelectorKey`. Add a bounded `VM::dynamic_selector_cache` (max 2048 entries) + direct `dispatch_selector_window_as_at_site` path shared by `InvokePack`, `InvokeSubscriptSetPack`, `SuperSendPack` (P09), and `VirtualRestForwardDirect` (P08).** | Eliminates the encode-`String` -> intern -> decode-`String` -> `Box<[Symbol]>` round trip completely on every dynamic send and forwarded rest call. For `<= 4` labels on cache hit, both `DynamicSelectorKey` lookup and `InvocationLayout` construction perform **0 heap allocations** (making P08 loop forwarding truly 0 bytes/iteration end-to-end). |

---

## 3. Concrete Data Structures, Memory Layouts, & Algorithms

### Domain 1: Physical Carriers, Checked Views, & Canonical Static Tuple Interning (Specs 14–16, P01/P06/P07/P12)

#### 1.1 Heap `Object` & Carrier Byte Layouts (`telos-core/src/heap/object.rs`, `tuple.rs`)

| Struct / Enum | Exact Fields | Size | Alignment | Notes |
| --- | --- | --- | --- | --- |
| `TupleObject` | `descriptor: RuntimeAnonymousProductDescriptorId` (4 B) + `storage: ProductStorage` (layout 4 B + `ProductWords` 24 B) | **32 B** | 8 B | Unboxed inline; 0 range fields (P06 compact-root invariant). |
| `TupleSliceObject` | `root: ObjRef` (8 B) + `ranges: TupleRanges` (`4 × u32` = 16 B) | **24 B** | 8 B | Unboxed inline; `root` is ALWAYS ultimate dense `TupleObject` (depth = 1, no view chains). |
| `MetadataTupleObject` | `backing: Arc<MetadataSequenceBacking>` (8 B) + `start: u32` (4 B) + `len: u32` (4 B) | **16 B** | 8 B | Unboxed inline; auto-reclaimed on GC sweep via `Arc::drop` (no VM `Vec` leak). |
| `Object::Family` | `Box<FamilyObject>` (8 B) | **8 B** | 8 B | Boxed to stop ~128 B `FamilyObject` from inflating every heap slot. |
| `Object` (enum) | 8 B discriminant + max inline payload (`RangeObject` = 40 B) | **≤ 48 B** | 8 B | Compile-time `const_assert!` guards in `heap/object.rs`. |

```rust
// telos-core/src/heap/tuple.rs

#[derive(Debug, Clone, PartialEq)]
pub struct TupleObject {
    descriptor: RuntimeAnonymousProductDescriptorId,
    storage: ProductStorage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TupleRanges {
    pub pos_start: u32,
    pub pos_len: u32,
    pub lab_start: u32,
    pub lab_len: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TupleSliceObject {
    root: super::ObjRef, // ALWAYS ultimate dense TupleObject
    ranges: TupleRanges,
}

#[derive(Debug, Clone)]
pub struct MetadataTupleObject {
    pub backing: std::sync::Arc<crate::typing::descriptor_materialize::MetadataSequenceBacking>,
    pub start: u32,
    pub len: u32,
}

// Compile-time layout proofs in telos-core/src/heap/object.rs:
const _: () = assert!(std::mem::size_of::<TupleObject>() == 32);
const _: () = assert!(std::mem::size_of::<TupleSliceObject>() == 24);
const _: () = assert!(std::mem::size_of::<MetadataTupleObject>() == 16);
const _: () = assert!(std::mem::size_of::<Object>() <= 48);
```

- **Pack Retirement:** Delete `Object::Pack(Box<PackObject>)`, `ValueTag::EmptyPack = 12`, `Value::empty_pack()`, `Value::is_empty_pack()`, `telos-core/src/heap/pack.rs`, `telos-core/src/primitive/pack.rs`, `PackProductShape`, `AnonymousProductKind::Pack`, `PackView`, and `ProductSeqView`. Any legacy artifact deserializer encountering a retired Pack constant decodes to canonical `Unit` / `Tuple`.

#### 1.2 Canonical Content-Addressed Backing-Shared Static Tuples (`telos-semantic/src/static_value/store.rs`)

**Adjudication of `relation.rs:1295` vs P12:**  
Live `StaticValueStore` interns views by `(backing_id, pos_start, pos_len, lab_start, lab_len)`. Because [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295-L1301) checks `(TypeData::Exact(a), TypeData::Exact(b)) => a == b`, slicing `(10, 20, 30)[1..3]` produces a different `StaticValueId` than `(20, 30)`, breaking `exact((10, 20, 30)[1..3]) <: exact((20, 30))`, `TypeId` deduplication, `Union` simplification, and generic specialization caching. Simultaneously, storing `Box<[StaticValueRef]>` (16 B/elem) instead of `Box<[StaticValueId]>` (4 B/elem) wastes 4× memory since `check_children` already guarantees same-store membership.

**Authoritative Solution (R2):** Combine **4-byte `StaticValueId` backing storage**, **zero-range-tax `TupleRoot` vs `TupleSlice`**, and **O(1) Mersenne61 rolling visible-content hashing** so BOTH roots and slices intern into one canonical visible-content table!

```rust
// telos-semantic/src/static_value/store.rs

const MERSENNE61: u64 = (1u64 << 61) - 1;
const ROLLING_BASE: u64 = 0x1337_BEEF_CAFE_BABD & MERSENNE61; // fixed deterministic odd base

#[inline]
const fn mul_mod_m61(a: u64, b: u64) -> u64 {
    let prod = (a as u128) * (b as u128);
    let lo = (prod as u64) & MERSENNE61;
    let hi = (prod >> 61) as u64;
    let sum = lo + hi;
    if sum >= MERSENNE61 { sum - MERSENNE61 } else { sum }
}

#[inline]
const fn add_mod_m61(a: u64, b: u64) -> u64 {
    let sum = a + b;
    if sum >= MERSENNE61 { sum - MERSENNE61 } else { sum }
}

#[inline]
const fn sub_mod_m61(a: u64, b: u64) -> u64 {
    if a >= b { a - b } else { MERSENNE61 - (b - a) }
}

#[inline]
const fn pow_mod_m61(mut base: u64, mut exp: u32) -> u64 {
    let mut acc = 1u64;
    while exp > 0 {
        if (exp & 1) != 0 {
            acc = mul_mod_m61(acc, base);
        }
        base = mul_mod_m61(base, base);
        exp >>= 1;
    }
    acc
}

#[inline]
const fn mix_id_m61(raw: u32) -> u64 {
    // Deterministic platform-independent SplitMix64 bijective mixer masked into [0, 2^61 - 1).
    let mut z = (raw as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let mixed = (z ^ (z >> 31)) & MERSENNE61;
    if mixed == MERSENNE61 { 0 } else { mixed }
}

#[inline]
const fn combine_visible_tuple_hash(
    pos_len: u32,
    lab_len: u32,
    h_pos: u64,
    h_labels: u64,
    h_lab_vals: u64,
) -> u64 {
    let mut h = ((pos_len as u64) << 32) | (lab_len as u64);
    h = h.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ h_pos;
    h = h.rotate_left(19).wrapping_mul(0xBF58_476D_1CE4_E5B9) ^ h_labels;
    h = h.rotate_left(23).wrapping_mul(0x94D0_49BB_1331_11EB) ^ h_lab_vals;
    h ^ (h >> 31)
}

/// Allocated lazily ONLY on the first slice taken from a `StaticTupleBacking` (0 B for unsliced roots).
#[derive(Debug)]
pub(crate) struct TuplePrefixHashes {
    pos_prefix: Box<[u64]>,      // len = positionals.len() + 1; P[0] = 0, P[i+1] = (P[i]*B + mix(pos[i])) mod M61
    label_prefix: Box<[u64]>,    // len = labels.len() + 1
    lab_val_prefix: Box<[u64]>,  // len = labeled_values.len() + 1
}

impl TuplePrefixHashes {
    fn build(pos: &[StaticValueId], labels: &[StaticSymbolId], lab_vals: &[StaticValueId]) -> Box<Self> {
        let build_lane = |raws: impl ExactSizeIterator<Item = u32>| -> Box<[u64]> {
            let mut out = Vec::with_capacity(raws.len() + 1);
            out.push(0);
            let mut acc = 0u64;
            for raw in raws {
                acc = add_mod_m61(mul_mod_m61(acc, ROLLING_BASE), mix_id_m61(raw));
                out.push(acc);
            }
            out.into_boxed_slice()
        };
        Box::new(Self {
            pos_prefix: build_lane(pos.iter().map(|id| id.0)),
            label_prefix: build_lane(labels.iter().map(|id| id.0)),
            lab_val_prefix: build_lane(lab_vals.iter().map(|id| id.0)),
        })
    }

    #[inline]
    fn sub_hash(prefix: &[u64], start: u32, len: u32) -> u64 {
        if len == 0 {
            return 0;
        }
        let s = start as usize;
        let e = s + len as usize;
        sub_mod_m61(prefix[e], mul_mod_m61(prefix[s], pow_mod_m61(ROLLING_BASE, len)))
    }
}

/// Dense 4-byte-per-element backing stored behind `Arc` for O(1) snapshot sharing.
#[derive(Debug)]
pub struct StaticTupleBacking {
    pub positionals: Box<[StaticValueId]>,     // 4 B/elem (4× smaller than 16 B StaticValueRef!)
    pub labels: Box<[StaticSymbolId]>,         // 4 B/label
    pub labeled_values: Box<[StaticValueId]>,  // 4 B/elem (4× smaller!)
    pub root_visible_hash: u64,                // O(1) full-backing visible hash computed on creation
    prefix_hashes: std::sync::OnceLock<Box<TuplePrefixHashes>>, // 0 heap bytes unless sliced!
}

impl StaticTupleBacking {
    #[inline]
    pub fn slice_visible_hash(&self, ps: u32, pl: u32, ls: u32, ll: u32) -> u64 {
        if ps == 0 && pl as usize == self.positionals.len() && ls == 0 && ll as usize == self.labels.len() {
            return self.root_visible_hash;
        }
        let pref = self.prefix_hashes.get_or_init(|| {
            TuplePrefixHashes::build(&self.positionals, &self.labels, &self.labeled_values)
        });
        combine_visible_tuple_hash(
            pl,
            ll,
            TuplePrefixHashes::sub_hash(&pref.pos_prefix, ps, pl),
            TuplePrefixHashes::sub_hash(&pref.label_prefix, ls, ll),
            TuplePrefixHashes::sub_hash(&pref.lab_val_prefix, ls, ll),
        )
    }
}

/// Allocated ONLY for sub-slices; unsliced roots use `StaticValueData::TupleRoot(backing_id)` (4 B!).
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct StaticTupleSliceData {
    pub backing: StaticTupleBackingId,
    pub positional_start: u32,
    pub positional_len: u32,
    pub labeled_start: u32,
    pub labeled_len: u32,
    pub visible_hash: u64,
}
```

**Canonical Identity & Complexity Proof:**
1. **Algebraic Hash Equivalence:** For any subrange `[start..end)` of length $k = \text{end} - \text{start}$, $P[\text{end}] \equiv P[\text{start}] \cdot B^k + \sum_{i=0}^{k-1} m(x_{\text{start}+i}) B^{k-1-i} \pmod{2^{61}-1}$. Thus `TuplePrefixHashes::sub_hash` produces the **bit-exact same 64-bit `visible_hash`** as computing the root hash directly over `[x[start], ..., x[end-1]]`.
2. **Order-Independent Canonical Interning:** Both `intern_tuple_lanes` and `intern_tuple_slice` probe `tuple_visible_interner: LazyHashMap<u64, SmallVec<[StaticValueId; 1]>>` (and `FrozenStaticValuePrefix::tuple_by_visible_hash: Box<[(u64, StaticValueId)]>` sorted by `(u64, StaticValueId)`):
   - On hash hit, compare exact visible slices `(&[StaticValueId], &[StaticSymbolId], &[StaticValueId])` (3 tight `memcmp` calls). If equal, **return the existing `StaticValueId` immediately** (0 new backing, 0 new slice!).
   - On miss:
     - `intern_tuple_lanes` allocates `Arc<StaticTupleBacking>` and interns `StaticValueData::TupleRoot(backing_id)` (4 B, 0 range tax).
     - `intern_tuple_slice` allocates 28 B `StaticTupleSliceData` referencing the existing `StaticTupleBackingId` (0 element copies!) and interns `StaticValueData::TupleSlice(slice_id)`.
   - **Result:** Whether `(20, 30)` is created before `(10, 20, 30)[1..3]`, or after it, or compared against `(99, 20, 30, 88)[1..3]`, ALL resolve to the **exact same `StaticValueRef`**, so `relation.rs:1296` (`sub_val == sup_val`) proves `exact((10, 20, 30)[1..3]) <: exact((20, 30))` in **O(1)**!
3. **P12 Scaling Proof:** Slicing a 2048-element static Tuple 2048 times (`t[1..N]`, `t[2..N]`, ..., `t[N-1..N]`) performs ONE O(N) prefix-hash build on the first slice, followed by 2047 O(1) hash probes + 28 B slice allocations — **O(N) total time, O(N) total memory, 0 element copies**.
4. **Artifact Determinism (`telos-semantic/src/artifact/{export,import}.rs`):** Because `MERSENNE61`, `ROLLING_BASE`, and `mix_id_m61` are 100% platform/endian-independent, `FrozenStaticValuePrefix` rebuilds or loads `tuple_by_visible_hash` deterministically. Export emits reachable `StaticTupleBacking`s (using 4-byte `StaticValueId`s) and `StaticTupleSliceData`s (preserving backing sharing across slices).

#### 1.3 Checked Representation-Neutral Observation & Shared Shape Lookup (`telos-core/src/product/view.rs`, `shape.rs`)

Eliminate silent `.ok()`/`filter_map` truncation and O(L²) shape creation:

```rust
// telos-core/src/product/shape.rs
const SHAPE_LABEL_BINARY_SEARCH_THRESHOLD: usize = 12;

#[derive(Clone, Debug)]
pub struct TupleProductShape {
    pub positional_len: u32,
    pub labels: Box<[Symbol]>,
    /// Present iff `labels.len() >= 12`. Sorted by `Symbol.0` -> root label index.
    /// Excluded from `PartialEq`/`Hash` (purely derived from `labels`).
    label_lookup: Option<Box<[(Symbol, u32)]>>,
}

impl TupleProductShape {
    /// Checked shape constructor: validates u32 capacity, overflow, and uniqueness in
    /// O(L) for small shapes and O(L log L) via the sorted index for L >= 12 (fixes O(L²) loop).
    pub fn try_new(positional_len: u32, labels: Box<[Symbol]>) -> Result<Self, ProductBuildError> { ... }

    /// Trusted-unique constructor for P13 `CompletedArguments` (skips duplicate re-check in release;
    /// still validates u32 overflow and builds sorted lookup iff `labels.len() >= 12`).
    pub fn try_new_trusted_unique(positional_len: u32, labels: Box<[Symbol]>) -> Result<Self, ProductBuildError> { ... }

    #[inline]
    pub fn lookup_label_index(&self, label: Symbol) -> Option<u32> {
        if let Some(sorted) = self.label_lookup.as_deref() {
            sorted.binary_search_by_key(&label, |(sym, _)| *sym).ok().map(|i| sorted[i].1)
        } else {
            self.labels.iter().position(|&s| s == label).map(|i| i as u32)
        }
    }
}
```

```rust
// telos-core/src/product/view.rs
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TupleSlotCoordinate {
    Positional(u32),
    Labeled(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TupleReadError {
    NotTuple,
    CoordinateOutsideVisibleRange,
    InvalidBacking,
    StorageFailure(&'static str),
}

/// Non-reentrant zero-allocation borrow over Unit / dense TupleObject / TupleSliceObject.
pub struct BorrowedTupleView<'a> {
    root_id: Option<ObjRef>, // None iff Unit
    object: Option<&'a TupleObject>,
    shape: Option<&'a TupleProductShape>,
    layout: Option<&'a ProductLayout>,
    ranges: TupleRanges,
}

impl<'a> BorrowedTupleView<'a> {
    #[inline]
    pub fn total_len(&self) -> Result<u32, TupleReadError> {
        self.ranges.pos_len.checked_add(self.ranges.lab_len).ok_or(TupleReadError::InvalidBacking)
    }

    #[inline]
    pub fn load_slot_checked(&self, slot: TupleSlotCoordinate) -> Result<Value, TupleReadError> {
        let (object, shape, layout) = match (self.object, self.shape, self.layout) {
            (Some(o), Some(s), Some(l)) => (o, s, l),
            _ => return Err(TupleReadError::CoordinateOutsideVisibleRange),
        };
        let root_logical = match slot {
            TupleSlotCoordinate::Positional(i) => {
                if i >= self.ranges.pos_len { return Err(TupleReadError::CoordinateOutsideVisibleRange); }
                self.ranges.pos_start.checked_add(i).ok_or(TupleReadError::InvalidBacking)?
            }
            TupleSlotCoordinate::Labeled(i) => {
                if i >= self.ranges.lab_len { return Err(TupleReadError::CoordinateOutsideVisibleRange); }
                let root_lab = self.ranges.lab_start.checked_add(i).ok_or(TupleReadError::InvalidBacking)?;
                shape.positional_len.checked_add(root_lab).ok_or(TupleReadError::InvalidBacking)?
            }
        };
        object.storage().load_component(layout, root_logical).map_err(TupleReadError::StorageFailure)
    }

    #[inline]
    pub fn find_label_offset(&self, label: Symbol) -> Option<u32> {
        let shape = self.shape?;
        let start = self.ranges.lab_start;
        let end = start.checked_add(self.ranges.lab_len)?;
        let root_idx = shape.lookup_label_index(label)?;
        (root_idx >= start && root_idx < end).then(|| root_idx - start)
    }
}

/// Representation-neutral owned handle for ALL reentrant operations (`exactness`, `membership`,
/// `==`, `hash`, expansion, `TypeTestAnyOf`, `Function::call(with:)`, `capture_product`).
/// Captures coordinates without holding `&Heap`, then streams elements safely under `&mut VM`.
#[derive(Clone)]
pub enum StableTupleSource {
    Unit,
    RootOrSlice { root: ObjRef, ranges: TupleRanges },
    Metadata { backing: std::sync::Arc<MetadataSequenceBacking>, start: u32, len: u32 },
}
```

#### 1.4 Unified O(1) Slicing, Lane Projections, Strict Index Normalization, & Deferred Visible Type (`product/mod.rs`, `primitive/tuple.rs`, `primitive/index.rs`, `typing/reify.rs`)

1. **Unified O(1) `slice_tuple_half_open(vm, receiver, start: u32, end: u32)`** (used by `[_ range: Range]`, `rawSlice(_,_)`, `positionals`, `labeled`):
   - **Validate receiver & bounds FIRST** before any `start == end => Unit` short-circuit.
   - For `MetadataTupleObject { backing, start: base, len }`: validate `start <= end <= len`; `start == end => Unit`; `start == 0 && end == len => receiver`; else allocate 16-B `MetadataTupleObject { backing: Arc::clone(&backing), start: base + start, len: end - start }` (**0 reifications**).
   - For `Unit` / `TupleObject` / `TupleSliceObject`: extract `(ultimate_root, old_ranges, root_pos_len, root_lab_len)`, validate `start <= end <= old_pos + old_lab`, compute checked `pa = start.min(P)`, `pb = end.min(P)`, `la = start.saturating_sub(P)`, `lb = end.saturating_sub(P)`, verify against ultimate root bounds, and allocate 24-B `TupleSliceObject { root: ultimate_root, ranges }` (**depth = 1, 0 element copies, 0 runtime type work**).
2. **Unified O(1) `project_tuple_lane(vm, receiver, lane)`:**
   - `Tuple::positionals`: `Unit => Unit`; `MetadataTuple => receiver` (**0 reifications, 0 allocs** — fixes live eager materialization bug!); `Tuple`/`TupleSlice`: `P == 0 => Unit`, `L == 0 => receiver`, else 24-B `TupleSliceObject` over `[pos_start..pos_end, 0..0]`.
   - `Tuple::labeled`: `Unit | MetadataTuple => Unit`; `Tuple`/`TupleSlice`: `L == 0 => Unit`, `P == 0 => receiver`, else 24-B `TupleSliceObject` over `[0..0, lab_start..lab_end]`.
3. **Strict Index & `labelAt` Normalization:**
   - `normalize_tuple_int_key(heap, value, len: u32)`: accepts ONLY immediate `Int` or heap `LargeInt` (rejects `Float` with `RuntimeError::Type`). Uses `BigInt::to_i64()` and `i128` addition for end-relative negative indices (preventing `i64::MIN` overflow and handling non-canonical `LargeInt`).
   - `Tuple::labelAt(_)` (`tuple_label_at` / `tuple_label_at_immediate_kernel`): **strict non-negative `0 <= idx < lab_len`** (NO negative end-relative normalization, NO `Float`), throwing `IndexError("Tuple label index out of range")` on negative or out-of-range indices and on any `MetadataTuple` (0 reifications!).
4. **Deferred Visible Runtime Type Authority (`telos-core/src/typing/reify.rs`):**
   - Zero work during `TupleSliceObject` creation (P06).
   - On demand inside `reconstruct_tuple_runtime_type`:
     1. Check `vm.heap.retained_runtime_type(id)` (O(1) cache hit).
     2. For `TupleObject`: return `descriptor.exact_type` directly when `Some(exact)` (fixes live omission).
     3. For `TupleSliceObject`: inspect `root_descriptor.exact_type`. When `Some(root_ty)` resolves to a closed `Tuple` node in base pool or overlay, **slice its visible element type entries `[pos_start..pos_end] ++ [root_pos + lab_start .. root_pos + lab_end]`** directly into an overlay `RuntimeOverlayTypeNode::Tuple` — preserving declared types (e.g., `(Any, name: Any)` sliced stays `(name: Any)`, never narrowed to `(name: String)` and never exposing hidden root slots!).
     4. Fall back to visible-element `runtime_type_of_value` only when `root_descriptor.exact_type` is `None`, then cache via `vm.retain_value_runtime_type`.
     5. For `MetadataTupleObject`: derive visible positional tuple type from `backing.element_runtime_type(vm)` × `meta.len` (**0 element value reifications**!).

---

### Domain 2: Pinned-Stack Virtual Rest Windows & Zero-Round-Trip Dynamic Dispatch (Specs 17–18, P02/P08/P09)

#### 2.1 Shared 24-Byte `SmallLabelSlice` & Zero-String-Round-Trip `DynamicSelectorCache` (R9)

Unify label storage across `InvocationLayout`, `ActiveRestWindow`, and `DynamicSelectorKey` inside `telos-core/src/method/object.rs`:

```rust
// telos-core/src/method/object.rs

/// Zero-heap-allocation label sequence for 0..=4 labels (99%+ of calls/rest windows);
/// shared Arc<[Symbol]> only when > 4 labels. Size: 24 B, align: 8 B.
#[derive(Clone, Debug, Eq)]
pub enum SmallLabelSlice {
    Empty,
    Inline { len: u8, syms: [Symbol; 4] },
    Heap(std::sync::Arc<[Symbol]>),
}

impl SmallLabelSlice {
    #[inline]
    pub fn as_slice(&self) -> &[Symbol] {
        match self {
            Self::Empty => &[],
            Self::Inline { len, syms } => &syms[..usize::from(*len)],
            Self::Heap(arc) => arc,
        }
    }

    #[inline]
    pub fn from_slice(labels: &[Symbol]) -> Self {
        match labels.len() {
            0 => Self::Empty,
            1..=4 => {
                let mut syms = [Symbol(0); 4];
                syms[..labels.len()].copy_from_slice(labels);
                Self::Inline { len: labels.len() as u8, syms }
            }
            _ => Self::Heap(std::sync::Arc::from(labels)),
        }
    }
}

// PartialEq & Hash compare `self.as_slice()` so Empty/Inline/Heap are canonical by content.

pub struct InvocationLayout {
    structural_positionals: usize,
    labels: SmallLabelSlice, // replaces Box<[Symbol]> -> 0 heap allocs for <= 4 labels!
    setter_value: bool,
}
```

**Zero-String-Round-Trip Dynamic Dispatch Cache (`VM::dynamic_selector_cache`):**
```rust
const MAX_DYNAMIC_SELECTOR_CACHE_ENTRIES: usize = 2048;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct DynamicSelectorKey {
    pub base: Symbol,
    pub kind: PackSendKind,
    pub positional_count: u8,
    pub labels: SmallLabelSlice,
}

// On VM:
pub(crate) dynamic_selector_cache: HashMap<DynamicSelectorKey, Symbol>,
```
In **BOTH `InvokePack` / `InvokeSubscriptSetPack` / `SuperSendPack` (P09) AND `VirtualRestForwardDirect` (P08)**:
```rust
fn resolve_dynamic_selector_and_layout(
    &mut self,
    base: Symbol,
    kind: PackSendKind,
    positional_count: usize,
    labels: SmallLabelSlice,
) -> PhResult<(Symbol, InvocationLayout)> {
    let total = positional_count + labels.as_slice().len();
    let total_u8 = u8::try_from(total).map_err(|_| RuntimeError::SendArityExceedsLimit {
        found: total,
        limit: u8::MAX as usize,
    })?;
    let key = DynamicSelectorKey {
        base,
        kind,
        positional_count: positional_count as u8,
        labels: labels.clone(), // 24B memcpy for <= 4 labels, 0 heap allocs!
    };
    let selector = if let Some(&cached) = self.dynamic_selector_cache.get(&key) {
        record_tuple_counter!(self, dynamic_selector_cache_hits += 1);
        cached
    } else {
        record_tuple_counter!(self, dynamic_selector_cache_misses += 1);
        let sym = self.encode_dynamic_pack_selector(base, kind, positional_count, key.labels.as_slice(), total_u8)?;
        if self.dynamic_selector_cache.len() >= MAX_DYNAMIC_SELECTOR_CACHE_ENTRIES {
            self.dynamic_selector_cache.clear();
        }
        self.dynamic_selector_cache.insert(key, sym);
        sym
    };
    let layout = match kind {
        PackSendKind::SubscriptSet => InvocationLayout::setter(positional_count, labels),
        PackSendKind::Method | PackSendKind::SubscriptGet => InvocationLayout::ordinary(positional_count, labels),
    };
    Ok((selector, layout))
}
```
Call `self.dispatch_selector_window_as_at_site(receiver_idx, selector, layout, range, self.current_caller_authority(), send_site)` directly — **bypassing `invoke_dynamic_selector` and `invocation_layout_for_selector` string re-decoding completely!**

#### 2.2 Compiler-Authenticated `RestExecutionPlan` & Pinned-Stack `ActiveRestWindow` (`telos-core/src/vm/rest_window.rs`)

Delete `try_elide_virtual_rest_count` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L520-L579)) completely. Attach `pub rest_plan: Option<RestExecutionPlan>` to `Chunk` (serialized in versioned executable artifact or validated on load):

```rust
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestLaneTarget { PositionalRest, LabeledRest, CompleteRest }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestCountKind { Total, Positional, Labeled }

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RestWindowMode { Positional, Labeled, Split, Complete }

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RestExecutionPlan {
    /// Body proven by canonical `RuntimeIntrinsicOperation` (NOT selector spelling!) to be
    /// `return rest_param.<TupleSize|TuplePositionalSize|TupleLabeledSize>` with zero effects,
    /// no attribute chain, and compatible return contract. O(1) at activation, 0 CallFrame, 0 Tuple.
    DirectLeafCount { target: RestLaneTarget, count: RestCountKind },
    /// Keeps residual arguments pinned on fiber stack below `frame.stack_offset` in `ActiveRestWindow`.
    VirtualWindow {
        pos_rest_slot: Option<u16>,
        lab_or_comp_slot: Option<u16>,
        fixed_pos: u16,
        fixed_labels: u16,
        mode: RestWindowMode,
    },
}
```
Exact `DirectLeafCount` math (fixes all 3 live `try_elide_virtual_rest_count` bugs):
- `PositionalRest`: `Total | Positional => res_pos`, `Labeled => 0`
- `LabeledRest`: `Total | Labeled => res_lab`, `Positional => 0`
- `CompleteRest`: `Total => res_pos + res_lab`, `Positional => res_pos`, `Labeled => res_lab`
- Guarded by `self.product_optimization_mode == Enabled && method.attribute_chain.is_none() && checked_return_compatible`.

**Per-Fiber Side Stack & Pinned-Stack Invariant:**
Add ONE 4-byte field to `Copy` `CallFrame` (`telos-core/src/frame.rs`):
```rust
pub rest_window: Option<std::num::NonZeroU32>, // 1-based index into fiber's `rest_windows`; None on fixed calls
```
Store `pub(crate) rest_windows: Vec<ActiveRestWindow>` on `VM` and `FiberObject` (swapped in O(1) inside `switch_fiber` alongside `stack` and `frames`):
```rust
#[derive(Clone, Debug)]
pub struct ActiveRestWindow {
    pub frame_generation: u64,    // matches CallFrame::generation; fail-closed on stale token
    pub restore_stack_top: usize, // incoming receiver_idx to truncate to on Return / unwind / NLR
    pub pos_stack_start: usize,   // strictly inside [restore_stack_top .. frame.stack_offset)
    pub pos_len: u32,
    pub lab_stack_start: usize,   // strictly inside [restore_stack_top .. frame.stack_offset)
    pub lab_len: u32,
    pub labels: SmallLabelSlice,  // 24 B; 0 heap allocs for <= 4 labels
    pub mode: RestWindowMode,
}
```

**Physical Stack Layout Diagram (0 Heap Allocs, 0 Residual `Vec<Value>` Copy, 100% Overlap-Safe):**
```text
Incoming stack before VirtualWindow activation:
  [ ... | R: receiver | fp_0..fp_{Fp-1} | rp_0..rp_{Rp-1} | fl_0..fl_{Fl-1} | rl_0..rl_{Rl-1} ]
          ^                               ^                                   ^
          restore_stack_top               pos_stack_start (len=Rp)            lab_stack_start (len=Rl)

After O(1) VirtualWindow activation (incoming residual slots stay pinned & untouched!):
  [ ... | R: recv | fp.. | rp.. | fl.. | rl.. || S: recv | fp.. | NIL(pos?) | fl.. | NIL(lab?) | locals.. | operands.. ]
        |<------ pinned immutable window ----->||<------------------ active CallFrame (>= S) -------------------------->|
                                               ^
                                               frame.stack_offset = S
```

**GC, Fiber, Reentry & Unwind Soundness Proof:**
1. **Zero Raw Pointers:** `pos_stack_start`/`lab_stack_start` are `usize` indices into `fiber.stack`; `Vec<Value>` growth never invalidates them.
2. **Backing Immutability:** Every local write, operand push/pop, nested call, and outgoing argument write operates strictly at indices `>= S`. The pinned range `[R..S)` is never overwritten while the frame is alive.
3. **Automatic GC Rooting:** `VM::collect_roots` already traces `self.stack[0..stack.len()]` and all suspended `FiberObject::stack`s unconditionally — zero separate root-registration cost.
4. **Unwind & Non-Local Return Cleanup:** Normal `Return`, `unwind_to_handler`, and `ReturnNonLocal` check `frame.rest_window`: pop the matching `ActiveRestWindow` (asserting `frame_generation` match) and truncate `self.stack` to `window.restore_stack_top` (`R`) instead of `frame.stack_offset` (`S`).
5. **Lazy Memoized Realization on Escape:** Local slot `S + slot` holds `Value::nil()` while virtual. `MaterializeVirtualRest { slot, target }` returns cached `vm.stack[S + slot]` if non-`nil`; otherwise encodes directly from `&vm.stack[start..start+len]` + `window.labels.as_slice()` via single-pass `finish_tuple_from_slices` (stack-rooted throughout, 0 intermediate `Vec`), stores into `vm.stack[S + slot]`, and pushes.

**5 Validated `VirtualRest*` Bytecodes (`telos-core/src/bytecode.rs`, `artifact/validate.rs`, `vm/dispatch.rs`):**
1. `VirtualRestCount { target: RestLaneTarget, kind: RestCountKind }` -> O(1) push `Value::int(count)`.
2. `VirtualRestGetSlot { target: RestLaneTarget, lane: TupleLane, index: u32 }` -> O(1) bounds-checked `self.stack[start + index]`.
3. `VirtualRestExpandToBuilder { target: RestLaneTarget, mode: RestExpandMode }` -> appends directly from `self.stack[pos_start..pos_end]` / `(labels[i], self.stack[lab_start + i])` into top-of-stack `ArgumentBuilder` (0 Tuple, 0 `Vec`).
4. `VirtualRestForwardDirect { target: RestLaneTarget, base_name: u16, kind: PackSendKind, access: PackAccess, prefix_pos: u8 }`:
   - Receiver + `prefix_pos` values are already on top of `self.stack`.
   - Copy pinned residual lanes directly onto top of stack with `self.stack.extend_from_within(pos_start..pos_end)` and `self.stack.extend_from_within(lab_start..lab_end)` (overlap-safe single `memcpy` inside Rust `Vec`!).
   - Resolve `(selector, layout)` via `resolve_dynamic_selector_and_layout` (R9: **0 `String` alloc, 0 `decode_selector`, 0 `Box<[Symbol]>` alloc for `<= 4` labels**).
   - Invoke `dispatch_selector_window_as_at_site`. Because `[R..S)` is untouched, **loop-repeated forwarding runs with 0 heap allocations on every single iteration (P08)!**
5. `MaterializeVirtualRest { slot: u16, target: RestLaneTarget }` -> lazy memoized escape realization.

---

### Domain 3: Lazy Metadata Carriers, Carrier-Free Reflection Fusion, & Complete 12-Site Parity Closure (Specs 21–23, P10/P11)

#### 3.1 Zero-Clone, GC-Reclaimable `MetadataSequenceBacking` & GC-Weak Memo Cache (`telos-core/src/typing/descriptor_materialize.rs`, `vm/gc.rs`)

Delete `VM::metadata_sequences: Vec<MetadataSequencePlans>` (permanent leak!). Hold `Arc<MetadataSequenceBacking>` directly inside 16-byte `MetadataTupleObject`:

```rust
pub(crate) struct MetadataSequenceBacking {
    /// Monotonic VM-unique snapshot ID for GC-weak memoization & same-snapshot exactness shortcut.
    pub id: u64,
    /// Authoritative metadata pool (fixes live hardcoded `pools().first()` cross-pool bug!).
    pub pool: MetadataPoolId,
    /// Optional viewer module for visibility-scoped reflection (traced by GC in `heap/trace.rs`).
    pub viewer_module: Option<ObjRef>,
    /// Exact immutable committed payload.
    pub kind: MetadataSequenceKind,
}

pub(crate) enum MetadataSequenceKind {
    /// ZERO-PLAN-ALLOCATION path for committed base pool sequences (Applied.arguments, Union.members,
    /// Intersection.members, Callable.parameters, Declaration.parameters). 4 B/entry, no DescriptorPlan tree!
    CommittedPoolTypeArgs { nodes: Box<[telos_type_meta::type_node::TypeNodeId]> },
    /// Fallback for overlay/derived descriptor sequences; 0-clone on read via Arc.
    OwnedDescriptors(Box<[DescriptorPlan]>),
    OwnedRuntime(Box<[RuntimePlan]>),
    /// Frozen route-reflection snapshot capturing acquisition `world_version` (never live re-query).
    FrozenRouteArms {
        arms: std::sync::Arc<[crate::method::FrozenMethodBinding]>,
        world_version: u64,
    },
}
```
- **GC Tracing (`telos-core/src/heap/trace.rs`):** Trace `Object::MetadataTuple(meta) => if let Some(viewer) = meta.backing.viewer_module { push(viewer); }`.
- **GC-Weak Memoization (`telos-core/src/vm/mod.rs`, `vm/gc.rs`):** Store `pub(crate) metadata_element_cache: HashMap<(u64, u32), Value>` on `VM`. Right after mark phase (before sweep) in `vm/gc.rs`:
  ```rust
  self.metadata_element_cache.retain(|_, val| match val.as_obj() {
      Some(obj) => marked.contains(obj),
      None => true,
  });
  ```
  Guarantees: (1) repeated reads of `(backing.id, abs_index)` return the exact same cached descriptor in O(1), AND (2) unreferenced reflected descriptors are NEVER kept alive by `MetadataTupleObject` (Spec 22 zero-retention law). When the final `MetadataTupleObject` is swept, `Arc::drop` frees `MetadataSequenceBacking` automatically.
- **Zero-Clone Read (`materialize_metadata_tuple_element`):** Check `metadata_element_cache`; on miss, `Arc::clone(backing)` (8-byte refcount bump, **0 `DescriptorPlan` cloning**), reify strictly inside `backing.pool`, insert into `metadata_element_cache`, return.

#### 3.2 Carrier-Free P10 Count Fusion & Subset-k P11 Access Fusion (`bytecode.rs`, `chunk.rs`, `product_opt.rs`, `dispatch.rs`)

Recognize ONLY compiler-authenticated canonical `CallableId`s from `ModuleLoweringSemantics::resolved_invocations` (NEVER selector spelling!): `TypeDescriptor.of(_)` / `TypeDescriptor(of: _)` / `TypeDescriptor.reflect<T>()` / `CallableSignature` / `TypeConstructor` -> canonical sequence projection (`Applied.arguments`, `Union.members`, `Intersection.members`, `TupleShapeDescriptor.elements`, `CallableSignature.parameters`, `TypeConstructor.parameters`) -> canonical Tuple consumer (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `[_]`, `at(_)`, `[range].size`, `[range][i]`) when intermediate values do not escape:
- **`Bytecode::ReflectTupleCount(u16)`** (`ExecutableReflectionFusionSpec` in `ExecutableSemanticPool`): evaluates subject in source order -> runs `validate_reflected_sequence_authority` (increments `reflection_acquisition_validations`, preserves exact error timing/contract) -> reads count directly from committed `TypeNode` / `RuntimeOverlayTypeNode` / `CallableSemanticRecord` -> **0 `TypeDescriptor` allocations, 0 `MetadataTupleObject` allocations, 0 element reifications (P10)!**
- **`Bytecode::ReflectTupleLookup(u16)`**: evaluates subject, optional range, and index in exact source order -> validates acquisition authority -> normalizes range & index -> reifies **ONLY element `k`** (wrapping in specialized `Option` for `at(_)`) -> **0 carrier allocations, 1 element reification (P11)!**

#### 3.3 Mandatory Closure Ledger for ALL 12 Live Broken `MetadataTupleObject` Operations & `exactness.rs:208` GC Bug

Every single live `MetadataTupleObject` defect identified across the workspace MUST be closed atomically in Slice 3:

| # | Live Site (`file:line`) | Confirmed Live Defect | Patch-Grade Fix & GC Rooting Proof |
| --- | --- | --- | --- |
| **1** | `GetTupleSlot` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L5649-L5663)) | Calls `expect_tuple_view`, crashing on `MetadataTupleObject` static projections (`d.arguments.0`). | Branch on `as_metadata_tuple`: reject `labeled == true`; validate `index < meta.len`; `Arc::clone(&meta.backing)` -> `materialize_metadata_tuple_element(self, &backing, meta.start + index)?` (reifies 1 element, memo-cached). |
| **2** | `check_structural_product` ([membership.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/membership.rs#L556-L575)) | Returns `ReflectedMembership::Unavailable` for `MetadataTupleObject` (`d.arguments is (TypeDescriptor, ...)` breaks!). | Classify via `StableTupleSource`: verify positional/labeled counts & empty expected labels in O(1) first (**0 reifications on mismatch!**); stream elements lazily via `load_positional_at(vm, i)` rooted with `TempRootGuard`, short-circuiting on first `NotMember`. |
| **3** | `value_matches_static_value_node` ([membership.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/membership.rs#L814-L852)) | Both `StaticValueNode::Tuple` & `LabeledTuple` call `tuple_view_value` -> `None` -> false `NotMember`. | Classify via `StableTupleSource`: O(1) lane-count check first (`LabeledTuple` with `labeled > 0` returns `NotMember` immediately with 0 reifications); stream positional elements lazily with short-circuit & `TempRootGuard`. |
| **4** | `PackExpandComplete`, `PackExpandLabels`, `positional_lane`, `snapshot_labeled_lane`, `snapshot_record_fields`, `*TryExpandTuplePositionals` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L114-L374), [L6468-L6524](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6468-L6524)) | All check `matches!(heap.get(id), Object::Tuple(_) \| Object::TupleSlice(_))`, rejecting `MetadataTupleObject` in `*`, `**`, `***`, and `[... *meta]` expansions. | `snapshot_labeled_lane` & `snapshot_record_fields`: return `Ok(Vec::new())` for `MetadataTuple` (**0 reifications**). `PackExpandComplete` & `*TryExpandTuplePositionals`: push each lazily materialized element directly into the already-rooted target (`ArgumentBuilder`/`List`/`Array`) one-by-one (0 unrooted `Vec`!). Convert `positional_lane` to `positional_lane_mut(&mut self)` with `TempRootGuard` rooting accumulated elements across reifications. |
| **5** | `Function::call(with:)` (`block_call_with_shape`, [block.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/block.rs#L158-L181)) | Rejects `MetadataTupleObject` with `RuntimeError::Type`. | Match `Object::MetadataTuple(meta)`: `Arc::clone(&meta.backing)`, truncate `vm.stack` to `receiver_index + 1`, materialize each element `i in 0..meta.len` and `vm.stack.push(elem)` immediately (each pushed element is stack-rooted across subsequent element reifications — 0 intermediate `Vec`, 0 GC window!), then `activate_function` with `InvocationLayout::ordinary(len, SmallLabelSlice::Empty)`. |
| **6** | `TypeTestAnyOf` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L7339-L7378)) | Filters strictly to `Object::Tuple(_) \| Object::TupleSlice(_)`, rejecting `MetadataTupleObject`. | Support `Object::MetadataTuple(meta)`: root `subject` with `TempRootGuard`, stream element `i in 0..meta.len` via `materialize_metadata_tuple_element`, validate `Class`, short-circuit immediately on first match! |
| **7** | `artifact/capture.rs` (`capture_product`, [capture.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/capture.rs#L1011), [L1167-L1197](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/capture.rs#L1167-L1197)) | Classifies `MetadataTuple` as `ConstantObjectSnapshot::Product`, then `vm.tuple_view(object)` returns `None` and fails capture. | In `capture_product`, handle `as_metadata_tuple`: if `meta.len == 0` -> `ConstantRecipeV1::Unit`; else materialize elements under `TempRootGuard`, recursively `capture_constant` each element, emit `ConstantRecipeV1::Tuple { positionals, labels: vec![], labeled_values: vec![] }`. |
| **8** | `Value::to_string` ([render.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/value/render.rs#L130-L132)) | Leaks internal representation `"(<metadata-tuple len={}>)"`. | Add pure `&VM` read-only `render_metadata_tuple_element(vm: &VM, backing: &MetadataSequenceBacking, abs_index: u32) -> String`: hits `vm.metadata_element_cache` if populated, otherwise renders directly from immutable `&vm.typing_registry` + `backing.pool` + `backing.kind` (**0 allocations, 0 reifications, `&VM` signature preserved**) and formats `"(<e0>, <e1>, ...)"` identically to dense `Tuple`. |
| **9** | `Tuple::labelAt(_)` (was `tuple_raw_label_at`, [tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L1003-L1018)) | Calls `expect_tuple_view` (wrong `RuntimeError::Type` on `MetadataTuple`) and `normalize_element_index` (wrongly accepts negative indices & floats). | Strict non-negative `Int`/`LargeInt` validation; on `MetadataTuple` (always `labeled_len == 0`) immediately throw `IndexError("Tuple label index out of range")` with **0 reifications**. |
| **10** | `tuple_raw_slice` ([tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L1050-L1085)) | Rejects `MetadataTupleObject` and eagerly copies dense Tuples into `Vec`s. | Delegate directly to unified O(1) `slice_tuple_half_open` (returns 16-B `MetadataTupleObject` with **0 reifications** and 24-B `TupleSliceObject` with **0 copies**). |
| **11** | `Tuple::positionals` (was `tuple_raw_positionals`, [tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs#L1020-L1028)) | Eagerly calls `materialize_metadata_tuple_all` and allocates a dense `TupleObject`! | Delegate to unified O(1) `project_tuple_lane(..., Positional)`: returns `*receiver` directly for `MetadataTupleObject` (**0 allocations, 0 reifications**). |
| **12** | **`vm/exactness.rs:208` GC Rooting Bug** ([exactness.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/exactness.rs#L203-L228)) + `tuple_equals`/`tuple_hash` | **LIVE GC CORRUPTION HAZARD:** Line 208 stores materialized `lhs_vals: Vec<Value>` unrooted on the Rust stack across line 215's allocating `materialize_metadata_tuple_all(self, rhs_id)?` — GC during RHS reification sweeps live `lhs_vals`! Also eagerly materializes all elements even on length/shape mismatch. | **Complete GC-Safe Lazy Streaming Rewrite:** (1) Classify both sides via `StableTupleSource`; (2) O(1) lane-count & label equality check (**0 reifications on mismatch**); (3) O(1) same-snapshot shortcut `lhs.backing.id == rhs.backing.id && lhs.start == rhs.start && lhs.len == rhs.len => true` (**0 reifications**); (4) Push `Work::CompareTupleStream { lhs, rhs, index: 0 }` onto a rooted worklist (every live `ObjRef` in `pending` + current `lhs_elem` rooted in a single `TempRootGuard` frame on `vm.temp_roots` across every `materialize_metadata_tuple_element` call!); (5) Compare one element pair at a time, **short-circuiting on first mismatch**. Apply identical rooted lazy streaming to `tuple_equals` (`==`) and `tuple_hash` (`hash`). |

---

### Domain 4: Product Optimizer Overhaul, P13 Direct Transfer, & Direct Public Native Promotion (Specs 16, 36–39, P03/P04/P05/P07/P13)

#### 4.1 Atomic Fix of Baseline Optimizer Defects O-A01..O-A04 (`product_opt.rs`, `expr.rs`, `semantic_lowering.rs`)

1. **O-A01 (Strict Child-Local Offsets & Invariant Validator):**
   - Remove the `current_leaf_offset: u16` accumulator parameter from `build_virtual_shape(&self, expr: &Expr, depth: usize) -> Option<VirtualShapePlan>`. Every recursive call initializes `let mut local_offset: u16 = 0;`.
   - Use `checked_add` in every offset calculation (`build_virtual_shape`, `classify_path`, `compile_virtual_constructor_into_slots`, `emit_virtual_materialization`).
   - Add `VirtualShapePlan::validate_invariants(&self) -> bool` proving `0 < leaf_count <= MAX_VIRTUAL_PRODUCT_LEAVES`, unique `logical_component` per child, exact non-overlapping half-open partition of `[0, leaf_count)`, and recursive child validity.
2. **O-A02 (Unified `ProjectionPlan` — Eliminate `.unwrap_or(0)` at [expr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/expr.rs#L1955)):**
   ```rust
   #[derive(Clone, Debug, Eq, PartialEq)]
   pub(crate) enum ProjectionStep {
       DataComponent { logical_index: u32 },
       TupleSlot { lane: TupleLane, index: u32 },
   }

   #[derive(Clone, Debug, Eq, PartialEq)]
   pub(crate) enum ProjectionPlan<'a> {
       Scalar { offset: u16 },
       VirtualSubshape { offset: u16, shape: &'a VirtualShapePlan },
       MaterializedLeaf { offset: u16, remaining: Box<[ProjectionStep]> },
       Unsupported,
   }
   ```
   - `VirtualShapePlan::classify_path(&self, path: &[ProjectionStep]) -> ProjectionPlan<'_>` handles both `DataComponent` and `TupleSlot` (`Positional(i) -> i`, `Labeled(i) -> positional_len + i`).
   - Emission matches exhaustively: `Scalar` -> `GetLocal(head + offset)`; `VirtualSubshape` -> `emit_virtual_materialization(sub_shape)`; `MaterializedLeaf` -> `GetLocal(head + offset)` followed by ordinary checked `GetDataComponent` / `GetTupleSlot` for every step in `remaining`; `Unsupported` -> rejected BEFORE emission (`CompilerError::Internal` if ever reached at emission).
3. **O-A03 (Strict `Disabled` Mode Gating & Complete Path Validation):**
   - When `self.mode == ProductOptimizationMode::Disabled`, `ProductPlanner` MUST return empty `ephemeral_projections`, empty `fused_operations`, `rest_plan: None`, and mark all binding decisions `MaterializationReason::OptimizationDisabled` — **0 optional optimizations in `Disabled` mode**.
   - Walk BOTH `AssociatedLoweringSpec::GetDataComponent` and `AssociatedLoweringSpec::GetTupleSlot` in `visit_expression` and `expr.rs`.
   - Validate EVERY recorded `projection_path` (both binding and ephemeral) against `shape.classify_path(&path)` BEFORE committing the plan — reject any `Unsupported` path with `MaterializationReason::UnsupportedProjectionPath`.
4. **O-A04 (Tuple Checked Contribution Map & Effectful Represented `Data` Guard):**
   - Extend `AnonymousProductConstructionKind::Tuple` (`telos-core/src/modules/semantic_lowering.rs`):
     ```rust
     Tuple {
         positional_len: u32,
         labels: Box<[Box<str>]>,
         source_to_logical: Box<[u32]>, // exact source entry -> logical slot mapping
         has_computed_keys: bool,       // guards key-evaluation ordering
     }
     ```
   - Extend `DataConstructionLoweringSpec` with `has_represented_storage: bool` (from admitted semantic representation metadata across local & imported artifacts): nested represented `Data` children stay opaque `Scalar` `Value` leaves (executing `ConstructData` adapter once in source order); outer represented `Data` rejects virtualization with `MaterializationReason::RepresentedStorageSensitive`.
5. **Unified `ProductFunctionPlan` & Atomic Pre-Emission Validation:**
   - Extend `ProductFunctionPlan` with `fused_operations: BTreeMap<SourceRange, ProductOperationPlan>` (covering scalar Tuple -> `size`/`positionalSize`/`labeledSize`, reflection producer -> `ReflectTupleCount`/`ReflectTupleLookup`) and `rest_plan: Option<RestExecutionPlan>`.
   - Validate `func.num_locals.checked_add(shape.leaf_count as usize) <= MAX_FRAME_LOCALS` and `u16::try_from` BEFORE allocating any virtual slot.

#### 4.2 Sealed Single-Use `CompletedArguments`, RAII `TempRootGuard`, O(1) `all_value_layouts` Cache, & Zero-Copy `BuildStaticTuple` (R7, P13)

1. **Irreversible `CompletedArguments` (`telos-core/src/heap/pack_builder.rs`):**
   - Add `BuilderLifecycle { Open, Consumed }` and `consume_completed(&mut self) -> Result<CompletedArguments, PackBuilderError>` which irreversibly transitions to `Consumed` FIRST (even on error), enforces no pending label, `labels.len() == labeled_values.len()`, `u32` capacity, and returns the sealed lane-separated token `{ positionals, labels, labeled_values, pos_len, lab_len, total_len }`.
2. **O(1) Uniform-Value Layout Cache (`telos-core/src/product/registry.rs`):**
   ```rust
   pub struct ProductLayoutRegistry {
       layouts: Vec<Arc<ProductLayout>>,
       interner: HashMap<ProductLayout, ProductLayoutId>,
       /// O(1) indexed cache for uniform-Value layouts of arities 0..=16 (P13 fast path).
       all_value_layouts: [Option<ProductLayoutId>; 17],
   }

   impl ProductLayoutRegistry {
       #[inline]
       pub fn get_or_register_all_value(&mut self, arity: u32) -> ProductLayoutId {
           if let Some(slot) = self.all_value_layouts.get(arity as usize) {
               if let Some(id) = *slot {
                   return id;
               }
               let id = self.register(ProductLayout::all_values(arity));
               self.all_value_layouts[arity as usize] = Some(id);
               return id;
           }
           self.register(ProductLayout::all_values(arity))
       }
   }
   ```
3. **Single-Pass Two-Lane Storage Transfer & GC-Rooted P13 Finalizer (`product/storage.rs`, `product/mod.rs`):**
   - `ProductStorage::from_two_lanes(layout_id, layout, positionals, labeled_values)` encodes positionals `[0..P)` then labeled values `[P..P+L)` directly into `ProductStorage` in one pass (**0 zipped `Vec<(Symbol, Value)>`, 0 label re-split**).
   - `finish_tuple_from_completed(vm, completed)`:
     1. If `completed.total_len == 0` -> `Ok(Value::unit())`.
     2. Push all `completed.positionals` + `completed.labeled_values` onto `vm.temp_roots` under an RAII `TempRootGuard` **BEFORE any registry/heap allocation** (closing the live `FinishTuplePack` GC rooting gap!).
     3. Register `TupleProductShape::try_new_trusted_unique(completed.pos_len, completed.labels.into_boxed_slice())?` (0 duplicate re-validation).
     4. Fetch `layout_id = vm.product_layouts.get_or_register_all_value(completed.total_len)` (O(1) array load for `0..=16`!).
     5. Encode via `ProductStorage::from_two_lanes`, register descriptor, allocate 32-B `TupleObject`, drop `TempRootGuard`.
4. **Zero-Copy Direct-From-Stack `BuildStaticTuple` ([dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs#L6795)):**
   - Replace `Vec::with_capacity(count)` + pop loop + `reverse()` with:
     ```rust
     let base = self.stack.len().checked_sub(count)
         .ok_or_else(|| RuntimeError::Internal("stack underflow in BuildStaticTuple".into()))?;
     let product = crate::product::finish_tuple_from_spec_stack_slice(self, spec, base, count)
         .map_err(|error| crate::product::runtime_error(self, "Tuple", error))?;
     self.stack.truncate(base);
     self.stack.push(product);
     ```
   - `finish_tuple_from_spec_stack_slice` materializes `exact_type` while operands stay GC-rooted on `self.stack[base..base+count]`, then encodes directly into `ProductStorage` via `spec.source_to_logical` (**0 scratch `Vec`, 0 `reverse()`**).

#### 4.3 Direct Public Native Promotion, `TupleLabeledSize` / `TupleAt`, & Zero-Rot Ticket 21 Registry (R8)

1. **`packages/universe/src/tuple.telos` ([tuple.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos#L58-L160)):**
   - Promote directly to public `native` methods (deleting `internal native rawSize`, `rawPositionalSize`, `rawLabelAt(_)`, `rawPositionals`, `rawLabeled` and their Telos wrappers!):
     - `native size -> Int` (`runtime_intrinsic = TupleSize`)
     - `native positionalSize -> Int` (`runtime_intrinsic = TuplePositionalSize`)
     - `native labeledSize -> Int` (`runtime_intrinsic = TupleLabeledSize`)
     - `native labelAt(_ index: Int) -> Symbol` (`runtime_intrinsic = TupleLabelAt`)
     - `native positionals -> Tuple<***Es>::Positionals`
     - `native labeled -> Tuple<***Es>::Labeled`
     - `native at(_ i: Int) -> Option<Tuple<***Es>::Element>` (`runtime_intrinsic = TupleAt`)
   - Update internal calls inside `tuple.telos` (`toString`, `findLabel`, `==`, `hash`) from `self.rawSize`/`self.rawPositionalSize`/`self.rawLabelAt(i)` to `self.size`/`self.positionalSize`/`self.labeledSize`/`self.labelAt(i)`.
2. **Compiler & Test Caller Updates:**
   - **`telos-core/src/compiler/lib/patterns.rs` ([patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs#L627-L1167)):** Update tuple destructuring compiler-internal sends from `"rawSize"` / `"rawPositionalSize"` / `"rawLabelAt"` to `"size"` / `"positionalSize"` / `"labelAt"` (Record pattern sends on `Record` remain untouched).
   - **`telos-core/tests/core/object_model/invariants.rs` ([invariants.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/tests/core/object_model/invariants.rs#L1169-L1174)):** Update `tuple_class` expected native table from `raw*` to direct public natives (`size`, `positionalSize`, `labeledSize`, `labelAt(_)`, `positionals`, `labeled`, `at(_)`).
   - **`telos-core/src/vm/runtime_intrinsic.rs` + `telos-common/src/runtime_intrinsic.rs` + `telos-native-surface/src/generated.rs`:**
     - Add `RuntimeIntrinsicOperation::TupleAt` + `RuntimeIntrinsicExecutor::TupleAt` (`TupleValueImmediateInt` fast lane: loads directly via `BorrowedTupleView`, wraps in cached specialized `Option` constructor, falls back cleanly on `BigInt`, `MetadataTuple`, or uncached specialization).
     - Wire `Tuple::labeledSize` (`TupleLabeledSize`) and `Tuple::labelAt(_)` (`TupleLabelAt` with strict non-negative bounds + `IndexError` parity).
3. **Eliminate Tuple Wrapper Certification & Fix Ticket 21 Registry Rot ([runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L82-L173), [L538-L580](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs#L538-L580)):**
   - Remove `(UniverseKey::Tuple, RuntimeIntrinsicOperation::TupleSize)` from `wrapper_delegate_binding` and `runtime_intrinsic_wrapper_target` (Tuple methods are now direct public natives — 0 wrapper indirection!).
   - Replace hardcoded `== 51` at line 579 with derived catalog-invariant validation:
     ```rust
     let expected_intrinsic_entries = catalog.iter().filter(|record| record.runtime_intrinsic().is_some()).count();
     (registry.by_callable.len() == expected_intrinsic_entries
         && registry.by_native_key.len() == expected_intrinsic_entries)
         .then_some(registry)
     ```
   - Refresh `VERIFIED_REGISTRY_SOURCE` and `VERIFIED_REGISTRY_CATALOG` fingerprints and add a unit test asserting `build_canonical().1 == "verified-source-projection"` and presence of all 5 Tuple intrinsics (`TupleSize`, `TuplePositionalSize`, `TupleLabeledSize`, `TupleLabelAt`, `TupleAt`).

---

### Domain 5: Physical Instrumentation, P01–P13 Qualification Ledger, & Benchmark Protocol (Spec 42)

#### 5.1 Feature-Gated `TuplePhysicalCounters` (`telos-core/src/vm/runtime_counters.rs`)

Remove always-on `VM::metadata_element_reifications` and `VM::virtual_rest_elisions` from non-instrumented release builds (keep thin compatibility getters returning `0` when `#[cfg(not(feature = "runtime-counters"))]`). Consolidate every physical event into one flat struct inside `RuntimeCounters`:

```rust
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct TuplePhysicalCounters {
    // Carriers (P01, P06, P10, P13)
    pub root_allocs: u64,
    pub slice_view_allocs: u64,
    pub slice_identity_reuses: u64,
    pub unit_canonicalizations: u64,
    pub metadata_carrier_allocs: u64,
    pub builder_allocs: u64,

    // Storage & transfer (P06, P13)
    pub storage_inline_allocs: u64,
    pub storage_heap_allocs: u64,
    pub storage_words_encoded: u64,
    pub completed_lane_direct_finishes: u64,
    pub zipped_label_vec_fallbacks: u64,
    pub static_stack_direct_finishes: u64,
    pub all_value_layout_cache_hits: u64,

    // Access & layout (P04, P05, P07)
    pub fixed_slot_loads: u64,
    pub dynamic_int_lookups: u64,
    pub dynamic_symbol_linear_scans: u64,
    pub dynamic_symbol_binary_searches: u64,
    pub deferred_runtime_type_reconstructions: u64,

    // Rest & dynamic dispatch (P02, P08, P09)
    pub rest_direct_leaf_counts: u64,
    pub rest_virtual_window_activations: u64,
    pub rest_virtual_direct_forwards: u64,
    pub rest_virtual_builder_expands: u64,
    pub rest_escape_materializations: u64,
    pub rest_eager_materializations: u64,
    pub dynamic_selector_cache_hits: u64,
    pub dynamic_selector_cache_misses: u64,

    // Reflection & fusion (P10, P11)
    pub reflection_acquisition_validations: u64,
    pub reflection_count_fusions: u64,
    pub reflection_lookup_fusions: u64,
    pub metadata_element_reifications: u64,
    pub metadata_memo_hits: u64,
}
```
All increments expand through `record_tuple_counter!($vm, $field += $val)` which compiles to **zero instructions** when `feature = "runtime-counters"` is off.

#### 5.2 Complete P01–P13 Mandatory Physical Witness & Negative Control Ledger

| Gate | Positive Witness (MUST select fast path) | Exact Required Counter / Bytecode / Layout Evidence | Contrasting Negative Control |
| --- | --- | --- | --- |
| **P01** | `()`, `(1, 2)[1..1]`, `(a: 1).positionals`, empty rest | `root_allocs == 0`, `slice_view_allocs == 0`, `unit_canonicalizations > 0` | Escaping `(1, 2)` (`root_allocs == 1`) |
| **P02** | Fixed non-rest send `f(1, 2, a: 3)` in 10k-iter loop | `root_allocs == 0`, `builder_allocs == 0`, `dynamic_selector_cache_misses == 0` | Dynamic expanded send `f(*xs)` (`builder_allocs == 10_000`) |
| **P03** | Scalarized `(a, (b, (c, d))).1.1.1`, ephemeral `(1, 2).0`, `Pair(p, (10, 20)).second.1` | `root_allocs == 0`, bytecode has `GetLocal` & 0 `BuildStaticTuple`; `Disabled` allocates `TupleObject` | Escaping tuple; nested represented `Data` child retains adapter side effects |
| **P04** | Fixed `t.0` & `t.name` on mixed root & cross-lane slice | `fixed_slot_loads > 0`, `dynamic_symbol_linear_scans == 0`, `heap.total_allocations == 0` | Dynamic `t[#name]` (`dynamic_symbol_linear_scans > 0` or `binary_searches > 0` when `L >= 12`) |
| **P05** | Guaranteed `t[i]` + canonical `t.at(i)` on root/slice with immediate `Int` | `TupleAt` intrinsic `fast_hits > 0`, `send.method_activations == 0`, specialized `Option` preserved | Out-of-bounds -> typed `None`; `BigInt` key -> guarded fallback |
| **P06** | Mixed root `.positionals`, `.labeled`, `[a..b]` across `N ∈ {4, 32, 256, 2048}` | `slice_view_allocs == 1`, `root_allocs == 0`, `storage_words_encoded == 0`, `deferred_runtime_type_reconstructions == 0`, `size_of::<TupleObject>() == 32`, `size_of::<Object>() <= 48` | Dense copy realization; root-retention GC probe |
| **P07** | Depth `D ∈ {1, 8, 64, 512}` nested slices + direct public `size`/`positionalSize`/`labeledSize`/`labelAt` | All slices `root == ultimate_root`, `TupleSize`/`TuplePositionalSize`/`TupleLabeledSize`/`TupleLabelAt` direct native `fast_hits > 0`, `send.method_activations == 0`, constant per-op work independent of `D` | Hidden-label lookup -> `None`; negative/OOB/float `labelAt` -> `IndexError`/`TypeError`; user override `.size` -> normal dispatch |
| **P08** | `RestConsumer.count(*xs)`, `fn fwd(***a) { target(***a) }`, loop-repeated `for _ in 0..1000 { target(***a) }`, split `(*p, **l)` counts | `rest_direct_leaf_counts > 0` / `rest_virtual_window_activations > 0`, `rest_virtual_direct_forwards == 1000`, `dynamic_selector_cache_hits == 999`, `root_allocs == 0`, `builder_allocs == 0` | Escaping `return a` (`rest_escape_materializations == 1`, cached on 2nd read); reentrant recursive rest; exception unwind; NLR; fiber yield/resume |
| **P09** | `target(1, **map, *tup)` dynamic expansion send in loop | `builder_allocs == N`, `root_allocs == 0` (0 intermediate immutable Tuple), `dynamic_selector_cache_hits == N - 1` (0 String encode/decode round trips!) | Fixed send P02 (`builder_allocs == 0`) |
| **P10** | `TypeDescriptor(of: val).arguments.size` (fused) & `d.arguments.size` (committed pool) | Fused: `reflection_count_fusions == 1`, `metadata_carrier_allocs == 0`, `metadata_element_reifications == 0`, `reflection_acquisition_validations == 1` | Escaping `let a = d.arguments` (`metadata_carrier_allocs == 1`, `reifications == 0`) |
| **P11** | `TypeDescriptor(of: val).arguments[-1]` & `d.arguments[0..k]` reading `k` of `N ∈ {4, 16, 64}` args | Fresh: `metadata_element_reifications == k` (0 unobserved); Repeated: `metadata_memo_hits == k`, `reifications` unchanged | Full iteration (`reifications == N`); GC sweep drops unreferenced cached descriptors from `metadata_element_cache` |
| **P12** | Static root + `N`-step static slicing + `exact((10, 20, 30)[1..3]) <: exact((20, 30))` (both construction orders!) | Shared `StaticTupleBackingId`, 0 child copies, `size_of::<StaticValueId>() == 4`, root uses `TupleRoot`, exact `StaticValueId` identity equality (`relation.rs:1296` proven in O(1)) | Source-free artifact export/import round-trip preserving exact identity & visible hashes |
| **P13** | Dynamic Tuple literal `(1, *xs, (k): v, **ys)` -> `FinishTuplePack` & static `(a, b, c)` -> `BuildStaticTuple` | `completed_lane_direct_finishes == 1`, `zipped_label_vec_fallbacks == 0`, `all_value_layout_cache_hits == 1`, `static_stack_direct_finishes == 1`, `root_allocs == 1` | Duplicate computed label -> fails BEFORE payload eval, builder irreversibly `Consumed`; forced GC mid-finish |

#### 5.3 Geometric Scaling, GC Retention, & Observer-Off Release Benchmark Protocol

- **Geometric Scaling Matrix:**
  - Slice arities `N ∈ {4, 32, 256, 2048}` -> assert constant allocation count (`slice_view_allocs == 1`, `storage_words_encoded == 0`) and O(1) wall-clock independence across `N`.
  - Nested slice depth `D ∈ {1, 8, 64, 512}` -> assert `root == ultimate_root` and constant per-op time/work independent of `D`.
  - Label lookup width `L ∈ {2, 8, 16, 64, 256}` -> assert `dynamic_symbol_binary_searches > 0` for `L >= 12` and O(log L) scaling vs linear control.
  - Metadata reflection arity `N ∈ {4, 16, 64}` reading `k ∈ {0, 1, 2}` -> assert `metadata_element_reifications == k`.
- **Memory & Root-Retention GC Protocol:**
  1. Keep only a `TupleSliceObject` alive, drop original root binding, run `vm.force_gc()` -> slice remains valid (root stays rooted via `TupleSliceObject.root`). Drop slice, run `vm.force_gc()` -> ultimate `TupleObject` root is swept!
  2. Read element `k` of `MetadataTupleObject`, drop external ref to returned `TypeDescriptor`, run `vm.force_gc()` -> `vm.metadata_element_cache` entry is evicted (verified via cache len / weak probe), while `MetadataTupleObject` stays valid and re-reifies on next read!
  3. Drop final `MetadataTupleObject`, run `vm.force_gc()` -> `Arc::strong_count` on `MetadataSequenceBacking` drops to `0` (proving zero leak).
  4. Trigger `vm.force_gc()` inside `FinishTuplePack`, `BuildStaticTuple`, `MaterializeVirtualRest`, `exactness`, `check_structural_product`, `PackExpandComplete`, and `Function::call(with:)` -> assert zero dangling handles / corruption.
- **Observer-Off Release Benchmark Protocol:**
  - Always compiled with `cargo test --release` / `cargo bench` **WITHOUT `--features runtime-counters`** (benchmark harness includes `#[cfg(feature = "runtime-counters")] compile_error!("never publish timings with runtime-counters enabled");`).
  - Measure median + p95 across 7 workloads: (1) fixed send P02, (2) nested scalarized projection P03, (3) deep view P06/P07, (4) loop-repeated `VirtualRestForwardDirect` P08, (5) dynamic expanded `InvokePack` P09, (6) dynamic Tuple P13, (7) fused reflection count/lookup P10/P11.

---

## 4. Dependency-Ordered Execution Slices

### Slice 1 — Compact Layouts, Checked Views, Pack Retirement, & Canonical Static Tuple Interning (R1, R2, R5)
- **`[MODIFY]` [telos-core/src/heap/object.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/object.rs)**: Box `Object::Family(Box<FamilyObject>)`; delete `Object::Pack(Box<PackObject>)`; add compile-time `const_assert!` guards (`TupleObject == 32`, `TupleSliceObject == 24`, `MetadataTupleObject == 16`, `Object <= 48`).
- **`[MODIFY]` [telos-core/src/heap/tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/tuple.rs)**: Introduce `TupleRanges` inside `TupleSliceObject`; update `MetadataTupleObject` to inline `Arc<MetadataSequenceBacking>` + `start: u32` + `len: u32`.
- **`[MODIFY]` [telos-core/src/value/repr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/value/repr.rs) & [telos-core/src/value/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/value/mod.rs)**: Retire `ValueTag::EmptyPack`, `Value::empty_pack()`, `Value::is_empty_pack()`, and `Object::Pack` match arms.
- **`[DELETE]` [telos-core/src/heap/pack.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/pack.rs) & [telos-core/src/primitive/pack.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/pack.rs)** (routing any legacy artifact loader to canonical `Unit`/`Tuple`).
- **`[MODIFY]` [telos-core/src/product/shape.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/shape.rs)**: Replace O(L²) `TupleProductShape::new` with checked `try_new` / `try_new_trusted_unique` + sorted `Box<[(Symbol, u32)]>` binary-search index for `L >= 12`; remove `PackProductShape` & `AnonymousProductKind::Pack`.
- **`[MODIFY]` [telos-core/src/product/view.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/view.rs)**: Implement checked `BorrowedTupleView`, `TupleSlotCoordinate`, `TupleReadError`, and `StableTupleSource`; eliminate lossy `.ok()`/`filter_map`; delete `PackView`/`ProductSeqView`.
- **`[MODIFY]` [telos-core/src/product/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/mod.rs), [telos-core/src/primitive/index.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/index.rs), [telos-core/src/typing/reify.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/reify.rs)**: Implement unified O(1) `slice_tuple_half_open`, `project_tuple_lane`, lossless `normalize_tuple_int_key`, and deferred visible runtime type slicing from `root_descriptor.exact_type`.
- **`[MODIFY]` [telos-semantic/src/static_value/store.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/static_value/store.rs) & [telos-semantic/src/artifact/export.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/export.rs) & [telos-semantic/src/artifact/import.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/artifact/import.rs)**: Switch `StaticTupleBacking` to 4-byte `Box<[StaticValueId]>`, split `TupleRoot` vs `TupleSlice`, add lazy `OnceLock<Box<TuplePrefixHashes>>` Mersenne61 visible-content interner (fixing [relation.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/types/relation.rs#L1295) exact subtyping in both construction orders!), and delete `StaticPack*`.

### Slice 2 — Direct P13 Lane Transfer, Zero-Round-Trip Dynamic Dispatch, & Direct Public Tuple Natives (R7, R8, R9)
- **`[MODIFY]` [telos-core/src/method/object.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/method/object.rs)**: Add `SmallLabelSlice` (24 B inline `<= 4` labels / `Arc<[Symbol]>`) and switch `InvocationLayout::labels` to `SmallLabelSlice`.
- **`[MODIFY]` [telos-core/src/heap/pack_builder.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/pack_builder.rs)**: Add `BuilderLifecycle { Open, Consumed }`, sealed `CompletedArguments`, and irreversible `consume_completed()`.
- **`[MODIFY]` [telos-core/src/product/storage.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/storage.rs), [telos-core/src/product/registry.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/registry.rs), [telos-core/src/product/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/product/mod.rs)**: Add `ProductStorage::from_two_lanes`, `all_value_layouts: [Option<ProductLayoutId>; 17]`, GC-rooted `finish_tuple_from_completed` (`TempRootGuard`), and zero-copy `finish_tuple_from_spec_stack_slice`.
- **`[MODIFY]` [telos-core/src/vm/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs) & [telos-core/src/vm/dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs)**: Add bounded `VM::dynamic_selector_cache` + `resolve_dynamic_selector_and_layout`; cut over `InvokePack`, `InvokeSubscriptSetPack`, `SuperSendPack` (eliminating encode->decode round trip!), `FinishTuplePack` (eliminating zipped `Vec` & GC rooting gap), and `BuildStaticTuple` (eliminating scratch `Vec` & `reverse`).
- **`[MODIFY]` [packages/universe/src/tuple.telos](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/packages/universe/src/tuple.telos), [telos-core/src/primitive/tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs), [telos-core/src/compiler/lib/patterns.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/patterns.rs), [telos-core/tests/core/object_model/invariants.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/tests/core/object_model/invariants.rs)**: Promote `size`, `positionalSize`, `labeledSize`, `positionals`, `labeled`, `labelAt(_)` directly to public `native` methods; wire `TupleLabeledSize` and `TupleAt` (`Tuple::at(Int)`); enforce strict non-negative `labelAt` normalization.
- **`[MODIFY]` [telos-common/src/runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-common/src/runtime_intrinsic.rs), [telos-native-surface/src/generated.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-native-surface/src/generated.rs), [telos-semantic/src/runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-semantic/src/runtime_intrinsic.rs), [telos-core/src/vm/runtime_intrinsic.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/runtime_intrinsic.rs)**: Add `TupleAt` executor, remove Tuple from wrapper-forwarding certification, replace hardcoded `== 51` with derived catalog-count validation (zero-rot Ticket 21), and refresh verified catalog/source fingerprints.

### Slice 3 — Lazy Metadata Backing, All 12 `MetadataTupleObject` Parity Fixes, & Reflection Fusion (R4, P10/P11)
- **`[MODIFY]` [telos-core/src/typing/descriptor_materialize.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/descriptor_materialize.rs)**: Replace `MetadataSequencePlans` with `Arc<MetadataSequenceBacking>` (`CommittedPoolTypeArgs`, `OwnedDescriptors`, `OwnedRuntime`, `FrozenRouteArms`); fix hardcoded `pools().first()` via `backing.pool`; eliminate plan cloning; add pure `&VM` `render_metadata_tuple_element`.
- **`[MODIFY]` [telos-core/src/vm/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs), [telos-core/src/vm/gc.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/gc.rs), [telos-core/src/heap/trace.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/trace.rs)**: Delete `VM::metadata_sequences`; add post-mark-swept GC-weak `VM::metadata_element_cache`; trace `backing.viewer_module`.
- **`[MODIFY]` [telos-core/src/vm/exactness.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/exactness.rs), [telos-core/src/typing/membership.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/typing/membership.rs), [telos-core/src/vm/dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs), [telos-core/src/primitive/block.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/block.rs), [telos-core/src/artifact/capture.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/capture.rs), [telos-core/src/value/render.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/value/render.rs), [telos-core/src/primitive/tuple.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/primitive/tuple.rs)**: Close ALL 12 broken `MetadataTupleObject` sites and the `exactness.rs:208` GC rooting hazard per Section 3.3.
- **`[MODIFY]` [telos-core/src/bytecode.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/bytecode.rs), [telos-core/src/chunk.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/chunk.rs), [telos-core/src/artifact/validate.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/validate.rs), [telos-core/src/artifact/instruction.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/instruction.rs)**: Add validated `ReflectTupleCount(u16)` and `ReflectTupleLookup(u16)` + `ExecutableReflectionFusionSpec` for zero-carrier P10 / subset-k P11 fusion.

### Slice 4 — Product Optimizer Overhaul (O-A01..O-A04) & Pinned-Stack Virtual Rest Windows (R3, R6, P03/P04/P08)
- **`[MODIFY]` [telos-core/src/modules/semantic_lowering.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/modules/semantic_lowering.rs)**: Add `source_to_logical` & `has_computed_keys` on `AnonymousProductConstructionKind::Tuple`, and `has_represented_storage` on `DataConstructionLoweringSpec`.
- **`[MODIFY]` [telos-core/src/compiler/lib/product_opt.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/product_opt.rs), [telos-core/src/compiler/lib/expr.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/expr.rs), [telos-core/src/compiler/lib/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/mod.rs), [telos-core/src/compiler/lib/state.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/compiler/lib/state.rs)**: Apply atomic O-A01..O-A04 fixes; add unified `ProjectionPlan`, `ProductOperationPlan` (scalar count elision, `ReflectTupleCount`/`ReflectTupleLookup`), and `RestExecutionPlan` analysis; enforce pre-emission local-capacity validation.
- **`[NEW]` `telos-core/src/vm/rest_window.rs`**: Implement `RestExecutionPlan`, `ActiveRestWindow`, pinned-stack activation, lazy escape realization, and overlap-safe `VirtualRestForwardDirect` using `resolve_dynamic_selector_and_layout` (R9).
- **`[MODIFY]` [telos-core/src/frame.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/frame.rs), [telos-core/src/heap/fiber.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/heap/fiber.rs), [telos-core/src/vm/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs), [telos-core/src/vm/control.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/control.rs), [telos-core/src/vm/dispatch.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/dispatch.rs), [telos-core/src/bytecode.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/bytecode.rs), [telos-core/src/artifact/validate.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/artifact/validate.rs)**: Delete `try_elide_virtual_rest_count`; add `CallFrame::rest_window: Option<NonZeroU32>` + per-fiber `rest_windows: Vec<ActiveRestWindow>` (swapped on fiber switch, popped & truncated to `restore_stack_top` on Return/unwind/NLR); wire the 5 `VirtualRest*` opcodes.

### Slice 5 — Physical Counter Architecture & P01–P13 Qualification Suite (R8, Spec 42)
- **`[MODIFY]` [telos-core/src/vm/runtime_counters.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/runtime_counters.rs) & [telos-core/src/vm/mod.rs](file:///Users/altunhasanli/telos-lang/.worktrees/const-data/telos-core/src/vm/mod.rs)**: Add `TuplePhysicalCounters` under `#[cfg(feature = "runtime-counters")]`; remove always-on `metadata_element_reifications` & `virtual_rest_elisions` fields from non-instrumented release builds; wire `record_tuple_counter!` at exact physical event sites.
- **`[NEW]` `telos-core/tests/core/compiler/stable_tuples_physical.rs`**: Complete P01–P13 positive witness & negative control suite, O-A01..O-A04 `Enabled`/`Disabled` differential oracle, 12-site `MetadataTupleObject` + forced-GC rooting stress suite, Virtual Rest soundness matrix (4 modes × fixed lanes × unwind/NLR/fiber/GC), geometric scaling assertions, and root-retention/GC-weak eviction probes.
- **`[NEW]` `telos-core/benches/stable_tuples.rs`**: Observer-off release timing benchmark suite (compile-error guarded against `runtime-counters`).

---

## 5. Verification & Certification Plan

### 5.1 Focused Serial Cargo Gates (BUILD / STABILIZE)
```sh
# Slice 1: Static canonical identity (exact slice == root), 4B layout, & core carrier layouts
RUSTFLAGS='' cargo test -p telos-semantic --lib static_value::
RUSTFLAGS='' cargo test -p telos-semantic --test semantic types::relation
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib heap::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib product::

# Slice 2: Direct public Tuple natives, zero-rot Ticket 21 registry, P13 transfer & P09 zero-round-trip dispatch
RUSTFLAGS='' cargo test -p telos-semantic --lib runtime_intrinsic::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --lib primitive::tuple::
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core object_model::invariants

# Slice 3: All 12 MetadataTupleObject sites, exactness GC rooting, & P10/P11 reflection fusion
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core language::reflection
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core language::tuple

# Slice 4 & 5: O-A01..O-A04 differential parity, Virtual Rest matrix, & full P01-P13 witness suite
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core compiler::product_optimization
RUSTFLAGS='' cargo test -p telos-core --features runtime-counters --test core compiler::stable_tuples_physical

# Observer-off release parity & benchmark check (NO runtime-counters!)
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --release -p telos-core --test core compiler::stable_tuples_physical
```

### 5.2 Mandatory Correctness Matrices
1. **Static Canonical Identity Matrix (P12 / `relation.rs:1295`):** Verify `exact((10, 20, 30)[1..3]) <: exact((20, 30))` AND `exact((20, 30)) <: exact((10, 20, 30)[1..3])` in BOTH construction orders (root-first and slice-first), cross-backing (`(99, 20, 30, 88)[1..3]`), labeled slices (`(a: 1, b: 2, c: 3)[1..3]` == `(b: 2, c: 3)`), nested tuples, artifact round-trip, and 2048-step tail slicing (verifying O(N) memory / 0 backing copies).
2. **12-Site `MetadataTupleObject` + Forced-GC Matrix:** Execute every one of the 12 sites in Section 3.3 against `TypeDescriptor(of: Map<Int, String>).arguments` (including cross-pool imported generic types) with `vm.force_gc()` injected at every allocation boundary; assert 0 panics, 0 carrier leaks (`"(<metadata-tuple...)"` never appears), exact reification counts (`0` on shape mismatch, `0` on `positionals`/`labeled`/`labelAt`/`slice`, `1` on `GetTupleSlot`, short-circuit count on `===`/`is`/`TypeTestAnyOf`), and 100% GC survival of live elements + sweep of unreferenced memoized descriptors.
3. **O-A01..O-A04 Differential Oracle:** Assert bit-exact `(value, runtime_type, side_effect_trace, error_kind)` parity between `ProductOptimizationMode::Enabled` and `Disabled` across depth-3 `(a, (b, (c, d)))`, `Pair(p, (10, 20)).first.x`, ephemeral `(1, (2, 3)).1`, interleaved labeled literals, and effectful represented `Data` children — AND assert `Disabled` emits 0 elided allocations.
4. **Virtual Rest Soundness Matrix (P08):** Exercise all 4 modes (`Positional`, `Labeled`, `Split`, `Complete`) × `fixed_pos ∈ {0, 2}` × `fixed_labels ∈ {0, 2}` × `{empty, non-empty}` × `{DirectLeafCount, VirtualWindow count, fixed slot, immediate forward, 1000-iter loop forward, overlapping prefix forward, recursive rest call, escaping return/closure, exception unwind, non-local return, fiber yield/resume, forced GC}`.
5. **Final Release Certification Gate (CERTIFY Only):**
   ```sh
   cargo fmt --all -- --check
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --workspace --all-targets
   RUSTFLAGS='' RUSTC_WRAPPER='' cargo clippy --workspace --all-targets -- -D warnings
   ```
