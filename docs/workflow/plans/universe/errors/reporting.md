# Reports, hints, console output and editor support

## Separate a condition from its occurrence

| Owner | Carries | Lifetime |
|---|---|---|
| Concrete `Error` | Domain fields, local Display, optional code/help and one cause | Ordinary immutable value, or explicitly chosen class |
| `Raised` | Original error, origin, bounded trace, occurrence hint and displaced raise | VM-owned immutable occurrence, shared when forwarded |
| `Report` | Original error, contextual messages and help, optional captured occurrence | Immutable application value. Adding context returns a new value |
| Renderer | Resolved lines, styles, limits, frame selection and redaction decisions | One rendering operation. No writes to the source object |

Under [D7](decisions.md#ratification-register), `Raised` exposes `error -> AnyError`, `origin -> RaiseOrigin`, `traceback -> Traceback`, `help -> Option<String>` and `displaced -> Option<Raised>`, plus `rethrow() -> Never`. `RaiseOrigin` distinguishes a source site, a native selector and unavailable provenance. A source site can include a module, file identity, byte range and derived line/column. The existing [SourceLocation](../../../../../packages/universe/src/text/line_map.telos) is only a line/column pair. Do not invent a file for a native failure or confuse a parser's byte offset with the line where someone threw it.

`Raised.help` exposes the occurrence-specific safe suggestion if present, such as a selector correction. Compute the effective human hint at rendering time. A plain `Error` has no occurrence, and a plain result has no traceback. Expose an empty trace with a reason when capture was unavailable or disabled. Printed frames must never be the only source of an error's identity.

Keep the actual origin even when a library helper initiates the raise. For `get()`, `expect` and `unwrap`, show the user's extraction call as the primary location when the checked call site is available. Verbose output can show the precise internal raise as well. Use the canonical helper identity and retained caller range to choose the label. Never hide a user-defined method merely because it has the same spelling. A missing caller range falls back to the true origin. [The UTF-8 example](end-to-end.md) has two useful coordinates, the byte in the input and the code that demanded a String.

### Capture and ownership

At a raise, retain a cheap stable site and the payload before the first safepoint. Use the existing span accessor and retain the original source range through lowering. Snapshot only the protected frames about to be lost at the first destructive boundary, including a cleanup entered before any matching handler. Preserve native origin once. Append each crossed fiber boundary before clearing parked state. Repeated catches, misses and rethrows must not walk the same frames again. An uncaught host can use remaining live frames exactly once. A capture budget can omit frames with a truncation flag.

Keep frame records free of guest object handles. An in-flight value, witness, optional envelope, displaced occurrence and any pending return must be traced through the active transfer, control stack, parked fiber, future, handler and materialized report as appropriate. A Rust local or a temporary root across arbitrary guest cleanup cannot own them. Materialize the public `Raised` view only when a callback, capture API, async owner or reporting consumer needs one. Move or share the record at handoff. Repeated awaits may append private view-specific boundaries. The occurrence cannot keep an entire stack or captured locals alive.

## Application API

Under [D10](decisions.md#ratification-register), `universe.diagnostic.report` owns `Report`, `Fallible<T> = Result<T, Report>`, `Context`, `check` and `bail`. Expose helpers by explicit imports, using family imports for overloaded functions. `universe.diagnostic.render` owns `ErrorFormatOptions`, `DiagnosticStyle`, `formatError`, `writeError` and `eprintError`. Re-export these through `universe.diagnostic`. Keep the prelude limited to the existing printing families and the canonical Error type binding. Keep `Result::Error` qualified in examples.

| Surface | Contract |
|---|---|
| `Report.of(e)` | Pack one Error with its witness. Applied to a Report, return that report without another wrapper |
| `Report.fromRaised(r)` | Retain the occurrence and its value. When the payload is a report, preserve its existing frames and use this occurrence for trace selection |
| `report.raised -> Option<Raised>` | `None` for an ordinary result. Capture supplies `Some(r)`. Adding help or context preserves the same occurrence. The caller may explicitly rethrow it |
| `Report.message(text)` | Construct a simple immutable `MessageError` leaf. No arbitrary `Any`-to-string conversion |
| `result.context(text)` / `result.withContext(make)` | `Result<T, E> → Fallible<T>` with verified Error evidence. On error prepend one context frame. A lazy producer is called once on failure and zero times on success |
| `option.context(text)` / `option.withContext(make)` | `Some(t) → Ok(t)`. On absence create a message leaf from the supplied text. No invented cause and no duplicate frame |
| `report.withHelp(text)` / `fallible.withHelp(text)` | Set the current frame's hint immutably. With no context use a report-level override. An ordinary eager argument is evaluated normally. Forward success unchanged |
| `check(condition, make)` | `Fallible<Unit>`. Invoke a closure producing text or a typed error only on false. Use `check(ready, \|\| { "missing destination" })?` or compose with `andThen` |
| `bail(e)` / `bail(text)` | Construct a failed `Fallible<T>` from the expected return type. Use `return bail(e)`. A bare call does not exit a user function |
| `report.find<T>()` / `report.has<T>()` | Search the original concrete payload and causes, outermost first. Return the first `Option<T>` or Bool. Added context never breaks an existing search |
| `error.findSource<T>()` / `error.hasSource<T>()` | Start at `error.cause`, excluding the receiver. Use a canonical membership plan. No message matching, implicit casts or traversal of displaced errors |

Implement `Context` as one explicitly imported extension capability for Result and Option. Do not install overlapping generic and `Report` implementations. Open a packed Error once. `Report.of` recognizes a report by its canonical identity and preserves it. Generic search helpers belong on a statically checked extension or free-function surface so that the core Error witness remains dispatchable through an existential. Reject a target lacking testability or visibility. `report is ManifestError` tests the report itself and is false. Use `report.has<ManifestError>()` to search its contents.

A report consists of an original value plus immutable context frames, newest first. Its local Display is the outermost explanation, or the payload's Display when there is none. Its `cause` projects the report with that frame removed, then the original payload. A report with no context forwards presentation and still exposes its payload. Derive code and help from their original owners. Keep any stored occurrence out of the cause chain. New context must share the existing tail and avoid eager formatting. No automatic source trace on `Report.of`. Failure in a user-supplied context closure remains an ordinary guest raise.

**Round trips.** Suppose a caller captures occurrence A of a `Utf8Error`, builds a report and adds context. Rethrowing A delivers `Utf8Error` at its original site. Throwing the report creates occurrence B whose value is the report. A handler for `Utf8Error` misses B. `Report.fromRaised(B)` selects B for `report.raised` and keeps the original search target and contexts exactly once. B still refers to the earlier immutable report carrying A. Neither occurrence becomes a cause or a displaced failure. Rendering must never follow the occurrence back into its payload recursively. `attempt()` drops only the occurrence it catches. It does not strip data the payload already owned.

## Output contract

| Operation | Stream and return | Treatment of errors |
|---|---|---|
| `print`, `eprint` | stdout or stderr, Unit, current separator/terminator/flush and sink rules | Local Display only, like ordinary interpolation. Never append a trace, prefix or hint implicitly |
| `format`, `"\(e)"` | String | Same plain local Display. No terminal escapes |
| `pprint`, `epprint`, `pformat`, `"\(e:?)"`, `"\(e:#?)"` | Existing pretty or string destination | Debug under the usual options and witness rules. No automatic public report |
| `dbg` | stderr, original value or tuple | Preserve one evaluation, call-site label and return identity. Redact the payload through Debug |
| `formatError(value, options: …)` | String without trailing newline | Whole diagnostic using a non-terminal destination |
| `writeError(value, to: writer, options: …)` | One complete diagnostic to the supplied TextWriter | Same formatter, one terminal newline, no extra copy to stderr |
| `eprintError(value, options: …)` | stderr, Unit | One complete diagnostic, one terminal newline and flush. Route via the VM's configured sink |
| Uncaught guest failure | Host's diagnostic sink | Same layout from a safe snapshot, host decides exit. No duplicate REPL, CLI or worker emission |

Accept an Error value, a report through its Error witness, or `Raised` through an explicit overload. Offer real selector routes with and without options. Keep `to:` on `writeError`. Use existing [console plans](../../../../../telos-semantic/src/console_intrinsic.rs), [executable projections](../../../../../telos-core/src/artifact/console_intrinsic.rs) and [VM routing](../../../../../telos-core/src/vm/console_intrinsic.rs). A normal library call is sufficient for a new report function if it can reach the configured writer. Add a primitive only for a capability ordinary code cannot access, with a floor decision. No type-name switch in `print` and no replacement for `PrettyOptions`.

### Formatting options

Use an immutable `ErrorFormatOptions` with `style: DiagnosticStyle`, `color: ColorMode`, `includeSource: Bool` and `debugOptions: Option<PrettyOptions>`. The three presets below select `Human`, `Inline` and `Verbose` respectively. Each field has a labeled `with` route. Source excerpts require both caller consent and a permitted viewer. A request for verbose frames alone never enables a payload dump. Machine output uses the host's existing structured format switch.

```telos
let inspectFailure = ErrorFormatOptions.verbose
  .with(color: ColorMode::Never)
  .with(debugOptions: Option::Some(PrettyOptions.default.with(depth: Option::Some(5))))
eprintError(report, options: inspectFailure)
let summary = formatError(report, options: ErrorFormatOptions.inline)
```

Resolve styling once for the destination and use that decision for nested Debug. The outer color policy wins over a nested setting. Default String and unknown writer destinations to plain text. Inline and machine output always remain plain. Preserve existing validation and bounds on nested options. Explicit Debug requires an authorized Debug path. If that path is absent, show an opaque type label and skip field enumeration.

### One render pass

1. Normalize the input into a bounded sequence of local summaries, context, typed cause links, public code owners and optional occurrence. Fold pure forwarding nodes in presentation but keep them in type search. Ignore displacement when searching or selecting the primary code. Visit each visible node once per render.
2. Pick the nearest authored diagnostic code from the outer error toward its cause. A context frame without a code does not hide the domain code. A forwarded code keeps its defining package. Treat `(package identity, code)` as the public lookup key. A code is stable across wording changes, distinct from the exact type and from compiler diagnostic IDs. Manual computed codes cannot claim the static code index without a declared constant.
3. For the default view select **one** nonempty hint. Prefer the outermost explicit report hint, then the nearest error's own help, then a safe occurrence suggestion for that node, then the next cause's help or suggestion. Forwarding nodes are presentation-transparent. Never promote help from a displaced failure. De-duplicate identical hints in verbose output and keep their owner available for structured consumers. Do not add a generic help line when there is no action to take.
4. Emit headline, ordered contexts/causes, optional location and trace, any displaced section, then help. Escape control characters and embedded line breaks from interpolated data. The renderer owns indentation and color. Rendered text has no influence on matching, retry or exit mapping.
5. Limit causes, displaced depth, total nodes, frames and bytes. Mark truncation once per cut. Use identity of live reference nodes and links for cycle detection, never user equality or hashing. Bound value-only recursion too. Keep a shared tail visible in independent branches. Use the same finite traversal policy for `find` and `findSource`. Start `report.find` directly at the stored original payload. Presentation frames spend no type-search budget. At a cut the convenience API returns no additional match. Provide an inspection cursor exposing `complete`, `cycle` or `truncated` for callers that must distinguish absence from incomplete search.

The initial budget for implementation trials is at most 32 visible cause/context levels, 8 displaced levels, 64 total nodes, 64 frames and 64 KiB of UTF-8 per report. Charge hidden forwarding hops against the node limit, truncate on scalar boundaries, and close ANSI styling. These numbers are starting values for measurement. D7 and D10 require bounded processing and leave tuning to the implementation evidence. Trace capture and rendering both enforce bounds. Do not feed these limits into guest control or change which handler wins.

| Preset | Output |
|---|---|
| `ErrorFormatOptions.default` | Human-readable cause chain, top location when available, one hint, concise displaced note. Use `ColorMode::Auto` on a terminal |
| `.inline` | Single escaped line with code, contexts and causes, no frames or ANSI. Keep help in a separate field when logging |
| `.verbose` | Add bounded frames, fiber annotations, displaced details and distinct attributed hints. No automatic raw object dump. An explicit Debug detail request uses `debugOptions: PrettyOptions` |
| Structured host output | Emit one machine event via the existing JSON owner. Retain `ev`, `error.message`, `error.kind` and `frames` ordering. Version additions for code, owner, help, causes, origin, displacement and truncation. No styling, locals or private field dump |

For a missing manifest with a report-supplied hint and a secondary OS hint, default output could be

```text
error[E_IO_NOT_FOUND]: loading deploy.toml
  caused by: file not found
  help: run telos deploy init
```

Inline would be `[E_IO_NOT_FOUND] loading deploy.toml: file not found`. A failed close during a body raise has a different relation.

```text
error[E_IO_CLOSE]: closing the output stream
  displaced: writing the last frame failed
  help: check the output device
```

### Safe and ordinary rendering

Explicit report formatting while the VM is healthy can invoke authorized Display and help witnesses. Keep the original reachable until output finishes. During unwind, frame capture, fatal handling or unsafe native reentry, never execute guest code to obtain a message, Debug, hint, suggestion or cause. The host reads compiler-approved literal segments and safe scalar formatters, trusted intrinsic payload projections, and already captured safe text. Custom formatter code, arbitrary getter bodies and opaque payloads require a healthy explicit render or a safe fallback such as `error: AuthPluginFailure`. Missing source should still yield a stable public identity and any safe code. The two paths share their layout and selection rules. They can differ in available detail.

If rendering an explicit report raises a guest error, keep the original primary, substitute a neutral text marker and stop expanding that branch. An explicitly supplied writer failure propagates under the writer's contract. Never report it recursively to the same writer. Fatal faults, host budget termination and exits must retain their own status even while formatting. A formatter cannot catch them as ordinary guest failures.

For secrets, keep credentials out of the error value when possible. Explicit owner Debug wins over structural fallback for direct, generic, nested, erased and Dynamic use. Check both `StructuralDebug` and `DynamicDebugFallback`, the pretty renderer, `dbg` source labels and source excerpts. Do not print real tokens in example source or labels. Errors with raw values need an explicit safe Debug or an opaque sensitive-value wrapper before shipping. Debug redaction cannot protect a secret deliberately interpolated into public Display. Suppress source echoes, local values, paths and inaccessible selectors when access policy requires it. Filter spelling suggestions through the caller's visible surface first.

## Authoring assistance

Keep all facts in the semantic snapshot. [Hover](../../../../../telos-lsp/src/hover.rs), [completion](../../../../../telos-lsp/src/completion.rs), [signature help](../../../../../telos-lsp/src/signature_help.rs), [code actions](../../../../../telos-lsp/src/code_actions.rs), the formatter and TelosDoc consume the same resolved declarations and diagnostics.

- Complete `@error` with a message and only legal remaining labels. Offer `@error.forward` only on a suitable payload. Complete `cause: #` from eligible components. In a hole, complete local components and only format specifiers justified by their types. Hover shows an inert example such as `expected magic <expected:#010x>`. Never evaluate guest code for a preview.
- Navigate from a field reference or format requirement to its declaration. Rename the actual component, its bound holes and cause reference atomically. Leave static prose, unrelated same-spelled fields and wire codes unchanged. Show synthesized methods with their source site. Index public codes once per declaring package with links to the case, payload, help and conversions.
- In `on`, offer visible, testable concrete types, grouping traits and exact-case selectors. Infer both parameter types in the handler. Show whether the handler can see a preceding handler's failure. Never present advisory call-graph observations as an exhaustive set of raises.
- At a Result use, show `T`, `E` and the selected conversion on `?`. Offer exhaustive `match`, `mapErr`, `okOrElse`, `context` or `get()` only when their obligations hold. Never auto-insert an unwrap, change a public signature or introduce a throw as a silent fix.
- TelosDoc should list returned failures, documented guest raises, cleanup and cancellation separately. Link to the defining case and public help. Examples need observable output and warnings. Format one short recipe on one line or wrap labels with the ordinary argument formatter. Preserve internal escapes and exact hole ranges after formatting.

### What an author sees

The editor marks a misspelled field at the hole without treating the whole attribute as an invalid constant.

```text
@error("bad magic \(actaul:#010x)", code: "E_WIRE_002")
                    ^^^^^^
error[error.invalid_template]: BadMagic has no component named 'actaul'
  help: use 'actual' from BadMagic(expected: Int, actual: Int)
```

The fix changes only the six letters. Completion after `actual:` offers hexadecimal formatting for an integer. After the edit, hover shows the code, bound fields, Display and Error evidence and the available help. Renaming `actual` later follows the same binding. Typing `writeReceipt(id)?` at a checkout boundary reports a different problem.

```text
error[result.propagation_target]: cannot convert IoError to CheckoutError
  note: ReceiptWriteFailed and AuditLogFailed both need an orderId
  help: select the intended case with mapErr before propagating
```

The editor can offer two labeled snippets with editable values for the missing arguments. It cannot choose a case by similarity to the function name. Reserve the `E_WIRE_002` lookup for domain errors. The authoring diagnostic uses the compiler's own code.

### Proposed diagnostic set

Codes below are design identifiers to reconcile with the shared diagnostic registry. Reuse existing parse, missing-conformance and visibility codes when they already own the failure.

| Proposed code | Primary range and guidance | Safe action |
|---|---|---|
| `error.missing_recipe` | Missing case with a related annotated sibling | Insert an editable recipe, never infer a stable code |
| `error.invalid_template` | Unknown field, forbidden expression or Debug hole | Offer in-scope components or extract manual Display |
| `error.invalid_cause` | Missing, multiple or non-error component | Select a unique eligible field or require a manual implementation |
| `error.duplicate_code` | Later literal plus earlier declaration | Navigate to both. No automatic renumbering of public codes |
| `error.conflicting_witness` | Generated/manual member or incompatible getter | Keep the handwritten path or rename the conflicting component |
| `error.ambiguous_conversion` | Both source sites after normalization | Drop conversion consent and generate a `mapErr` skeleton |
| `error.not_raisable` | Operand or unproven generic and inferred type | Suggest narrowing, a reviewed bound or returning a failure |
| `error.invalid_handler` | Inadmissible target, arity or misplaced catch | Offer exact selector, final catch or explicitly nested handlers |
| `result.propagation_target` | `?` and nearest return declaration | Show source and target, expand to an equivalent match if sound |
| `result.unobserved` | Discarded Result or unobserved nested outcome | Warn on statement discard and cleanup. Offer match or explicit handling and explain [deliberate discard](handling.md#when-a-failure-goes-unobserved) |
| `error.sensitive_debug` | Potentially sensitive stored payload without reviewed Debug | Advisory only. Offer a redacted implementation. Name heuristics cannot prove secrecy |

Fixes use revision-checked ranges and canonical identities. With broken code, stale evidence, missing visibility or multiple valid routes, display guidance without applying speculative edits. Compiler, CLI and editor should agree on the same primary span and supporting locations.
