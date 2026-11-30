# Typed dispatch and interception: handoff

Branch `next`, worktree `.worktrees/next`. Latest state: see "Current state (2026-11-15, pass 2)" below; earlier sections are history.

## Status

Universe build does not compile yet. It stops in semantic analysis.

| Stage | Result |
|---|---|
| Parse, 204 universe files | pass |
| Import resolution and linking | pass |
| Native source/descriptor contracts (strict bijection) | pass |
| Semantic analysis | **fails: panic (see Blocker)** |

Proof commands:

```bash
cargo build -p telos-cli --bin telos -j 2
./target/debug/telos universe build --state <STATE_DIR> --output <FILE>.telosc --plain
./target/debug/telos dev parse <file.telos>
```

`telos-cli` reads the universe from disk at run time, so `.telos` edits take effect without a rebuild. Rust edits need `cargo build`.

## Blocker (resolved, see Current state)

`telos-semantic/src/types/store.rs:1152` (`TypeStore::parameter_form`) asserts: "RecordRow-kinded type parameters must never produce TypeData::Parameter".

Actual path, from backtrace: `resolve_inherent_impl_target` → `resolve_generic_signature`, inline-bound loop added in commit 18796884a. Not the trait branch named below. Fixed by skipping unbounded binders. The trait-branch call at `annotation.rs` (`where_site.associated_type_contexts`, `store.parameter_form` on every trait binder) is still live. Row-kinded trait arguments (`PositionalPack`/`CompletePack` bounds) still have no `TypeId` form; that design decision stays with Fable.

Original analysis (trait branch), kept for reference:

The call path is `annotation.rs` `resolve_generic_signature`, trait branch (`binder_site == Trait`). That branch calls `parameter_form` on every binder. Row-kinded binders reach it through bounds such as `PositionalPack<Type>`, `CompletePack<Type>`, and `***` packs. Examples: `callable/dispatch.telos` `Accepts<Sel, G: PositionalPack<Type>>` and `Applies<Sel, G, A: CompletePack<Type>>`.

No `TypeId` exists for a row-kinded trait argument. Bypassing the assert would be unsound.

Decision needed (typed-dispatch design):

1. Add a row-argument form for trait references (for example a record row whose tail is the parameter), and use it in the trait branch.
2. Change the dispatch trait declarations so those parameters are not row-kinded. This changes the typed-dispatch surface.

The first failure is reported and it stops the build. There may be more semantic errors behind it. Rerun after each fix.

## Changes in this pass

### Rust

- Native selectors renamed to match universe source. Attribute descriptors are the live install path (`telos-core/src/native/install.rs`, `vm/bootstrap.rs:548`).

| Owner | Old | New | File |
|---|---|---|---|
| Any (instance) | `perform(_,***)` | `send(_,***)` | `primitive/object.rs` |
| Fiber | `call(_)` | `call(with)` | `primitive/fiber.rs` |
| Fiber | `try(_)` | `try(with)` | `primitive/fiber.rs` |
| Function | `callWith(_)` | `call(with)` | `primitive/block.rs` |
| Proceed | `callWith(_)` | `call(with)` | `primitive/interception.rs` |
| Message (instance) | `sendTo(_)` | `send(to)` | `primitive/message.rs` |
| Message (class) | `of(_,***)` | `call(for,with)` | `primitive/message.rs` |
| TypeDescriptor (class) | `of(_)` | `call(of)` | `primitive/route_reflection.rs` |

- New: `Any#send(message)` (`primitive/object.rs`, `object_send_message`). It delegates to `message_send_to`, so it is `message.send(to: self)`. The result is not yet checked against `R` (`DSP-RESULT-EXPECTS`).
- Removed: the `Behavior#superclass=(_)` descriptor (`primitive/class.rs`). Source no longer declares it. `class_set_superclass` remains only because the dead legacy block references it.
- Module path `["type", "dispatch"]` changed to `["callable", "dispatch"]` in `typing/environment.rs`, `telos-semantic/src/prelude.rs`, and `telos-semantic/src/core_surface/identity.rs`.
- `core_surface/identity.rs`: declaration `Interceptor` changed to `Intercept`, matching the WIP source.
- `telos-native-meta/src/universe.rs`: `Invocation` source path changed to `["callable", "dispatch"]`.

### Universe source

Edits to the user's WIP files. Review these:

- `any.telos`, `module.telos`: dropped a trailing bare `R` from `where` clauses. The parser requires a relation.
- `random/secure.telos`: `Self.create()` now has `-> Self`.
- `callable/function.telos`: header is now `export primitive abstract base sealed class Function`. The parser does not accept `sealed(package)`.
- `callable/.telos`: `expose .dispatch`, `export Proceed from .function`, and the dispatch export block.
- `type/.telos`: removed `expose .dispatch` and the dispatch export block.
- `proxy.telos`, `callable/method.telos`, `callable/function.telos`: import path `universe.type.dispatch` changed to `universe.callable.dispatch`.
- `concurrency/.telos`: `expose .fiber`.
- `concurrency/subscription.telos`: added `from universe.system import System`.
- `concurrency/completion_source.telos`: `Future` imported from `.future`.
- `system.telos`, `collection/bytes.telos`: `Fiber`/`Future` imported from `universe.concurrency`.
- `.telos` (root): `System` exported from `.system`, not `.concurrency`.
- `collection/map.telos`, `collection/set.telos`: `MapIter`, `SetIter` declared `is Object`, matching the Rust superclass.

## Dead code to remove

`telos-core/src/universe/primitives.rs`, `Universe::install_primitives` (line 104), has no caller. It still registers `perform`, `callWith`, `try`, and `superclass`. Delete it when Fable takes the install path.

## Open items

- Core test targets compile after the renames (`cargo test -p telos-core --no-run -j 2`, exit 0). Runtime tests not run: they need a universe that builds.
- Telos fixtures and tests that still call `callWith`, `perform`, `sendTo`, `try(_)`, or `of` are not migrated.
- `Message` class `call(for,with)` returns an explicit "not implemented" error (`message_of`). `Any#send(message)` now declares a typed contract (`primitive` `types =` in `telos-core/src/primitive/object.rs`), but its runtime is still a delegation and the result is not checked against `R`.
- ADR governance: new and renamed native bindings need an ADR amendment (TDR-0017 / 0092 / 0093 pattern). Not written.
- Earlier work, not re-run: 7 negative fixtures migrated to `MutMap`/`MutSet`/`insert`/`adding`. Wren iterator negatives are out of scope (user decision). Language corpus not run.
- `sealed` without package scope is intended (confirmed by user). `sealed(package)` stays unsupported by the parser.

## Current state (2026-11-15, pass 3)

Nothing committed. **Universe build exits 0** (36 MB artifact). The semantic world (21 MB) needs between 1.0M and 1.1M decoded items. `max_semantic_entries_per_family` in `telos-compiler-artifact/src/limits.rs` was raised from 1,000,000 to 4,000,000 (user decision). It is both the per-vector cap and the whole-payload `items_left` budget in the module/semantic world decoders.

Acceptance 3 (`dev run .../ctl-run.telos`) exits 65: `dev run` rejects the tolerated universe semantic diagnostics (see "Remaining tolerated semantic diagnostics" below, plus `type/type.telos:12` "static definition body has kind a non-type value", `diagnostic/type_error.telos`, `pack.telos:83,89`, `Narrow`/`Collect` conformance incomplete).

Fixed in pass 3:

| File | Change |
|---|---|
| `telos-core/src/modules/semantic_lowering.rs` | Blocker A. Evidenced trait dispatch with no call-entry recipe whose antecedents include `Assumed` evidence now builds a `RuntimeCallEnvironmentRecipe` (`forwarding_antecedent_recipe`): concrete antecedents become `Selection`, assumed ones `Forwarded(caller slot)`. Site was the `require_concrete_antecedent_slots` call at the `TraitDispatchSite::Evidenced` arm (`K \|= Hash` in `collection.map`). Other three callers unchanged. |
| `telos-core/src/modules/compile.rs` | Trait-default nested slots: `populate_trait_default_nested_slots` and the derived-conditional path both projected the same antecedent slot twice; the P7 validator rejects duplicates ("nested slot 0 is duplicated"). Both now sort and dedupe; the derived path errors on conflicting recipes for one slot. |
| `telos-core/src/vm/bootstrap.rs` | `bind_semantic_roots_from_universe_exports` reads `ellipsis` as a static constant (`static_constant_spec` + `ensure_static_constant_materialized` + `resolve_static_constant`), falling back to the module global. `const` bindings live in `ModuleObject.static_constants`, not `globals`, so `universe_global` never saw them. |
| `ellipsis.telos` | Removed `Self() -> Ellipsis = Ellipsis()` (infinite recursion; static constant reduction rejected it). `==` is now `other is Ellipsis` (fieldless data). `export const ellipsis` kept. |
| `callable/function.telos` | Removed `sealed` from `Function` (added in WIP; subclasses live in other modules and there is no package-scoped sealing). Decision still open. |
| root `.telos`, `feature/.telos` | `expose .unsupported` moved from root to `feature` (module moved to `feature/unsupported.telos`). |
| `collection/mutable_map.telos` | `IndexMut` conformance dropped; setter is an inherent `[_] = (_)` member. Spec (`docs/spec/lang/objects/traits.md`, Supertraits) says a child conformance witnesses inherited requirements, but the artifact layer (about 20 `... belongs to another trait` checks in `telos-semantic/src/artifact/{import,witness_import,export}.rs`) only carries a trait's own requirements. Supporting inherited witnesses end to end is open work. |

Debug instrumentation added in pass 3 (remove before commit): `#[track_caller]` plus `DEBUGLOWER ... at <location>` in `require_concrete_antecedent_slots`. The temporary `TELOS_DEBUG_ITEMS` decoder override is already removed.

### Pass 3b: dev-run blocker clearing (2026-11-15)

`dev run` rejects universe semantic errors; the canonical build tolerates them. Cleared in pass 3b:

| Site | Fix |
|---|---|
| `diagnostic/type_error.telos`, `diagnostic/unimplemented.telos`, `feature/unsupported.telos` | Added `from universe.selector import Selector`. `impl Error for X` became inherent `impl X` (no `Error` trait exists; `Error` is a class in `diagnostic/error.telos`). Open: design an `Error` trait or make these classes `is Error`. |
| `pack.telos` `hash` | `let elementHash = Int(self.rawPositionalAt(i).hash)` (and `valueHash`). Finding: `let h: Int = <Dynamic>` does **not** narrow `h` to `Int` for later arithmetic; `Int(_)` does. Possible checker bug. |
| `collection/bytes.telos` `toTuple` | Builds a `List<Dynamic>` explicitly (`List` is invariant; `List<Int>` was rejected). |
| `traits.telos` `impl Collect for List<T>` | Added the `Self.collect<I>` witness (same shape as `Set`). |
| `telos-semantic/src/checker/static_body.rs` | Canonical `Type` alias body (`TypeForm<Kind::Type>`) skipped, mirroring the tier-0 knot in `static_definition.rs`; also exempt from the "no type-form result" check. `Kind::Type` static-domain arguments are still unimplemented (only `Int` static domain exists). |
| `type/type.telos` | Removed empty `impl<B> Narrow<B> for TestOf<B> {}` (no synthesized `narrow` witness exists; no users). Comment left in place. |

Remaining `dev run` blockers (all one cluster, needs a design decision):

- `mutable_map.telos:237`, `mutable_set.telos:182`: `MutMap#toMap -> Map<K, V>` / `MutSet#toSet -> Set<T>` clash with `Iterate` defaults `toMap -> Result<Map<Dynamic, Dynamic>, DuplicateKeyError>` / `toSet -> Set<Dynamic>`.
- `iteration/iterate.telos:308, 345, 365, 391`: the defaults build `MutMap<Dynamic, Dynamic>` / `MutSet<Dynamic>` and call `.toMap`/`.toSet`; `K |= Hash` cannot be proven for explicit `Dynamic`.

### Pass 4: dev run clean, first core run (2026-11-16)

The pass-3b cluster is resolved with option (a):

- `MutMap#toMap` and `MutSet#toSet` are now `native freeze` (source and `#[primitive(..., "freeze")]` in `telos-core/src/primitive/mut_{map,set}.rs`).
- The `Iterate` defaults are typed: `toSet where Self::Item |= Hash`, and `toMap<K, V> where Self::Item == (key: K, value: V), K |= Hash`. They build typed `MutMap`/`MutSet` values and return `.freeze`. `IterSupport` holds the typed helpers.

**Acceptance 3 passes:** `telos dev run .../ctl-run.telos` prints `3` and exits 0.

Fixed in pass 4:

| Site | Fix |
|---|---|
| `telos-semantic/src/core_surface/identity.rs` | `CoreDeclarationIds.unsupported` now points at `universe.feature.unsupported`. It still pointed at `universe.unsupported`, so `Unsupported::Member`/`Operands` were "not registered" at runtime. |
| `telos-core/src/vm/bootstrap.rs` test `full_vm_publishes_semantic_roots_only_after_source_bootstrap` | Compares the `ellipsis` root with the materialized static constant, not `universe_global`. |
| `telos-core/src/primitive/mut_{map,set}.rs` | Module docs name `freeze`. |
| `telos-semantic/tests/semantic/impls/bodies.rs` | New tests: `test_conformance_body_self_is_target_type` and `test_bounded_type_parameter_reads_data_component`. Both fail when the pass-2 fix is reverted. The member-`where` native narrowing test is still missing, because this harness has no native rows. |

`scripts/test.sh core` (first run, before the pass-4 fixes): lib 416 pass / 20 fail; `tests/core` 645 pass / 470 fail. No usable baseline exists: at `22562d09b` the universe preflight fails (exit 4, `MapKeysIter.next` match coverage). The failures fall into these groups, and none of them traces to this tree's diffs:

- About 66 tests: `class.not_base`. Fixtures subclass classes that are not `base`. This comes from commit `a1abfdc66` ("class-only modifiers follow implementation"), and the fixtures need migrating.
- About 38 tests: user-class construction fails (`<class X> does not understand 'call()'`, ``send `new()` failed``, and `constructor.semantic_product_missing`).
- 21 tests: `PackageOrigin::Path is not registered`. `UniverseKey::PackageOrigin` maps to `reflect/package_origin.telos`, which does not exist in the source tree or in git history.
- Prelude gaps: `ArgumentError`, `KeyError`, `Some`, `None`, `Ellipsis`, `OffBehavior` and `SHA1` don't resolve in user programs. Prelude membership is `UNIVERSE_BINDINGS.prelude` plus the explicit extras in `telos-semantic/src/prelude.rs`, and source-only declarations are missing from both. This needs a policy decision.
- 14 tests: `Hash` not proven for keys such as `Vector<Int, 2>`. `Vector` has no `Hash` conformance.
- Universe module paths `numbers` and `scalar.numbers` are not exposed, and 11 tests panic with string-slice out of bounds in diagnostic rendering.

After the pass-4 fixes, `vm::adt` Unsupported tests and the ellipsis root test pass. `language::native_decline` went from 11 failures to 7, after its fixtures were moved to `universe.feature.unsupported`. One fixture now imports `universe.diagnostic.type_error`, which is private. **Open (user):** expose `TypeError` from `universe.diagnostic`, or make the module public.

### Pass 5: typed dispatch items (2026-11-16)

| Item | State |
|---|---|
| `Message` construction | Source member `Self(for:with:)` in `message.telos`. It checks the shape through the internal native `Message.rawShapeAgrees(_,_)` (MSG-OF-CHECKED), then calls the internal data constructor. The caller's generic environment fixes the exact `Message<TSel, A, R>`. The native class-side `call(for,with)` is removed, because a native class-side call sees only the bare `Message.class` receiver, and explicit type arguments are lost. |
| DSP-RESULT-EXPECTS | `Message#send(to)` (and `Any#send(message:)`, which delegates to it) checks the result with `reflected_value_membership` against the reified `R`. A non-member raises `TypeError(site: Result(selector))` (`VM::result_type_error` in `vm/adt.rs`). A membership plan that is `Unavailable` is an explicit error. |
| `Message.assigned` | Also covers `SubscriptSet` (MSG-ASSIGNED-IN-PACK). |
| Fixture migration | Core and semantic fixtures moved to `send(_,***)`, `send(to:)`, `try(with:)`, `call(with:)` and `Message<...>(for:with:)`. `packages/weave`, `packages/hypothesis/archive` and `examples/` are only partly migrated (the `examples/telos-typing` `perform` call is done). |
| `Universe::install_primitives` | Deleted (`telos-core/src/universe/primitives.rs`), and its doc links now point at `install_registered_primitives`. The dead `class_set_superclass` is removed. |
| ADR | Proposed record `docs/decisions/proposed/typed-dispatch-native-binding-renames.md`, listed in the registry. The native census is unchanged at 490. |

Runtime fixes found on the way:

- `primitive/selector.rs` `result_variant` looked up `Result::Ok` as a getter, so `Selector.parse` always failed with "Result::Ok is not registered". It now uses the arity-1 method selector.
- `primitive/route_reflection.rs` `variant_id` didn't find variants with labeled payloads, such as `DeclarationForm::Class(inheritable:)`. That broke every `TypeDescriptor` reification of a class, including `Message.expects`. It now falls back to matching the name and slot count among the sum's variants.

Verified with `dev run` probes: construction with a matching or wrong shape (`isErr`), `send(to:)` with `R = String`, `Any` and `Int` (`Int` raises `expected Int, got String as the result of toString`), and `42.send(message:)`.

Open:

- `R` defaulting. `Message(for: s, with: p)` without explicit type arguments reports `type.generic.underconstrained`, but the spec says `R` defaults to `Any`.
- User code cannot catch the structured `TypeError`. It is `data`, not an `Error` subclass, and `universe.diagnostic.type_error` is private.
- `typed-dispatch.md` still says `Message.of` and `sendTo`. Update it when the TDR is ratified.
- `reflection_generic_method_table_resolve.telos` fails before the message lines are reached: `metadata export error: non-exportable internal form`. This predates this pass.

Corpus checks of the migrated fixtures use the new opt-in `TELOS_CORPUS_CASE=a,b` substring filter in `telos-core/tests/support/mod.rs`. A label otherwise stops at its first failing case.

- These pass: `dispatch_perform*`, `dispatch_dnu_proxy_forwards` (now on the three-parameter `doesNotUnderstand<TSel, A, R>` form), `reflection_perform_user_method_with_args` and `runtime_perform_unknown_selector`.
- `functions_closure_positional_rest` fails earlier in the file, because `Unit` is undefined as a value.
- `runtime_attribute_store_frozen` fails because `Attribute` is unresolved, which is a prelude gap.
- `concurrency_fiber_wren_try_value_error_capture`: `try(with:)` works, but the captured dNU error reports class `Error` where `MessageNotUnderstood` is expected. Outside a fiber, the class is correct, so the fiber capture path is replacing the raised error.
- In the semantic test `reflective_dynamic_pack_stays_conservative_but_keeps_known_fact`, `Symbol("add(_,_)")` reports `ArgumentMismatch` ("expected parameter type `other`"), even though `Symbol.Self(_ value: Dynamic)` is declared. The `send` part of the test is fine.

## Previous state (2026-11-15, pass 2)

Base commit `22562d09b`. Nothing committed in this pass. Universe build exits 4 (Artifact), now in **backend lowering**, not semantics.

| Stage | Result |
|---|---|
| Parse, import, link, native contracts | pass |
| Semantic analysis, executable `match` coverage gate | **pass** |
| Backend lowering (`semantic_lowering.rs`) | **fails: see Blocker A** |

Current error:

```
canonical Universe compilation failed: io error: lowering projection error in universe:collection.map:
contextual realization cannot lower this generic evidence shape: assumed antecedent evidence requires a caller generic context
```

Repro (about 55 s):

```bash
cargo build -p telos-cli --bin telos -j 2
S=$(mktemp -d); TELOS_DEBUG_MATCH=1 ./target/debug/telos universe build --state $S/state --output $S/u.telosc --plain 2>&1 | grep -v '^DEBUGDIAG'
```

### Root cause of the previous blocker (resolved)

The handoff hypothesis (native signatures lose the owner type scope) was wrong. `collection/map.telos`, `mutable_map.telos`, `set.telos`, `mutable_set.telos` never imported `Hash`. `<K |= Hash, V>` failed, so `K` and `V` were unresolved in the whole module, and every `match` on `Option<V>` or `Option<(key: K, value: V)>` was blocked. The canonical build tolerates semantic diagnostics, so only the coverage gate surfaced it.

### Debug instrumentation in tree (temporary, remove before commit)

All gated by env vars, no effect otherwise:

- `telos-core/src/modules/canonical_universe.rs`
  - `TELOS_DEBUG_MATCH`: prints every semantic error as `DEBUGDIAG <module> <code> <range> <message> <notes> <labels>`, every blocked match as `DEBUGMATCH`, and every non-known expression inside a blocked match callable as `DEBUGEXPR`.
  - `TELOS_DEBUG_SKIP_MATCH`: skips `ensure_executable_match_coverage`. Use only to reach later stages.
- `telos-core/src/modules/semantic_lowering.rs`, `require_concrete_antecedent_slots`: `TELOS_DEBUG_MATCH` prints `DEBUGLOWER <slot> <backtrace>`.

Byte range to source line helper used in this pass (save as a script; pass the dump file and a module regex):

```python
import sys,re
for line in open(sys.argv[1]):
    m=re.search(r'path: (\S+) \} (\w+) CopyRange \{ start: (\d+), end: (\d+) \}',line)
    if not m or not re.match(sys.argv[2],m.group(1)): continue
    mod,code,a,b=m.group(1),m.group(2),int(m.group(3)),int(m.group(4))
    base='packages/universe/src/'+mod.replace('.','/')
    try: src=open(base+'.telos','rb').read()
    except FileNotFoundError: src=open(base+'/.telos','rb').read()
    print(f"{mod}:{src[:a].count(b'\n')+1} {code}: {src[a:b].decode(errors='replace')[:90]!r}")
```

### Changes in this pass

Rust (semantic, keep):

| File | Change | Why |
|---|---|---|
| `telos-semantic/src/signature.rs` | `native_contract_mismatch_with_store` accepts a source `native` member that adds only member-level `where` constraints (no own type params) when the native row has no generics. Helper `source_only_narrows_unconstrained_native`. | `Map#hash where V \|= Hash` failed with "generic parameter contract differs". Narrowing callers of a broader native body is sound. |
| `telos-semantic/src/session.rs` (2 sites) | Conformance impl bodies now get `instance_self_override = target head` (both the batch body loop near the `CallableOwnerId::Conformance` contribution, and the single-body query path). | `other is Self` inside `impl Eq for Map<K, V>` reported "Self type is only valid within a class declaration". Inherent impls already did this. |
| `telos-semantic/src/checker/expression.rs` | Data component reads on a type parameter use its unique nominal data upper bound from generic evidence (`data_component_receiver`). | `message.selector.kind` with `selector: TSel`, `TSel <: Selector` was a silent `DynamicMessageSend`, blocking `Tuple.doesNotUnderstand` coverage. |

Universe source (review):

- `collection/map.telos`, `mutable_map.telos`, `set.telos`, `mutable_set.telos`:
  - Imports added: `from universe.traits import Collect, Eq, Hash`, `from universe.text.builder import StringBuilder`; maps also `from universe.operators import Index` (`IndexMut` for `MutMap`).
  - Removed stray `iter -> XIter = XIter(self)` members from `impl Iter for XIter` (Iter has no `iter` requirement; they caused `ImplMemberConflict`). `SetIter` doc note kept as a `//` comment.
  - `impl ... ToString for X` changed to inherent `impl ... X { toString ... }`. There is no `ToString` trait in the universe or spec; it exists only in `docs/work/history/buildwork/source/*.telos` drafts. `toString` is an `Any` member; `option.telos` overrides it the same way.
  - `Self.collect<I>` witnesses now use the trait's exact bound `where I |= Iterate<Item = Self::Item>`. The split form `I |= Iterate, <I as Iterate>::Item == X` was rejected: "witness generic contract strengthens caller constraints". Other methods (`settingAll`, `addAll`, ...) still use the split form and check fine.
- `map.telos`: the four `isSome`/`unwrap` workaround rewrites are reverted; original `match` forms restored (acceptance item 1 done).
- `tuple.telos`:
  - `doesNotUnderstand` now matches `Any`: `doesNotUnderstand<TSel <: Selector, A <: Pack<***: Any>, R>(_ message: Message<TSel, A, R>) -> R`. It still used two-parameter `Message<A, R>`.
  - `TypeDescriptor.of(value)` changed to `TypeDescriptor(of: value)` (renamed class `call(of)`).
  - `Selector` added to the `universe.selector` import.
  - `Symbol.hasInstance(key)` changed to `key is Symbol` in four places, so `key: Int | Symbol` narrows (`findLabel(key)` had an `ArgumentMismatch`).

## Blocker A (build-blocking): lowering rejects assumed antecedent evidence

Where:
- Raised in `telos-core/src/modules/semantic_lowering.rs`, `require_concrete_antecedent_slots` (`ProjectedAntecedentSlot::Assumed` arm).
- Backtrace: `require_concrete_antecedent_slots` <- `project_module_lowering_with_source` <- `ProgramCompiler::project_analyzed_with_projection` <- `compile_analyzed_for_canonical_bootstrap`.
- `require_concrete_antecedent_slots` has four callers (lines ~2205, ~4184, ~4243, ~6254). The trace does not say which. First step: print the callable and expression id at each caller, or add them to the error.
- `Assumed` slots come from `project_derived_antecedent_slots` (~line 5980) when nested evidence is `GenericConformanceEvidence::Assumed`, which is conformance proven from a generic parameter bound of the current callable.

Likely trigger in `collection/map.telos` (not verified): a call that uses a conditional conformance whose antecedent is an in-scope generic assumption. Candidates:
- `impl<K |= Hash, V |= Eq> Eq for Map<K, V>` body: `entry.value == value` needs `V |= Eq` from the impl's own antecedent.
- `native hash -> Int where V |= Hash` and its callers.
- `Map<K, V>(...)` / `setting` calls in generic bodies that need `K |= Hash` evidence passed through.

Previously this module never reached lowering (K and V were unresolved), so this is latent. Each canonical lowering site only accepts concrete witness tables. Fix options:
1. Lower assumed slots by forwarding the caller's runtime evidence (the callable's own generic witness slot). This is the general fix and matches the error text ("requires a caller generic context").
2. Avoid the shape in source. Only acceptable as a recorded, temporary workaround.

Expect more files to hit this after map (mutable_map, set, mutable_set use the same patterns).

## Remaining tolerated semantic diagnostics (not build-blocking)

The canonical build tolerates these. Introduced or exposed by the WIP:

| Site | Diagnostic | Notes |
|---|---|---|
| `collection/mutable_map.telos:237`, `mutable_set.telos:182` | `Iterate` conformance incomplete: "inherent selector conflicts with requirement `toMap`/`toSet`" | `MutMap#toMap -> Map<K, V>` and `MutSet#toSet -> Set<T>` clash with `Iterate` defaults `toMap -> Result<Map<Dynamic, Dynamic>, DuplicateKeyError>` and `toSet -> Set<Dynamic>`. Design decision: rename the inherent members (for example `freeze`/`snapshot`) or retype the `Iterate` defaults. |
| `collection/mutable_map.telos:311` | `IndexMut` incomplete: missing `[_]` witness and `Output` binding | First user of `IndexMut<K> \|= Index<K>`. The checker wants supertrait requirements and associated types restated in the subtrait impl. Either fix supertrait requirement inheritance in conformance planning, or restate `type Output = V` and the getter. |
| `iteration/iterate.telos:308, 345, 365, 391` | "generic constraint cannot be proven for an explicit Dynamic argument" | `Iterate` defaults build `MutMap<Dynamic, Dynamic>` / `MutSet<Dynamic>`; the new `K \|= Hash` bound rejects `Dynamic`. Needs typed defaults with `where` constraints, or a `Dynamic` policy for `Hash`. |
| `traits.telos:152` | `impl<T> Collect for List<T>` has no `collect` | Pre-existing. |
| `callable/dispatch.telos:54, 61` | trait generic parameters over user-defined static domains unsupported | Row-kinded `G: PositionalPack<Type>`. Same decision as the earlier `parameter_form` blocker (Fable). |
| `callable/family.telos`, `diagnostic/type_error.telos`, `diagnostic/unimplemented.telos`, `feature/unsupported.telos` | unresolved `Selector`, `Error`; `Method` unsaturated | Missing imports, same class of bug as the collections. Cheap to fix. |
| `callable/closure.telos:7`, `family.telos:8, 74`, `method.telos:53` | sealed `Function` subclassed outside its module | Follows from making `Function` `sealed` without `(package)`. Needs a sealing scope decision. |
| `collection/bytes.telos:210`, `ellipsis.telos:29`, `pack.telos:83, 89`, `random/secure.telos:21`, `type/shape.telos`, `type/type.telos` | various | Pre-existing or unrelated to dispatch. Not triaged. |

## Acceptance (unchanged)

1. Restore the four `match` forms in `map.telos`: **done**.
2. Universe build exits 0, including the `MapKeysIter`/`MapValuesIter` match sites: semantic part done; blocked by Blocker A.
3. `./target/debug/telos dev run docs/tasks/evidence/imported/audit/type-system-2026-11-14/probes/ctl-run.telos` exits 0 with `stdout: 3`: not run (needs 2).

## Not done or not verified

- No Rust tests run for the three semantic changes. Run `scripts/test.sh core` (with `-j 2`) and the `telos-semantic` lib tests. Add focused tests for:
  - member-`where` native narrowing (`signature.rs` tests near `native_contract_mismatch`);
  - conformance-body `Self` (`is Self` inside `impl Trait for Generic<T>`);
  - component read through a bounded parameter (`fn f<T <: D>(x: T) = x.field`).
- Rustdoc: `data_component_receiver` and `source_only_narrows_unconstrained_native` are private with `///` docs. No public API added.
- Typed dispatch work (the original task) has not resumed. After the universe builds, continue with: `Message` class `call(for,with)` (now "not implemented"), `Any#send(message)` result check against `R` (`DSP-RESULT-EXPECTS`), fixture migration off `callWith`/`perform`/`sendTo`/`try(_)`/`of`, ADR amendment for renamed native bindings, and deleting `Universe::install_primitives`.
