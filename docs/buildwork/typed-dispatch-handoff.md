# Typed dispatch and interception: handoff

Branch `next`, worktree `.worktrees/next`. Nothing committed. Uncommitted changes include the user's WIP; do not revert it.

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

## Current state (checkpoint)

- Universe build fails, exit 4 (Artifact). Current error: match coverage blocker below.
- Fixed:
  - `telos-semantic/src/types/annotation.rs`: `resolve_generic_signature` skips unbounded binders before `parameter_form`.
  - `Any#send(message)`: typed `types =` contract in `telos-core/src/primitive/object.rs`. `telos-native-surface/src/generated.rs` regenerated with `cargo run -p telos-native-surface-gen -j 2 -- --root .`. Drift gate `-- --root . --check` passes (490 records).
  - `any.telos` is unchanged from HEAD. A single label `(message: T)` already means external and internal are the same, per `docs/spec/lang/callables/arguments.md` shorthand. No source change needed.
- Workaround, remove when the blocker is fixed: `packages/universe/src/collection/map.telos` rewrites four `match` sites to `isSome`/`unwrap`: `contains`, `merging`, the key-lookup-or-throw method, and the equality method. Do not add more rewrites without listing them here.

## Blocker: coverage proof rejects `match` on a generic `Option` scrutinee

Repro: `./target/debug/telos universe build --state <STATE_DIR> --output <FILE>.telosc --plain`.

Current error:

```
match in universe:collection.map (MapKeysIter next getter) ... is blocked coverage proof: UnknownType(InferenceBlocked)
```

Remaining match sites in `packages/universe/src/collection/map.telos`: line ~218 (`MapKeysIter.next`) and line ~243 (`MapValuesIter.next`), both `match _entries.next`.

Earlier errors on the same pattern, before the rewrites: `UnknownType(UnresolvedName("V"))` at `Map.contains` and `Map.merging`.

Where to look:
- Message: `telos-core/src/modules/canonical_universe.rs:557`.
- Check: `telos-semantic/src/checker/expression.rs:8275`, `telos-semantic/src/match_semantics.rs`.
- Unresolved names come from `telos-semantic/src/types/annotation.rs:6572`.

Hypothesis, not verified: native signatures for generic classes import without the owning class's type scope. `register_native_surfaces` in `telos-semantic/src/types/native.rs:532` takes `_resolver` and never uses it, and `native_signature_for_callable` gets no resolver. `Map.get` is `native get(_ query: Any) -> Option<V>`, which would lose `V`.

Acceptance:
1. Restore the four `match` forms in `map.telos`. Remove the rewrites.
2. Universe build exits 0, including the `MapKeysIter`/`MapValuesIter` match sites.
3. `./target/debug/telos dev run docs/audit/type-system-2026-11-14/probes/ctl-run.telos` exits 0 with `stdout: 3`.

Owner: Fable. This is type-system soundness, same family as dispatch typing.
