# P0 baseline search inventory

> **Specification migration note (2026-11-16).** This historical checkpoint
> names the former `docs/work/history/buildwork/ratified/core-traits.md` and
> `core-errors.md` files. Their active destinations are now the
> [trait corpus](../../../spec/lang/traits/README.md) and
> [diagnostic corpus](../../../spec/lang/diagnostic/README.md), with unresolved
> migration residue recorded in each corpus's `migration-status.md`. Quoted
> historical paths/line numbers below are intentionally preserved as evidence.


Captured at revision `b350233aa86831ffc066c97c1214617826d48dac` with the working tree present. The plan itself and this inventory are excluded. Matches are a search inventory, not a completed consumer audit. Ignored files are outside the search.

## `ROUTE-GLOBAL-ARMS`

```text
./docs/work/history/buildwork/telos-buildwork-ratified-p1-spec-fixes-guide.md:1391:ROUTE-GLOBAL-ARMS
./docs/work/history/buildwork/README.md:245:| BW-129 | 2026-11-06 | ROUTE-OVERLOAD-MARK, ROUTE-SHADOW-RESOLVED, ROUTE-ORPHAN, ROUTE-LINK-CHECK, ROUTE-GLOBAL-ARMS, ROUTE-ACCESS-UNIFORM, ROUTE-FINAL-UNIFORM: inheritance, coherence and modifiers. |
./docs/work/history/buildwork/ratified/surfaces.md:159:  impls `m` can't see (ROUTE-GLOBAL-ARMS), so anything proven statically stays true at runtime.
./docs/work/history/buildwork/ratified/surfaces.md:169:  as ROUTE-GLOBAL-ARMS says of arms. So the viewer affects the answer only through
./docs/work/history/buildwork/ratified/route-sets.md:337:- **ROUTE-GLOBAL-ARMS.** All linked arms are candidates at runtime. Impl visibility narrows only what a
./docs/work/history/buildwork/ratified/route-sets.md:699:| How `impl` members enter runtime method tables today | ROUTE-GLOBAL-ARMS and head construction |
./docs/work/history/buildwork/ratified/route-sets.md:766:| ROUTE-GLOBAL-ARMS | all linked arms are candidates; visibility narrows only proofs |
```

## `ROUTE-INSTANTIATE-FIRST`

```text
./docs/work/history/buildwork/README.md:243:| BW-127 | 2026-11-06 | ROUTE-UNAMBIGUOUS, ROUTE-MONOTONE, ROUTE-TESTABLE, ROUTE-APPLIED-MEET, ROUTE-GENERIC-UNIFORM, ROUTE-RIGID, ROUTE-INSTANTIATE-FIRST: arm well-formedness. Covariant applied types overlap and need a meet arm. |
./docs/work/history/buildwork/ratified/route-sets.md:98:(REIFY-ENTRY-SUBST) and the route's `G` (ROUTE-INSTANTIATE-FIRST).
./docs/work/history/buildwork/ratified/route-sets.md:208:- **ROUTE-INSTANTIATE-FIRST.** `G` is fixed once and substituted into every arm, and selection then
./docs/work/history/buildwork/ratified/route-sets.md:740:| ROUTE-INSTANTIATE-FIRST | `G` is fixed before selection |
```

## `DSP-DYNAMIC-GENERIC-INFER`

```text
./docs/work/history/buildwork/telos-buildwork-p2-closure-change-spec.md:1016:→ DSP-DYNAMIC-GENERIC-INFER
./docs/work/history/buildwork/telos-buildwork-p2-closure-change-spec.md:1148:Retain `DSP-DYNAMIC-GENERIC-INFER`, but add:
./docs/work/history/buildwork/ratified/typed-dispatch.md:53:  (DSP-DYNAMIC-GENERIC-INFER).
./docs/work/history/buildwork/ratified/typed-dispatch.md:176:- **DSP-DYNAMIC-GENERIC-INFER.** A Dynamic send to a generic route fixes `G`
./docs/work/history/buildwork/ratified/typed-dispatch.md:241:| DSP-DYNAMIC-GENERIC-INFER | Dynamic sends fix `G` by exact matching, otherwise by bounds; no synthesized unions |
./docs/work/history/buildwork/ratified/core-traits.md:338:- **GEN-INFER-ANY.** Under DSP-DYNAMIC-GENERIC-INFER, an unmatched parameter bounded by
./docs/work/history/buildwork/ratified/route-sets.md:213:    DSP-DYNAMIC-GENERIC-INFER, and the first that admits runs. That is the least admitted arm.
./docs/work/history/buildwork/ratified/route-sets.md:502:Dynamic:      table's effective arms → DSP-DYNAMIC-GENERIC-INFER → fixed-G resolution
./docs/work/history/buildwork/ratified/typed-interception.md:137:    (from the send site, or by DSP-DYNAMIC-GENERIC-INFER).
./docs/work/history/buildwork/probes/15-proto-surfaces.md:419:- **Required:** `[2, 4]`, with `d.map(...)` following `DSP-DYNAMIC-GENERIC-INFER`.
./docs/work/history/buildwork/probes/evidence/15-proto-surfaces.evidence.md:628:> - **Required:** `[2, 4]`, with `d.map(...)` following `DSP-DYNAMIC-GENERIC-INFER`.
./docs/work/history/buildwork/probes/12-wider-coherence.md:64:`DSP-DYNAMIC-GENERIC-INFER` takes a bound, but only for Dynamic sends.
```

## `ROUTE-CONDITIONAL-GUARD`

```text
./docs/work/history/buildwork/ratified/route-sets.md:105:- **ROUTE-CONDITIONAL-GUARD.** An arm from a conditional `impl` is a candidate only if its `where`
./docs/work/history/buildwork/ratified/route-sets.md:723:| ROUTE-CONDITIONAL-GUARD | conditional arms need their `where` clause at the receiver's arguments |
```

## `FIN-NOT-INTERCEPTED`

```text
./docs/work/history/buildwork/ratified/final-members.md:33:- **FIN-NOT-INTERCEPTED.** Proxy synthesis never routes a final member through
./docs/work/history/buildwork/ratified/final-members.md:41:    so that runtime proxy synthesis can apply FIN-NOT-INTERCEPTED.
./docs/work/history/buildwork/ratified/final-members.md:177:- **Proxies over class objects.** FIN-NOT-INTERCEPTED sends `p >> pattern` to the target class,
./docs/work/history/buildwork/ratified/route-sets.md:547:- **ROUTE-FINAL-STUB.** A final set's stub sends straight to the target (FIN-NOT-INTERCEPTED).
./docs/work/history/buildwork/ratified/typed-interception.md:149:- **FIN-NOT-INTERCEPTED.** A stub for a final member sends it straight to the
./docs/work/history/buildwork/ratified/typed-interception.md:216:| FIN-NOT-INTERCEPTED | final members bypass interceptors and transformers |
./docs/work/history/buildwork/proto/authority-and-reflection.md:37:- Proto rows hold no final entries in v1, so FIN-NOT-INTERCEPTED has nothing to skip.
```

## `REFL-NO-UNWRAP`

```text
./docs/spec/lang/reflection/runtime-typing.md:150:  /// Total (REFL-TOTAL). Proxies expose only their stubs (REFL-NO-UNWRAP).
./docs/spec/lang/reflection/runtime-typing.md:139:- **REFL-NO-UNWRAP.** Totality has one deliberate exception. Reflection on a
./docs/spec/lang/reflection/authority.md:79:`REFL-NO-UNWRAP` remains the reflection boundary for proxies:
./docs/work/history/buildwork/ratified/typed-interception.md:27:/// Delivers route `C` to the wrapped target. Its captures are not reflectable (REFL-NO-UNWRAP).
./docs/work/history/buildwork/ratified/typed-interception.md:142:- **REFL-NO-UNWRAP.** A proxy reflects only as its surface type:
./docs/work/history/buildwork/ratified/typed-interception.md:179:- Authority holds even under total reflection, because of REFL-NO-UNWRAP.
./docs/work/history/buildwork/ratified/typed-interception.md:215:| REFL-NO-UNWRAP | no reflective path from a proxy to its target, interceptor or continuation captures |
./docs/work/history/buildwork/proto/verification.md:72:| Reflection on a stub | surface only (REFL-NO-UNWRAP) |
./docs/work/history/buildwork/proto/kernel.md:22:  /// A target-less stub object. The handler isn't reachable from it (REFL-NO-UNWRAP).
./docs/work/history/buildwork/proto/kernel.md:28:This reuses INT-STUB-PER-ROUTE, INT-RESULT-IS-SURFACE, REFL-NO-UNWRAP and the sacred
./docs/work/history/buildwork/proto/kernel.md:108:  (PROTO-EXPORTS, REFL-NO-UNWRAP).
./docs/work/history/buildwork/proto/ratified-impact.md:15:| [typed-interception.md](../ratified/typed-interception.md) | REFL-NO-UNWRAP | Extend to handlers of target-less stubs. |
./docs/work/history/buildwork/proto/ratified-impact.md:53:| PROTO-HANDLE-SEPARATE | Kept, now resting on REFL-NO-UNWRAP. |
./docs/work/history/buildwork/README.md:44:  authority requires otherwise (REFL-NO-UNWRAP).
./docs/work/history/buildwork/README.md:145:| BW-029 | 2026-11-04 | REFL-NO-UNWRAP: reflection never reaches a proxy's target, interceptor or continuation captures. |
./docs/work/history/buildwork/telos-buildwork-p2-closure-change-spec.md:749:REFL-NO-UNWRAP
./docs/work/history/buildwork/proto/soundness.md:90:| A16 | Reach a handle or node through reflection | PROTO-HANDLE-SEPARATE, REFL-NO-UNWRAP |
./docs/work/history/buildwork/proto/authority-and-reflection.md:14:  its handle. A proto object is a `Proxy.implementing` stub, so REFL-NO-UNWRAP covers
```

## `TypeDescriptor.of(proxy)`

```text
./docs/work/history/buildwork/ratified/typed-interception.md:143:  - `TypeDescriptor.of(proxy)` is `Surface(…)`;
```

## `BoundMethod<`

```text
./docs/work/history/buildwork/ratified/families.md:57:| **Bound** | `Family<P>` from `&x.render(...)` | `BoundMethodFamily<P>` from `methodFamily.bind(x)`; `BoundMethod<Sel, F>` |
./docs/work/history/buildwork/ratified/families.md:174:type BoundMethod<Sel: Selector, F> = BoundMethodFamily<OneEntry<Sel, F>>
./docs/work/history/buildwork/ratified/methods.md:37:  native bind(_ receiver: H) -> BoundMethod<Sel, F>
./docs/work/history/buildwork/ratified/route-sets.md:440:- **ROUTE-BOUND-METHOD.** `BoundMethod<Sel, F>` is the bound one-entry family of one arm's route
./telos-semantic/src/presentation.rs:151:            ValueShape::BoundMethod { method, .. } => format!("BoundMethod<{}>", method.selector),
```

## `Method.bind`

```text
./docs/work/history/buildwork/telos-buildwork-ratified-p1-spec-fixes-guide.md:87:Method.bind exact-arm loss
./docs/work/history/buildwork/telos-buildwork-p2-closure-change-spec.md:2067:- exact-arm `Method.bind` versus whole-selector bound family;
./docs/decisions/accepted/0005-function-as-abstract-callable-root.md:33:`Method.bind(_)` closes a method over a receiver and returns a `Function` (reusing
./docs/specs/callables/reflection.md:109:`Method.bind`.
./docs/specs/callables/reflection.md:111:`Method.bind(m)` uses ordinary Method binding with the module value `m` as the receiver.
./docs/specs/callables/functions.md:267:unexported function as an invocable capability. `Method.bind(m)` follows the ordinary
./docs/specs/callables/methods.md:43:The holder is the class, metaclass, or other behavior that lexically owns the Method. For a module function, the holder is the module's compiler-generated class `Module⟨m⟩` ([Module Functions](functions.md)). The module value is supplied as the ordinary bound receiver, for example by `Method.bind(m)`. The function body still has no language-level `self` or `super`.
./docs/implementation-spec/type-system-and-callables/module-functions.md:139:`m.class.methods` lists the functions. `Method.bind(m)` performs ordinary Method binding
./docs/implementation-spec/type-system-and-callables/module-functions.md:159:- Reflection: holder, selector, and `Method.bind`.
./docs/implementation-spec/type-system-and-callables/plans/P3-module-functions.md:1785:`Method.bind(module)` must work without special module-function logic.
./docs/implementation/LANG001-language-surface/C5-language-follow-on-decisions/P5-method-references-and-family-introspection.md:137:- **`Family` vs `Method.bind` unification (functions §3, open):** two routes to a bound callable
./docs/implementation/LANG001-language-surface/C5-language-follow-on-decisions/P5-method-references-and-family-introspection.md:139:  require reshaping it. (overlay: "`Family` vs `Method.bind` unification — OPEN, two routes
./docs/implementation/LANG001-language-surface/C5-language-follow-on-decisions/P5-method-references-and-family-introspection.md:162:DEFERRED entries (per-candidate `Method` reflection, IC population, `Family`/`Method.bind`
./docs/implementation/LANG001-language-surface/C3-v0.1-language-as-built/P1-test-corpus.md:163:- **functions.md**: cross-link §3 `Method.bind`/`methodFor`/`invokeOn` with selectors.md §3
./docs/implementation/LANG001-language-surface/C3-v0.1-language-as-built/P1-test-corpus.md:224:block literal + call, block-as-argument, non-local return, `Method.bind`/`methodFor`/`invokeOn`,
./docs/implementation/LANG001-language-surface/C3-language-runtime/P1-test-corpus.md:178:- **functions.md**: cross-link §3 `Method.bind`/`methodFor`/`invokeOn` with selectors.md §3
./docs/implementation/LANG001-language-surface/C3-language-runtime/P1-test-corpus.md:239:block literal + call, block-as-argument, non-local return, `Method.bind`/`methodFor`/`invokeOn`,
./docs/implementation/DOCS002-forge-execution/C1-forge-state/STATE.md:145:    Family/Method.bind unification). → serial spine tail begins (U-LEX-HASH next).
./docs/implementation/DOCS002-forge-execution/C1-forge-state/DEFERRED.md:537:| 7 | ~~Reflection surface: `Method.bind(_)`/`invokeOn(_,_)`/`methodFor(_)`, `Function`/`Block`/`Method` reflection.~~ **RESOLVED — U-CORE-3 (`10ebd06`)**, ADR-0028 Accepted + code-confirmed (`primitive/method.rs`, `primitive/block.rs`). | U4/U-STD | functions.md §3 | done |
```

## `HASH-AGREE`

```text
./docs/work/history/buildwork/README.md:225:| BW-109 | 2026-11-06 | HASH-NOT-UNIVERSAL: `hash` leaves `Any` once surfaces land. HASH-AGREE, HASH-NO-EQ-SUPER, HASH-NO-MUTABLE, HASH-KERNEL, HASH-DATA, HASH-OBJECT. ERR-EXISTENTIAL-EQ no longer covers hashing. |
./docs/work/history/buildwork/ratified/core-traits.md:62:- **HASH-AGREE.** `a ≈ b` implies `a.hash == b.hash`. `≈` is `==`, except for numbers,
./docs/work/history/buildwork/ratified/core-traits.md:79:  `data` that overrides only `==` would silently break HASH-AGREE.
./docs/work/history/buildwork/ratified/core-traits.md:514:| HASH-AGREE | equivalent keys hash equally, with SameValueZero for numbers |
```

## `HASH-DATA`

```text
./docs/work/history/buildwork/README.md:225:| BW-109 | 2026-11-06 | HASH-NOT-UNIVERSAL: `hash` leaves `Any` once surfaces land. HASH-AGREE, HASH-NO-EQ-SUPER, HASH-NO-MUTABLE, HASH-KERNEL, HASH-DATA, HASH-OBJECT. ERR-EXISTENTIAL-EQ no longer covers hashing. |
./docs/work/history/buildwork/ratified/core-traits.md:72:- **HASH-DATA.** `Data` holds one shared internal native, `structuralHash`. A `data`
./docs/work/history/buildwork/ratified/core-traits.md:439:| [class-tower.md](class-tower.md) | ORD-NOT-UNIVERSAL, HASH-NOT-UNIVERSAL, HASH-OBJECT and HASH-DATA change the surface split and `Data`. Closes "`Hash` on mutable collections". VALUE-WELL-FOUNDED sends `hash` to `Object` components. DATA-NO-CLASS allows DERIVE-IDENTITY. |
./docs/work/history/buildwork/ratified/core-traits.md:519:| HASH-DATA | `data` has a guarded `hash` entry over one shared native, present only where derived `Hash` holds |
./docs/work/history/buildwork/ratified/route-sets.md:121:  the impl's `where` clause, or for derived members the derivation's conditions (HASH-DATA). An
./docs/work/history/buildwork/ratified/class-tower.md:109:  /// `Hash` receives (HASH-DATA, core-traits.md). Never a witness itself (HASH-EXPLICIT-WITNESS).
./docs/work/history/buildwork/ratified/class-tower.md:127:  `structuralHash`, present only where derived `Hash` holds (HASH-DATA, COND-ENTRY,
```

## `DERIVE-HASH`

```text
./docs/work/history/buildwork/README.md:226:| BW-110 | 2026-11-06 | DERIVE-EQ, DERIVE-HASH, DERIVE-OVERRIDE-EXPLICIT, DERIVE-NO-ORD: `data` derives `Eq` and `Hash` from its components. Ordering is always explicit. |
./docs/work/history/buildwork/ratified/core-traits.md:351:- **DERIVE-HASH.** `D |= Hash` when every component is `Hash` and neither `==` nor `hash`
./docs/work/history/buildwork/ratified/core-traits.md:552:| DERIVE-HASH | `data` is `Hash` when its components are |
./docs/work/history/buildwork/ratified/route-sets.md:611:  overriding `==` for DERIVE-EQ, DERIVE-HASH, DERIVE-IDENTITY and HASH-OVERRIDE-PAIR.
```

## `ANY-KEY-RELATION`

```text
./docs/work/history/buildwork/README.md:222:| BW-106 | 2026-11-06 | KEY-HASH, KEY-NO-DYNAMIC: keyed collections require `Hash`, and `Dynamic` doesn't discharge the bound. `any Hash` is the explicit heterogeneous key type (ANY-HASH-SELF, ANY-KEY-RELATION, GEN-INFER-ANY). |
./docs/work/history/buildwork/ratified/core-traits.md:335:  - **ANY-KEY-RELATION.** Numeric keys held as `any Hash` keep SameValueZero, so `1` and
./docs/work/history/buildwork/ratified/core-traits.md:548:| ANY-KEY-RELATION | `any Hash` numeric keys keep SameValueZero |
```

## `same_value_zero`

```text
./telos-core/src/value/mod.rs:520:pub fn same_value_zero(a: Value, b: Value, heap: &crate::heap::Heap) -> bool {
./telos-core/src/primitive/ordered_hash.rs:91:        Ok(crate::value::same_value_zero(candidate, query, &vm.heap))
./telos-core/src/primitive/ordered_hash.rs:114:            if crate::value::same_value_zero(candidate_key, key, &vm.heap) {
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-api-and-floor-consultation.md:127:In `telos-core/src/primitive/number.rs`, `Number#hash` uses `val.to_bits()` for floats $\ge 2^{53}$ and NaNs, while using `DefaultHasher` for `LargeInt`. Under `same_value_zero`, equal representations (e.g. $2^{53}+2$, $2^{64}$) return true, but their hashes diverge.
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:96:5. `value::same_value_zero` equates numeric `+0.0/-0.0`, treats numeric NaNs as equal for key purposes, and otherwise uses Telos value equality for numeric cross-representation comparisons.
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:293:| Numeric key equivalence | `value::same_value_zero` | runtime value semantics | Persistent collections must agree with Map/Set |
./docs/implementation/TYPE001-adt-gadt/C11-v0.2-immediate-option-runtime-as-built/immediate-option-runtime-spec.md:727:## 7.8 `same_value_zero`, numeric helpers
./docs/implementation/TYPE001-adt-gadt/C11-immediate-option-runtime/immediate-option-runtime-spec.md:727:## 7.8 `same_value_zero`, numeric helpers
./telos-core/tests/core/collections/contract.rs:912:fn p7_numeric_same_value_zero_observed_behavior() {
./telos-core/tests/core/collections/contract.rs:924:    assert!(telos_core::value::same_value_zero(one_int, one_float, &vm.heap));
./telos-core/tests/core/collections/contract.rs:930:    assert!(telos_core::value::same_value_zero(zero_int, neg_zero_float, &vm.heap));
./telos-core/tests/core/collections/contract.rs:941:    assert!(telos_core::value::same_value_zero(pow53_int, pow53_float, &vm.heap));
./telos-core/tests/core/collections/contract.rs:949:    assert!(telos_core::value::same_value_zero(pow53_plus_2_int, pow53_plus_2_float, &vm.heap));
./telos-core/tests/core/collections/contract.rs:960:    assert!(telos_core::value::same_value_zero(large_int_val, float_2_64_val, &vm.heap));
./telos-core/tests/core/collections/contract.rs:968:    assert!(telos_core::value::same_value_zero(nan1, nan2, &vm.heap));
./telos-core/tests/core/collections/contract.rs:975:fn p7_numeric_same_value_zero_hash_law_strict_ideal() {
./docs/audit/runtime-2026-09-07/AUD-RUNTIME-S2-uninvestigated-leads-and-insights.md:147:**Pointers:** `value/repr.rs::PartialEq`, `impl Eq for Value`, `Hash`; `value/mod.rs::value_eq`, `same_value_zero`; `heap/map.rs`.
```

## `ordered_hash`

```text
./docs/implementation/COLL006/COLL006.C1/COLL006.C1-CHECKPOINT.md:1017:`telos-core/src/primitive/ordered_hash.rs`. Map and Set now route lookup
./docs/implementation/COLL006/COLL006.C1/COLL006.C1-CHECKPOINT.md:1965:- **Shared ordered-hash substrate**: centralized in `primitive/ordered_hash.rs` serving Map, Set, MutableBag, IndexedDict, OrderedSet without duplicating hash dispatch, candidate enumeration, numeric SameValueZero, or callback reentrancy protection.
./docs/implementation/COLL006/COLL006.C1/COLL006.C1-CHECKPOINT.md:2002:   - Reused `hash_key`, `keys_equal`, `is_numeric_key` from `ordered_hash.rs`.
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-walkthrough.md:18:1. **Shared Key Engine (`primitive/ordered_hash.rs`)**:
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-native-floor-consultation.md:123:  `telos-core/src/primitive/ordered_hash.rs` authority.
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:61:[`telos-core/src/primitive/ordered_hash.rs`](https://github.com/aureat/telos-lang/blob/ffa2ab96578acf2f176aa2ddbd31e655590c7d29/telos-core/src/primitive/ordered_hash.rs) defines:
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:82:- The central native mutable-key classifier is in `primitive/mod.rs`, rather than `ordered_hash.rs`; one semantic authority does **not** require moving its source location.
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:289:**Do not** fold all data models into a `MapObject` with flag-dependent behavior. Extend `primitive/ordered_hash.rs` by a narrow per-kind adapter over:
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:474:**Files:** `primitive/ordered_hash.rs`, `primitive/map.rs`, `primitive/set.rs`, `heap/map.rs`, existing `collections/contract.rs`.
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:584:    ordered_hash.rs    -> mod core_ordered_hash    # only if distinct from contract.rs
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:605:| T6 shared | `RUSTFLAGS='' cargo test -p telos-core --test core core_ordered_hash` | **Prospective** or keep cases in `core_collections` |
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-repository-grounded-implementation-plan.md:728:| 8 | `telos-core/src/primitive/ordered_hash.rs` | Extend one hash/==/reentry authority | Callback reentry/collision tests |
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-handoff.md:38:   - `telos-core/src/primitive/ordered_hash.rs` centralizes Telos hash dispatch,
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-handoff.md:131:- Do not redesign or modify the 29 P6 native bindings or the shared `ordered_hash.rs` engine.
./docs/implementation/COLL006/COLL006.C1/P6/COLL006.C1.P6-detailed-implementation-plan.md:251:  `primitive/ordered_hash.rs` or a semantically equivalent nearby module.
./docs/implementation/COLL006/COLL006.C1/P8/COLL006.C1.P8-luna-patch-grade-implementation-plan.md:226:telos-core/src/primitive/ordered_hash.rs
./docs/implementation/COLL006/COLL006.C1/P8/COLL006.C1.P8-luna-patch-grade-implementation-plan.md:442:| Mutable key callback engine | `primitive/ordered_hash.rs` | rooting/send precedent | No heap borrow across callback. |
./docs/implementation/COLL006/COLL006.C1/P8/COLL006.C1.P8-luna-patch-grade-implementation-plan.md:3073:  ordered_hash hash/equality authority unchanged unless a separately justified
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-api-and-floor-consultation.md:130:Per Plan §18 (T1) and checkpoint guidance, `Number#hash` is an established repository-wide contract that must **not** be modified in P7. Persistent collections use the established `ordered_hash.rs` helpers (`hash_key` and `keys_equal`), which preserves the exact behavior of existing `Map`, `Set`, `IndexedDict`, `OrderedSet`, and `MutableBag`. The strict mathematical identity test is documented and pinned in `tests/core/collections/contract.rs`.
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:92:1. `telos-core/src/primitive/ordered_hash.rs` is the committed shared Map/Set key engine. It centralizes Telos `hash`, candidate `==`, numeric SameValueZero, and per-send re-entry bracketing.
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:93:2. `ordered_hash::KeyedCollectionKind` currently contains `Map` and `Set` only on the remote branch; P6 is expected to extend/reuse this authority for its new mutable families.
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:173:telos-core/src/primitive/ordered_hash.rs
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:292:| Mutable hash lookup orchestration | `primitive/ordered_hash.rs` | P6 hash mechanism | Final P6 API is prerequisite; extract only a narrower shared key relation if needed |
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:992:| `telos-core/src/primitive/ordered_hash.rs` | narrow refactor only if P7 needs reusable key relation below mutable storage |
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:1082:| P6 exposes reusable key semantics | `primitive/ordered_hash.rs`, P6 handoff | extract narrow helper; consult if semantics must change |
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:1396:primitive/ordered_hash.rs
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:1503:telos-core/src/primitive/ordered_hash.rs
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:1513:primitive/ordered_hash.rs
./docs/implementation/COLL006/COLL006.C1/P7/COLL006.C1.P7-luna-patch-grade-implementation-plan.md:3140:telos-core/src/primitive/ordered_hash.rs
./docs/decisions/accepted/0092-ordered-mutable-hash-collection-native-floor.md:115:`telos-core/src/primitive/ordered_hash.rs` machinery. User-defined `hash` and
./telos-core/src/primitive/map.rs:25:use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
./telos-core/src/primitive/map.rs:77:    ordered_hash::locate_key(vm, id, key, KeyedCollectionKind::Map)
./telos-core/src/primitive/bijection.rs:5:use crate::primitive::ordered_hash::keys_equal;
./telos-core/src/primitive/set.rs:21:use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
./telos-core/src/primitive/set.rs:68:    ordered_hash::locate_key(vm, id, key, KeyedCollectionKind::Set)
./telos-core/src/primitive/ordered_set.rs:6:use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
./telos-core/src/primitive/ordered_set.rs:20:    ordered_hash::locate_key(vm, id, value, KeyedCollectionKind::OrderedSet)
./telos-core/src/primitive/mod.rs:28:pub(crate) mod ordered_hash;
./telos-core/src/primitive/indexed_dict.rs:7:use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
./telos-core/src/primitive/indexed_dict.rs:21:    ordered_hash::locate_key(vm, id, key, KeyedCollectionKind::IndexedDict)
./telos-core/src/primitive/mutable_bag.rs:6:use crate::primitive::ordered_hash::{self, KeyedCollectionKind};
./telos-core/src/primitive/mutable_bag.rs:30:    ordered_hash::locate_key(vm, id, value, KeyedCollectionKind::MutableBag)
./telos-core/src/primitive/persistent_hash.rs:9:use crate::primitive::ordered_hash::{hash_key, keys_equal};
./telos-core/tests/core/collections/record_field_keys.rs:321:let reordered_hash_equal = left.hash == reordered.hash
./telos-core/tests/core/collections/record_field_keys.rs:333:        "reordered_hash_equal",
```

## `ConditionalDispatchSelection`

```text
./telos-compiler-artifact/src/semantic/world.rs:460:    conditional_dispatch: Option<ConditionalDispatchSelectionV1>,
./telos-compiler-artifact/src/semantic/world.rs:476:    selection: ConditionalDispatchSelectionV1,
./telos-compiler-artifact/src/semantic/world.rs:676:    conditional: Option<ConditionalDispatchSelectionV1>,
./telos-compiler-artifact/src/semantic/world.rs:1936:    conditional: Option<ConditionalDispatchSelectionV1>,
./telos-compiler-artifact/src/semantic/world.rs:1996:record!(ConditionalDispatchSelectionV1 {
./telos-compiler-artifact/src/semantic/world.rs:3354:    fn validate_conditional_dispatch_selection(&self, selection: &ConditionalDispatchSelectionV1) -> Result<(), ArtifactError> {
./telos-compiler-artifact/tests/semantic_world_callable_analysis_test.rs:1256:    expression.conditional_dispatch = Some(telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1 {
./telos-compiler-artifact/tests/semantic_world_callable_analysis_test.rs:1892:        BehavioralFamilyDenotationV1, BehavioralFamilySpecV1, CallableExpressionRowV1, CapturedBehavioralMemberV1, ConditionalDispatchSelectionV1,
./telos-compiler-artifact/tests/semantic_world_callable_analysis_test.rs:1909:    let selection = ConditionalDispatchSelectionV1 {
./telos-semantic/src/artifact/callable_dispatch_import.rs:12:use crate::dispatch::ConditionalDispatchSelection;
./telos-semantic/src/artifact/callable_dispatch_import.rs:22:    pub selection: ConditionalDispatchSelection,
./telos-semantic/src/checker/context.rs:828:    resolved_conditional_dispatches: BTreeMap<ExpressionId, crate::dispatch::ConditionalDispatchSelection>,
./telos-semantic/src/checker/context.rs:3732:        selection: crate::dispatch::ConditionalDispatchSelection,
./telos-semantic/src/checker/context.rs:3991:        let selection = crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/checker/context.rs:4502:                    let selection = crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/denotation_import.rs:12:use crate::dispatch::ConditionalDispatchSelection;
./telos-semantic/src/artifact/denotation_import.rs:20:    AssociatedMemberV1, BehavioralFamilySpecV1, ConditionalDispatchSelectionV1, ExactSelectorV1, FamilyOperationShapeV1, InvocationTargetV1,
./telos-semantic/src/artifact/denotation_import.rs:155:    selection: &ConditionalDispatchSelectionV1,
./telos-semantic/src/artifact/denotation_import.rs:157:) -> Result<ConditionalDispatchSelection, ArtifactError> {
./telos-semantic/src/artifact/denotation_import.rs:168:    Ok(ConditionalDispatchSelection {
./telos-semantic/src/checker/associated.rs:136:    pub conditional: Option<crate::dispatch::ConditionalDispatchSelection>,
./telos-semantic/src/checker/analysis.rs:60:    pub conditional_dispatch: Option<crate::dispatch::ConditionalDispatchSelection>,
./telos-semantic/src/dispatch.rs:290:pub struct ConditionalDispatchSelection {
./telos-semantic/src/dispatch.rs:302:    pub selection: ConditionalDispatchSelection,
./telos-semantic/src/dispatch.rs:313:    pub conditional: Option<ConditionalDispatchSelection>,
./telos-semantic/src/artifact/export.rs:998:    CapturedBehavioralMemberV1, CaseRequirementResultV1, CaseRequirementStatusV1, ConditionalDispatchSelectionV1, ConformanceHeadRecordV1, ConformanceTargetV1,
./telos-semantic/src/artifact/export.rs:4181:    selection: &crate::dispatch::ConditionalDispatchSelection,
./telos-semantic/src/artifact/export.rs:4183:) -> ConditionalDispatchSelectionV1 {
./telos-semantic/src/artifact/export.rs:4184:    ConditionalDispatchSelectionV1 {
./telos-semantic/src/artifact/export.rs:6919:        call_expression.conditional_dispatch = Some(crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/export.rs:7152:            Some(telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1 {
./telos-semantic/src/artifact/export.rs:7856:        let selection = crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/callable_expression_import.rs:16:use crate::dispatch::ConditionalDispatchSelection;
./telos-semantic/src/artifact/callable_expression_import.rs:58:    pub conditional_dispatch: Option<ConditionalDispatchSelection>,
./telos-semantic/src/types/denotation.rs:8:use crate::dispatch::ConditionalDispatchSelection;
./telos-semantic/src/types/denotation.rs:23:    pub conditional: Option<ConditionalDispatchSelection>,
./telos-semantic/src/artifact/import.rs:2403:    pub conditional_dispatch: Option<crate::dispatch::ConditionalDispatchSelection>,
./telos-semantic/src/artifact/import.rs:4514:    selection: &telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1,
./telos-semantic/src/artifact/import.rs:4516:) -> Result<crate::dispatch::ConditionalDispatchSelection, ArtifactError> {
./telos-semantic/src/artifact/import.rs:4520:    Ok(crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/import.rs:8344:        let conditional = crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/import.rs:8710:                    conditional_dispatch: Some(telos_compiler_artifact::semantic::world::ConditionalDispatchSelectionV1 {
./telos-semantic/src/artifact/import.rs:8912:                conditional_dispatch: Some(crate::dispatch::ConditionalDispatchSelection {
./telos-semantic/src/artifact/roots.rs:3143:            selection: crate::dispatch::ConditionalDispatchSelection {
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:198:    pub selection: ConditionalDispatchSelection,
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:221:pub conditional_dispatch: Option<ConditionalDispatchSelection>,
./docs/completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md:138:conditional_dispatch: Option<ConditionalDispatchSelection>
./docs/implementation/LANG005/LANG005.C3/LANG005.C3.P1-first-class-traits-and-abstract-surfaces-plan.md:156:2. `ConditionalDispatchSelection` and the semantic→lowering→runtime conditional selection boundary are real and must be preserved.
./docs/implementation/LANG005/LANG005.C3/LANG005.C3.P1-first-class-traits-and-abstract-surfaces-plan.md:322:| conditional selection | `ConditionalDispatchSelection` | C2 checker | semantics chooses specialized behavior; runtime does not solve domains |
./docs/implementation/LANG005/LANG005.C3/LANG005.C3.P1-first-class-traits-and-abstract-surfaces-plan.md:451:ConditionalDispatchSelection
./docs/implementation/LANG005/LANG005.C3/LANG005.C3.P1-first-class-traits-and-abstract-surfaces-plan.md:1259:ConditionalDispatchSelection
./docs/implementation/LANG005/LANG005.C3/LANG005.C3.P1-first-class-traits-and-abstract-surfaces-plan.md:1528:- existing receiver-effective lookup and `ConditionalDispatchSelection`;
./docs/implementation/LANG005/LANG005.C3/LANG005.C3-CHECKPOINT.md:209:The final C2 architecture remains repository-equivalent to `InherentImplTarget`, `ConditionalInherentMemberSet`, `ConditionalDispatchSelection`, receiver-effective conditional lookup, semantic lowering projection, and shared VM conditional selection. `C2-F03` remains deferred as a hard pre-C4 condition.
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2-CHECKPOINT.md:74:- `ConditionalDispatchSelection` is the canonical per-expression applicability product. It retains `ImplId`, callable identity, declaring owner, and dispatch side; compiler, runtime, source tooling, and LSP consume this product rather than re-solving constraints.
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2.P3-walkthrough.md:27:The landed product is `ConditionalDispatchSelection`:
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2.P4-walkthrough.md:21:  existing `ConditionalDispatchSelection` product.
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2.P3-INC-001-bound-family-conditional-runtime-and-editor.md:116:- Added canonical `ConditionalDispatchSelection` to `ResolvedDispatch` and propagated it through bound-family semantic denotation.
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2.P3-INC-001-bound-family-conditional-runtime-and-editor.md:179:- Keep `ConditionalDispatchSelection` as the canonical semantic proof and make it complete for consumers: selected `ImplId`, target-owned `CallableId`, declaring `DeclarationId`, `DispatchSide`, and specialized signature/environment where required.
./docs/implementation/LANG005/LANG005.C2-inherent-impl-and-behavior/LANG005.C2.P3-handoff.md:21:- `ConditionalDispatchSelection` is the canonical per-expression result: `ImplId`, target `CallableId`, declaring `DeclarationId`, and `DispatchSide`.
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7-R1/reports/PERF003.C2.P7-Audit-Slice-2-Report.md:215:    pub conditional_dispatch: Option<ConditionalDispatchSelection>,
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7-R1/PERF003.C2.P7-PATCH0-callable-body-product-fingerprint-completeness-luna-implementation-plan.md:275:    pub conditional: Option<ConditionalDispatchSelection>,
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7/PERF003.C2.P7-telosc-persisted-semantic-compiler-image-detailed-implementation-plan.md:3610:BehavioralFamilySpec, and ConditionalDispatchSelection. A body-owned
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7/PERF003.C2.P7-handoff.md:200:  ConditionalDispatchSelection. Do not add a global family-selection registry.
```

## `ConditionalSelectedCallCapability`

```text
./telos-core/src/modules/compile.rs:2996:                                .any(|existing: &&telos_semantic::dispatch::ConditionalSelectedCallCapability| existing.selection == capability.selection)
./telos-compiler-artifact/src/semantic/world.rs:461:    conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
./telos-compiler-artifact/src/semantic/world.rs:475:record!(CallableConditionalSelectedCallCapabilityV1 {
./telos-compiler-artifact/src/semantic/world.rs:677:    conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
./telos-compiler-artifact/src/semantic/world.rs:1802:    conditional_capability: Option<CallableConditionalSelectedCallCapabilityV1>,
./docs/completion-planning/static-evaluation/F05-measure-verification-architecture-archon-exact-assertions.md:1200:| conditional inherent selection | exact `ImplId` + `ConditionalSelectedCallCapability` |
./docs/completion-planning/static-evaluation/F04-R-import-evidence-regression-matrix.md:1214:ConditionalSelectedCallCapability
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:32:4. only a proven `Applicable` result can construct `ConditionalSelectedCallCapability`;
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:197:pub struct ConditionalSelectedCallCapability {
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:222:pub conditional_capability: Option<ConditionalSelectedCallCapability>,
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:335:    pub capability: ConditionalSelectedCallCapability,
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:426:7. Construct ConditionalSelectedCallCapability only for Selected.
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:572:3. only complete `ConditionalSelectedCallCapability` may flow into selected trait dispatch;
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:839:7. **Change `ConditionalSelectedCallCapability` into a maybe-proof object.**
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:871:- preserve `ConditionalSelectedCallCapability` as proof-complete execution authority.
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:947:- [ ] `ConditionalSelectedCallCapability` is constructed only from `Applicable`.
./docs/completion-planning/static-evaluation/F03-proof-preserving-conditional-dispatch-terminals.md:990:        ├── Selected ──> ConditionalSelectedCallCapability
./docs/completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md:139:conditional_capability: Option<ConditionalSelectedCallCapability>
./docs/completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md:388:    conditional_capability: Option<ConditionalSelectedCallCapability>,
./telos-semantic/src/artifact/roots.rs:3142:        expression.conditional_capability = Some(crate::dispatch::ConditionalSelectedCallCapability {
./telos-semantic/src/artifact/import.rs:2490:    pub conditional_capability: Option<crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/artifact/import.rs:2537:                Ok(crate::dispatch::ConditionalSelectedCallCapability {
./telos-semantic/src/artifact/import.rs:5578:                    Ok(crate::dispatch::ConditionalSelectedCallCapability {
./telos-semantic/src/artifact/import.rs:6251:                    Ok(crate::dispatch::ConditionalSelectedCallCapability {
./telos-semantic/src/artifact/export.rs:1762:        capability: &crate::dispatch::ConditionalSelectedCallCapability,
./telos-semantic/src/artifact/export.rs:1764:    ) -> Result<telos_compiler_artifact::semantic::world::CallableConditionalSelectedCallCapabilityV1, ArtifactError> {
./telos-semantic/src/artifact/export.rs:1768:        Ok(telos_compiler_artifact::semantic::world::CallableConditionalSelectedCallCapabilityV1 {
./telos-semantic/src/artifact/export.rs:7867:        expression.conditional_capability = Some(crate::dispatch::ConditionalSelectedCallCapability {
./telos-semantic/src/db/fingerprint.rs:1372:    capability: Option<&crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/static_callable.rs:66:    pub conditional: Option<crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/checker/context.rs:829:    resolved_conditional_capabilities: BTreeMap<ExpressionId, crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/checker/context.rs:3735:    ) -> Option<crate::dispatch::ConditionalSelectedCallCapability> {
./telos-semantic/src/checker/context.rs:3771:        Some(crate::dispatch::ConditionalSelectedCallCapability { selection, applicability })
./telos-semantic/src/checker/associated.rs:138:    pub conditional_capability: Option<crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/checker/analysis.rs:63:    pub conditional_capability: Option<crate::dispatch::ConditionalSelectedCallCapability>,
./telos-semantic/src/dispatch.rs:301:pub struct ConditionalSelectedCallCapability {
./telos-semantic/src/dispatch.rs:315:    pub conditional_capability: Option<ConditionalSelectedCallCapability>,
./telos-semantic/tests/semantic/capabilities/generic_conformance.rs:533:        capability: &telos_semantic::dispatch::ConditionalSelectedCallCapability,
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7-R1/reports/PERF003.C2.P7-Audit-Slice-2-Report.md:216:    pub conditional_capability: Option<ConditionalSelectedCallCapability>,
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7-R1/PERF003.C2.P7-PATCH0-callable-body-product-fingerprint-completeness-luna-implementation-plan.md:276:    pub conditional_capability: Option<ConditionalSelectedCallCapability>,
```

## `behavior version`

```text
(no matches)
```

## `world version`

```text
./telos-compiler-artifact/src/query.rs:693:/// row families. Read them directly from either world version so V4 import
./docs/implementation/SEMA001-semantic-completeness/C3-reflection-and-semantic-presentation/03-reflection-api-and-capabilities-REVISED.md:259:- bump runtime dispatch world version merely because of descriptor memoization;
./docs/implementation/SEMA001-semantic-completeness/C17-vm-bootstrap-tiering/telos-vm-bootstrap-tiering-technical-spec.md:153:- dispatch caches/world version;
./docs/implementation/SEMA001-semantic-completeness/C5-advanced-kinds-constraints-and-effects/05-advanced-kinds-constraints-effects-and-proofs-REVISED.md:2417:- a live reflective query that wants applicability to the current VM world must include the relevant world version/policy.
./docs/implementation/SEMA001-type-formation-and-inference/C3-advanced-kinds-constraints-and-effects/advanced-type-semantics-effects-and-proofs-spec.md:2417:- a live reflective query that wants applicability to the current VM world must include the relevant world version/policy.
./docs/implementation/SEMA006-semantic-integration-and-verification/C5-vm-bootstrap-tiering/telos-vm-bootstrap-tiering-technical-spec.md:153:- dispatch caches/world version;
./docs/completion-planning/static-evaluation/S01-R-const-declaration-semantic-closure.md:433:  - reject old semantic-world versions for static-call-contract use.
./docs/completion-planning/static-evaluation/C00-static-callable-execution-integration-contract.md:1574:| `telos-compiler-artifact/src/semantic/world.rs` | A01/A02 | semantic-world versioning |
./docs/implementation/SEMA005-semantic-products-and-reflection/C2-reflection-and-semantic-presentation/reflection-api-and-capabilities-spec.md:259:- bump runtime dispatch world version merely because of descriptor memoization;
./docs/specs/vm/vm-execution-model.md:174:world version
./docs/specs/typing/runtime-reflection.md:46:`Typing.current` and `TypingContext.new()` acquire a `RuntimePublic` query context. `Typing.contextFor(_)` acquires a context for an explicitly selected profile or capability set and returns a `TypingResult`. A context exposes its profile, capabilities, semantic-model version, metadata snapshot, and runtime-world version. Static metadata queries remain pinned to the context's snapshot; `refresh` creates a view for current metadata. Operations that cross into the live runtime must reconcile the runtime-world version.
./docs/implementation/PERF004-value-representation/PERF004.C1-object-value-dispatch-key/PERF004.C1.P1-dispatch-key-in-value-performance.md:1873:The current global world version is coarse but correct.
./docs/implementation/PERF003-runtime-performance/C2-compilation-performance-and-efficiency/P7-R1/PERF003.C2.P7-PATCH2-remaining-canonical-semantic-authority-luna-implementation-plan.md:1946:| PATCH2 semantic-world version policy | user decision, 2026-10-16 | use semantic-world schema 3; preserve outer container schema 2 and reject semantic-world schema 2 |
```
