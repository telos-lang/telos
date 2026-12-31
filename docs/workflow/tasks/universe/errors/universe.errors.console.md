---
ticket_code: T0258
status: planned
priority: P1
work_unit: T6
gate: G6
decisions: [D5, D7, D10]
depends_on: [T0257]
---

# Deliver one error to the selected writer, stderr or structured host channel

Planned · P1 · [T6](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink) · [G6](../../../plans/universe/errors/verification.md#test-obligations-by-gate) · [Decisions D5, D7, D10](../../../plans/universe/errors/decisions.md#ratification-register) · [Queue](README.md)

## Dependencies

Requires [Render bounded diagnostics](universe.errors.rendering.md).

## Scope

Connect the checked diagnostic operation to the existing VM sinks, CLI and Archon. Preserve the normal printing families and the host's exit status contract.

## Implementation

1. Register the native rendering route and explicit diagnostic exports. Resolve color once for the destination, including nested pretty formatting. Preserve the existing print, eprint and dbg evaluation and return behavior.
2. Implement string formatting, writer delivery and flushed stderr output. Render before calling the writer and propagate a failed write without falling back to the same sink.
3. Deliver uncaught guest failures once through the host owner. Extend its versioned structured representation while retaining `ev`, `error.message`, `error.kind` and frame ordering. Resolve old kinds from producer classifications.

## Acceptance criteria

- [ ] A handled failure is silent. Display and ordinary interpolation contain no help or traceback. A string has no terminal newline. A writer and stderr each receive one newline and no second copy.
- [ ] A redirected stderr sink receives the diagnostic with the correct flush policy. TTY, forced color, disabled color and unknown destinations agree on text. Inline and machine output contain no ANSI.
- [ ] The CLI and Archon each produce one event on the selected channel. Escaping, absent locations, causes, displacement and legacy fields survive parsing. Exit policy remains intact on a broken writer.

## Verification

Run `prelude_print_and_eprint_route_independently_without_system_global` and `traceback::test_json_traceback_format`. Add custom writer, redirected VM and subprocess assertions. Compare actual bytes and parsed event fields, including the no-source path.

## References

- Telos source · [`diagnostic/render.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/render.telos) · [`diagnostic/tracer.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/tracer.telos) · [`diagnostic/.telos`](../../../plans/universe/errors/source/universe/src/diagnostic/.telos) · [`io/.telos`](../../../plans/universe/errors/source/universe/src/io/.telos)
- Telos tests · [`errors/experience.telos`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos)
- Guest fixtures · [`writerReceivesOneDiagnosticAndOneTerminalNewline`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L44) · [`deploymentClassifiesTheDomainAndKeepsTheTypedValue`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L254)
- Rust reference · [`render.rs · render_diagnostic`](../../../plans/universe/errors/source/rust/src/render.rs#L439) · [`render.rs · emit`](../../../plans/universe/errors/source/rust/src/render.rs#L431) · [`runtime.rs · context_forwarding_and_hint_precedence_match_the_cli_contract`](../../../plans/universe/errors/source/rust/tests/runtime.rs#L185)
- Integration points · [`telos-semantic/src/console_intrinsic.rs`](../../../../../telos-semantic/src/console_intrinsic.rs) · [`telos-core/src/artifact/console_intrinsic.rs`](../../../../../telos-core/src/artifact/console_intrinsic.rs) · [`telos-core/src/vm/console_intrinsic.rs`](../../../../../telos-core/src/vm/console_intrinsic.rs) · [`telos-core/src/diagnostics/traceback.rs`](../../../../../telos-core/src/diagnostics/traceback.rs) · [`telos-cli/src/dev.rs`](../../../../../telos-cli/src/dev.rs) · [`archon/src/cli.rs`](../../../../../archon/src/cli.rs) · [`telos-core/tests/language_corpus/output.rs`](../../../../../telos-core/tests/language_corpus/output.rs) · [`telos-cli/tests/dev/traceback.rs`](../../../../../telos-cli/tests/dev/traceback.rs)
- Design and evidence · [output contract](../../../plans/universe/errors/reporting.md#output-contract) · [output and assistance](../../../plans/universe/errors/verification.md#output-and-assistance)
