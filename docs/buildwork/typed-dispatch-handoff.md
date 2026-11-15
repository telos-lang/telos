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

## Blocker

`telos-semantic/src/types/store.rs:1152` (`TypeStore::parameter_form`) asserts: "RecordRow-kinded type parameters must never produce TypeData::Parameter".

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
- `Message` class `call(for,with)` returns an explicit "not implemented" error (`message_of`). `Any#send(message)` is a delegation, not typed dispatch.
- ADR governance: new and renamed native bindings need an ADR amendment (TDR-0017 / 0092 / 0093 pattern). Not written.
- Earlier work, not re-run: 7 negative fixtures migrated to `MutMap`/`MutSet`/`insert`/`adding`. Wren iterator negatives still need a user decision. Language corpus not run.
- `sealed(package)` is unsupported by the parser. Confirm whether `sealed` (package scope lost) is the intent.
