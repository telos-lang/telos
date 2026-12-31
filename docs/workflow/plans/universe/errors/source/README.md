# Telos error source

This directory implements the [eleven decisions](../decisions.md#ratification-register) as a Universe source overlay, an isolated Rust crate and a parser patch. The overlay contains replacement modules and a [collection migration patch](collections.patch). The patch applies only to a disposable copy and fails if an input hunk has drifted. [verify.py](verify.py) supplies unchanged files from the current checkout and assembles a full package. The production toolchain still expects the old error ABI.

## Run the reference checks

Run from the repository root with Python 3.11 or later, the pinned Rust toolchain and cached Cargo dependencies.

```sh
python3 docs/workflow/plans/universe/errors/source/verify.py
```

The command assembles the package, checks for retired error classes and constructors, and parses every source and test file with this checkout's `telos-ast`. It runs the Rust integration tests offline. It then copies the parser into a temporary directory, applies the [syntax patch](rust/preview/syntax.patch) there and tests the new syntax. Temporary builds and assembled files disappear on exit.

To inspect a complete package, give the command a new destination. It refuses to overwrite an existing directory.

```sh
out=$(mktemp -d)
python3 docs/workflow/plans/universe/errors/source/verify.py --assemble "$out/universe"
```

The output includes `Archon.toml`, all module roots, the library and registered test modules. The assembly uses the live [protocol](../../../../../../packages/universe/src/diagnostic/protocol.telos) for the canonical trait and re-exports it from the replacement error module. Compare concurrent edits in the live package before promoting a module.

## Follow one failure

[The decoding tests](universe/tests/testing/errors/experience.telos) use the three bytes `C3 A9 FF`. The byte offset is 2 even though one Unicode scalar precedes the invalid byte.

1. [Bytes](universe/src/collection/bytes.telos) and [String](universe/src/string.telos) share the strict decode result. The [native adapter](rust/src/native.rs) copies the valid prefix length and optional invalid length out of the decoder. The [text error](universe/src/text/errors.telos) has no reference to the input.
2. [Result](universe/src/result.telos) keeps the typed error. `get()` raises it. `unwrap` on a failure raises `UnwrapError` with the payload. [Option](universe/src/option.telos) keeps ordinary absence separate.
3. [Report](universe/src/diagnostic/report.telos) adds context and a recovery instruction. [Cause search](universe/src/diagnostic/search.telos) still finds the original `Utf8Error`. [Console entry points](universe/src/diagnostic/render.telos) distinguish strings, writer output and flushed stderr.
4. [The Rust integration test](rust/tests/recipes.rs) parses the actual `Utf8Error` declaration, binds its template, decodes those bytes and compares the live and frozen renderers. [Runtime tests](rust/tests/runtime.rs) check the complete report, including its newline and sink failures.

```text
error[E_TEXT_UTF8]: reading deploy.toml
  caused by: invalid UTF-8 sequence at byte 2
  help: save deploy.toml as UTF-8 and retry
```

[The five scenarios](universe/tests/testing/errors/scenarios.telos) cover binary frames, HTTP retry policy, checkout with two I/O sites, deployment configuration and a class-based authentication adapter. Service operations are explicit callback parameters. The [syntax example](rust/preview/language.telos) uses `?` and binds a payload plus its occurrence. The Universe modules use `match` and ordinary callbacks so their syntax can be checked independently.

## Source map

| Area | Telos | Rust |
|---|---|---|
| Error evidence, classes, occurrences | [Error and AnyError](../../../../../../packages/universe/src/diagnostic/protocol.telos), [BaseError and Raised](universe/src/diagnostic/error.telos) | [Checked dispatch, Dynamic boundary and projection](rust/src/bridge.rs) |
| Attributes and tooling | [Constructor routes](universe/src/diagnostic/attributes.telos) | [Template binding and publication](rust/src/recipe.rs), [completion, hover and rename](rust/src/assist.rs) |
| Capture, handlers and cleanup | [Function](universe/src/callable/function.telos), [Closure](universe/src/callable/closure.telos) | [Transfer, pending cleanup, trace roots and displacement](rust/src/control.rs) |
| Return propagation | [Result](universe/src/result.telos), [Context](universe/src/diagnostic/report.telos) | [Evidence selection and two-branch lowering](rust/src/flow.rs), [lowering tests](rust/tests/flow.rs) |
| Asynchronous failure | [Future](universe/src/concurrency/future.telos), [Fiber](universe/src/concurrency/fiber.telos), [CompletionSource](universe/src/concurrency/completion_source.telos) | [Immutable trace views](rust/src/control.rs) |
| Rendering | [Formatting options and sinks](universe/src/diagnostic/render.telos) | [Bounded layout, hints and writer delivery](rust/src/render.rs) |
| Universe migration | [Diagnostic exports](universe/src/diagnostic/.telos), [root exports](universe/src/.telos), [migration table](../migration.md) | [Strict UTF-8 and selector adapters](rust/src/native.rs) |

A future stores either a rejected value or a captured occurrence. Reading `outcome` projects the value. An awaiter of a thrown failure rethrows the captured occurrence. An awaiter of a plain rejection starts a new occurrence. `inspectFailure` lets the buffered writer restore its pending suffix without turning a rejection into a successful callback result.

## Evidence and integration boundaries

This draft used the working tree based on `201284b75`, including local edits. The reference check parsed 314 Telos files across 279 library modules and 35 test files. The assembled library contains no descendant of the former `Error` class. The 29 Rust integration tests covered 74 recipes in the source overlay. Five additional tests exercised the [parser preview](rust/preview/syntax.rs). The 16 new Telos tests are written and parsed. They still need execution with a matching runtime image.

The [production acceptance gates](../verification.md) remain open. The following interfaces delimit what the reference tests can establish.

- Semantic analysis. `Semantics` accepts resolved identities, components, static constants and formatter witnesses. The tests supply fixture identities and evidence. Production must issue them from the semantic database, check exact selector contracts and generic coherence, and publish the generated implementations, references and artifact dependencies in one revision. `assist.rs` returns source edits and suggestions for the editor adapter.
- Lowering. The preview preserves handler types, the synthetic try boundary and the postfix token. `Backend` receives a checked Result shape and emits a failure return and a success continuation. The compiler must consume the new expression variants and lower them through its own checked-body and bytecode owners.
- VM and native surface. `Dispatch` and `Payload` require real witness dispatch and rooted guest handles. Register `Error.raise`, `Raised`, `Traceback`, `Fiber.raised`, strict `Bytes.rawUtf8` and `renderDiagnostic` with the matching image. Connect the frame visitor to suspended activations and insert await boundaries at the actual await site. Preserve the configured console sink and use frozen projections on the uncaught path. The structured host event encoder remains with its existing owner.
- Migration. Unknown positions and OS codes stay absent. The selector adapter preserves the current strict decoder's classifications. It does not infer a byte offset or declare a duplicate label invalid when the decoder supplies no such failure. [Production migration](../implementation.md) must pair each changed constructor, native result and generated check with its producer and consumer tests.

Start production verification with the dynamic typed-route miss in [experience.telos](universe/tests/testing/errors/experience.telos) and the [first experiment](../verification.md#first-experiment). Check the expected union, actual type, selector and slot through a root catch before enabling the full migration.
