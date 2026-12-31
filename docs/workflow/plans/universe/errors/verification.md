# Acceptance matrix

**G1 has a [baseline and decision map](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md). G2–G9 remain open.** The [reference checks](source/README.md#evidence-and-integration-boundaries) cover parsing and isolated Rust behavior. [D1–D11](decisions.md#ratification-register) settle the design. The checks below establish evidence for [T1–T9](implementation.md). A source citation identifies an owner or an existing test, not a passing result. Each receipt needs the revision and local delta, toolchain and image, exact selector, selected count, result, first diagnostic on failure and relevant output. Record which runs used source, strict artifacts or a fresh process with the provider removed.

## First experiment

Start with a dynamic call that misses a present typed route. Reuse the setup in [native_decline.rs](../../../../../telos-core/tests/core/language/native_decline.rs) for `typed_route_miss_raises_catchable_structured_type_error`. Retain the expected type, actual type, exact selector and slot before adding anything new.

| Step | Change just this variable | Required observation |
|---|---|---|
| 1 | Place a root catch around the current miss | Recover the original `TypeError` and its complete site, with no fallback send |
| 2 | Add an unrelated handler inside the root | Miss preserves payload, first location and type. No user `is` override runs |
| 3 | Add a visible `on TypeError` handler and its two-argument form | Refined type and `raised.error` describe the same value. One invocation, no root recovery |
| 4 | Pass the value through `throw`, `.raise()` and a packed `AnyError` | Same formal witness and classification. Distinct new occurrences at the written ranges |
| 4a | Pass through a proxy that exposes the canonical terminating route and records each interception | One interception for each of the two forms, in separate trials. No direct call to the hidden target. A capability without the route cannot recover it through `throw` |
| 5 | Add inner cleanup before the catch, allocate and suspend in cleanup | One cleanup, no lost origin, dangling roots or duplicated frames |
| 6 | Raise in cleanup | New failure wins. Original occurrence is displaced, not a cause. Final catch sees the winner |
| 7 | Change the operation to a class-based raise, normal return, private decline and fatal fault in turn | Class adapter works. Normal return stays normal. Decline follows its probe. Fatal bypasses handlers and cleanup |
| 8 | Consume the same provider from an artifact-only fresh process | Same payload, decisions, visibility, cause and output. No source lookup or provider recompilation |

Do not introduce annotation synthesis as a prerequisite for this experiment. If typed membership or capture cannot be represented, isolate that issue before migrating the library.

## Test obligations by gate

| Gate | Positive cases | Negative or discriminating control | Evidence owner |
|---|---|---|---|
| G1 | Current class hierarchy, class aliases, existing Result selectors, current printed text and source sites | Record existing discrepancies such as native selector errors and invalid UTF-8 beyond byte zero | Source inventory and focused prior-image fixtures |
| G2 | Handwritten product, sum, explicit subclass, generic `E`, `AnyError` and upcast group. `Never` joins and handler-local flow | Non-error variable, literal, fake `raise`, unbound generic, colliding component, unrelated attribute, attempted override and forged declaration | Parser, semantic identities and compiler projection |
| G3 | Handler order, catch-all hygiene, exact applied cases, two bindings, nested cleanup, abort, yield/resume, missing source | Inaccessible case, wrong generic application, bad arity, repeated catch, handler raises again, failed cleanup, terminal faults | VM controls, membership, root tracing and language corpus |
| G4 | Result combinators, Option conversion, lazy producers, notes and wrong-case payloads. Callback recovery and all-settled | `Result<Int, String>` still works, `get()` unavailable, no accidental flatten, `Ok(errorObject)` not a failure, double settlement loses | Universe source tests and async/collection corpus |
| G5 | Each of the five examples, renamed import, positional field with local name, overloaded variant base, conditional format evidence, manual Display and Debug | Missing recipe, wrong component, unsupported flag, duplicate code, cause in message, invalid template call, optional conversion, alias overlap, partial publication | Semantic, diagnostic ranges, attribute transaction and artifact equivalence |
| G6 | All console destinations, code lookup, application context, visible spelling suggestion, actual trace and JSON output | Secret sentinel, private members, opaque formatter, cycle, truncation, failed sink, user formatter raises, no terminal, no source | VM sink, CLI, Archon, LSP, TelosDoc and extension |
| G7 | Every ledger row, direct source and native construction, exact fields, correct broad and narrow catches, explicit exports and adapters | Distinct old catches never merge accidentally. No partial collection mutation, swallowed close, overwritten timeout or changed assertion classification | Family owner plus package boundary |
| G8 | Identity and unique conversions, explicit `mapErr` equivalent, nearest callable return and left-to-right evaluation | Ambiguous or two-hop conversion, unsupported Option, `?.`, `??`, optional labels, synthetic `try` boundary, incompatible return and Dynamic | Parser, type/flow, lowering, source and artifact execution |
| G9 | Cold, incremental, strict Universe, published provider, source-denied fresh process, matching older release pair | Stale schema, missing witnesses, corrupt references, inaccessible metadata, mismatched catalog, attempted source fallback and stale editor fixes | Artifact validator, release owner and compatibility corpus |

### Behavioral oracles that are easy to miss

- **Mediation.** Compare direct, generic, existential and intercepted access to a conforming value. An interceptor that forwards must observe the same operation for `throw e` and `e.raise()`. Preserve the source site of each operation. A transformed surface with a returning `raise()` loses the terminating contract. Reject its use as evidence for `throw` and retain its ordinary return type on a normal send. A same-spelled method alone cannot satisfy D1. Repeat through artifact consumption.
- **Conversion.** Use distinct counters for receiver, first argument, failed operand, conversion and following argument. Failure must read `1, 1, 1, 1, 0` with a converting `?`. Success must read `1, 1, 1, 0, 1`. A direct Result return creates no raise or trace.
- **Cleanup.** With inner `on A` raising `B` and an outer `on B` recovering, record `body, A, B, cleanup`. With an uncaught body and two failing cleanups, preserve `outer → inner → body` through displacement while leaving each cause unchanged. A normal `Result::Error` returned by cleanup must trigger the discard warning and leave the saved outcome unchanged.
- **Origin.** Raise a single shared value at two sites. `rethrow` preserves the initial site. A new `throw` records a fresh one. Dropping the value through `attempt` leaves no hidden traceback. Raise through a native frame, cross two fibers, collect during a handler and inspect after the originating activation is gone.
- **Report round trip.** Capture a value, add enough context to exceed the rendering limit and search for the payload. Then raise the report and capture again. Check [both occurrences](reporting.md#application-api), exact top-level handler membership, unique context lines, lookup independent of display limits and bounded traversal. Compare an extraction helper with an unrelated same-named user method.
- **Discard.** Warn on a discarded Result, an ignored inner Result after `attempt()` and a failing close returned from cleanup. No warning for a handled or forwarded failure, or an explicit `let _ =`. A raise while evaluating the discarded expression still escapes.
- **Classification.** Compare a genuinely absent selector, an inaccessible selector, a typed route with no applicable arm and unavailable Method acquisition. For a true miss, assert the original reified message, selector and arguments independently of the legacy kind symbol and help. Include a near miss that would disclose an inaccessible selector if suggestions used unfiltered methods. Require the specified public outcomes without revealing private names or suggesting forbidden members. No additional invocation during classification.
- **Migration.** Exercise the [three byte sequences and both callers](end-to-end.md) with exact offsets, lengths, cleanup order, hint precedence and stream output. Reject malformed selector syntax via the Result case without firing a catch. Old broad argument catches must include invalid intervals and overlap and exclude duplicate keys. Verify the original duplicate key and atomic contents.
- **Resource lifecycle.** Force a short write, zero progress, overlap, rejected flush, close with outstanding data and a second close. Observe pending suffix and retry. Test both paths of `Future<Result<Unit, …>>`. Check the distinction between an object returned by a fiber and the same object aborting it.
- **Static and incremental behavior.** Change only a hint, then only a field name, then its type, then the conversion source and finally visibility. At every revision compare diagnostics, complete/suppressed witnesses, editor results, code index, compiled output and invalidated products with cold analysis. An unrelated module should retain its unchanged products.

### Output and assistance

Capture stdout and stderr separately with controlled TTY, width, color and environment. Freeze exact plain bytes, final newlines and flushes. Strip color and compare against the uncolored layout. Check that inline output has one line and that human messages remain ordinary Display through `print`. Parse structural JSON, including escaped quotes, line breaks, omitted locations, identifier stability, frame order, hint, cause and displacement. A handled error prints nothing unless requested. An uncaught guest report appears once. The host preserves its exit policy.

Run [the redaction example](examples.md#5-redacted-debug-a-plugin-class-and-two-ways-to-handle-a-raise) through direct, nested, erased, Dynamic, alternate Debug, pretty options, `dbg`, host and structured sinks. Inspect the full captured buffers for a generated sentinel. Test safe fallbacks when Display, Debug, a cause getter or writer raises. Keep a separate sentinel for an inaccessible selector. Include long and cyclic causes, repeated matching messages, a shared tail and Unicode exactly at a truncation boundary.

Check completion before and after a label, inside a hole and in a typed handler. Assert precise ranges for a bad format and conflicting conversion. Apply a rename across modules and compare the edited program against the expected references. Ensure ordinary text, other fields and stable codes stay unchanged. Change the document revision before applying a fix and require rejection or recomputation. Exercise imported provider metadata without private source. Verify formatter idempotence and TelosDoc links.

## Where to add evidence

- [Parser tests](../../../../../telos-ast/tests/) cover syntax, token disambiguation, nested expansion and spans. Follow the [semantic test tree](../../../../../telos-semantic/tests/semantic/README.md) for proof, flow, conformance, incremental and presentation tests.
- Keep related language fixtures together by behavior in [errors](../../../../../telos-core/tests/fixtures/language/errors/), [printing](../../../../../telos-core/tests/fixtures/language/printing/) and [concurrency](../../../../../telos-core/tests/fixtures/language/concurrency/). Use TelosDoc expectations and separate `negative/` cases. Preserve test-local classes as legacy controls until the new fixtures cover the same behavior.
- Follow the [core test guide](../../../../../telos-core/tests/README.md). [VM controls](../../../../../telos-core/src/vm/control.rs) cover ownership and terminal bypass. [Output tests](../../../../../telos-core/tests/language_corpus/output.rs) own independent stream buffers. A stdout expectation alone cannot establish stderr behavior.
- Extend [attribute artifact equivalence](../../../../../telos-core/tests/core/modules/attribute_artifact_equivalence.rs) and [package acceptance](../../../../../telos-core/tests/core/modules/package_acceptance.rs) with separate, temporary provider and consumer projects. Remove only the disposable provider copy. Deny source and clear process state. Inspect the decoded and remapped products before asserting execution.
- Keep process status and traceback byte tests under [CLI dev](../../../../../telos-cli/tests/dev/traceback.rs), application integration in [Universe tests](../../../../../packages/universe/tests/testing/), code actions and JSON-RPC behavior in [LSP tests](../../../../../telos-lsp/tests/). Use extension-host tests when extension integration changes.

## Focused commands for implementation

These commands identify existing controls. Run only the relevant one for the question, serially with the pinned toolchain. Confirm the named fixture or test ran. Nothing in this plan requires compiling prose.

```sh
export RUSTFLAGS='' RUSTC_WRAPPER='' RUST_MIN_STACK=33554432
export TELOS_UNIVERSE_ARTIFACT=''
TELOS_CORPUS_SINGLE=1 TELOS_CORPUS_CASE=errors/errors_try_first_match_wins.telos \
  cargo test -p telos-core --test language-corpus corpus::run_selected_case -- --exact --nocapture
cargo test -p telos-core --test core typed_route_miss_raises_catchable_structured_type_error
cargo test -p telos-core --lib fatal_does_not_run_ensure_cleanup
cargo test -p telos-core --lib control_phase_root_tracing_covers_all_variants
cargo test -p telos-core --test language-corpus output::prelude_print_and_eprint_route_independently_without_system_global -- --exact
cargo test -p telos-cli --test dev traceback::test_json_traceback_format -- --exact
```

When a coherent slice changes a whole subject, select `corpus::errors` or `corpus::printing` in the language-corpus target with `-- --exact`. For new semantic tests register the module under `telos-semantic/tests/semantic.rs` and confirm the fully qualified name with `cargo test -p telos-semantic --test semantic -- --list` before selecting it. For artifact comparison set `TELOS_UNIVERSE_ARTIFACT` to the absolute path of the matching disposable build and `TELOS_UNIVERSE_ARTIFACT_STRICT=1` in a separate invocation. Strict loading alone does not prove provider source denial.

## Cost and release evidence

Measure analysis, artifact build/load, and execution separately. On a fixed workload compare a successful parse, ordinary Result error, shallow/deep local catch, an escaping raise across handlers, suspended cleanup and explicit report rendering. Count formatter invocations, frames walked, guest allocations and retained bytes separately from elapsed time. Verify that simple Result paths do no trace work and invoke no lazy context provider on success. A local catch must not walk the entire unrelated caller stack. Repeated rendering must not retain frames or the old world.

At G9 run the agreed affected suites and release gates on a consistent revision and image. An unexplained regression, missing test selection, compatibility mismatch or unsupported fatal boundary remains open. Preserve the first failure verbatim and separate baseline, implementation and certification evidence. Do not relax assertions, labels, type constraints or trace expectations to make a gate pass.
