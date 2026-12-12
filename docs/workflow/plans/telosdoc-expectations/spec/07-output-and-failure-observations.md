# Output and failure observations

**Depends on:** 03, 04, 06. **Owns:** byte/text comparison, diagnostic and guest-failure authority.

## Output

~~~telos
/// @expect.stdout "Hello, world!"
System.print("Hello, world!")

/// @expect.stdout """
/// Hello
/// Telos
/// """
System.print("Hello\nTelos")
~~~

A statement/expression expectation observes the synchronous output attributable to that dynamic evaluation, including transitively invoked calls. A nested observed statement's bytes may appear in its parent's observation too, but the global sink records each actual output event once. Track observation extents per frame/fiber, not global byte-offset intervals vulnerable to concurrent writes. Detached/asynchronous fiber output is not attributed to its creator; use a whole-case stream expectation when ordering or concurrency is the contract. A scope that produces no output compares an empty sequence, not missing evidence; zero execution still fails.

~~~telos
//! @expect.stdout """
//! Initializing
//! Running
//! Finished
//! """
@!test

initialize()
run()
finish()
~~~

Module output captures the entire isolated case stream in sink order, including initialization, runtime and cleanup within the defined case boundary. Callable doc output observes that callable case boundary. Unattributed output is not globally forbidden by a statement expectation alone; retain module-level output contract for migrated complete streams. stdout/stderr require independent sinks; do not emulate stderr from stdout if not supported.

Default comparison removes at most one terminal LF or CRLF from each operand (legacy corpus behavior) then compares remaining bytes exactly. No arbitrary trim, whitespace folding, Unicode normalization or interior newline normalization. exact: true compares full bytes including final newline. Text payload encodes UTF-8; use escaped string for CRLF/trailing precision. A byte stream not representable by supported payloads is a migration blocker, not a lossy conversion.

## Diagnostics

~~~telos
@!test
@!phase.check

/// @expect.diagnostic "class.not_base"
class MyNone is None {}
~~~

The payload is an exact stable diagnostic code String, never a Symbol or implicit substring. Default severity error; optional severity warning; optional phase parse, semantic, compile; optional message is an exact rendered-message constraint, separate from code identity. The default diagnostic phase is semantic; for parse or lowering negatives specify phase explicitly. The declared pipeline must be compatible with that phase. Error diagnostics require rejection in the intended phase; warning diagnostics require successful continuation to the required boundary. A module negative can list multiple expected diagnostics of its intended phase.

A construct-level expectation matches a structured diagnostic whose primary site belongs to that attached source construct, in the same canonical module and revision. Use exact primary source range containment in the attached construct's semantic source range; deterministic ownership uses the most specific attached construct where nested targets compete. No text-only or line-only match. A module-level expectation matches the case root's diagnostics without claiming construct-local precision. Parser failures use module-level directives if normal construct attachment cannot be established; never guess an AST node. Match expected diagnostics one-to-one against actual structured diagnostics; surplus errors fail unless explicitly enumerated under diagnostics.allowErrors in an intended negative test. Strict warning policy rejects unmatched warnings. Do not accept unexpected success or failure. An unmatched expected error is failure even if another code is allowed.

No new source-location naming or cross-reference syntax. Exact primary start/end and related-label location invariants not expressible by direct construct attachment are covered by focused host tests inspecting structured diagnostics and actual AST ranges. Preserve those obligations in migration rather than weakening them. This includes the legacy initializer-mismatch related declaration test.

~~~telos
//! @expect.diagnostic(phase: parse) "syntax.unexpected_token"
@!test
@!phase.parse

let x =
~~~

Illustrative code spelling; use the actual parser diagnostic registry in fixtures. If a phase exposes no stable code yet, implement typed extraction before claiming structured parity; maintain legacy coverage in the interim.

## Runtime errors

~~~telos
@!test
@!phase.run

abstract class NotConstructible {}

/// @expect.error "cannot instantiate abstract class NotConstructible"
NotConstructible()
~~~

A String payload is an exact guest failure message contract; where available `@expect.error(type: ErrorType) "message"` also asserts canonical guest error identity. The type option must resolve independently, and actual error authority must originate from the guest runtime language failure channel. The runtime extractor must use structured identity/payload, not stdout or host error formatting. An attached error expectation matches the propagation of the actual error out of that evaluated construct and the designated case failure boundary; it does not swallow the failure, continue execution or transform it into a return value. A caught failure is tested by ordinary source catch behavior and value observations, not by treating any caught error as a failing case. Module-level error expectations assert uncaught case failure. The initial surface supports one terminating guest failure per case. For dynamic runtime suite cases an expected guest failure must be recognized by the harness without bypassing teardown; implementation required.

## Outcome separation

Distinguish configuration/expectation errors; parser, semantic and lowering rejection; bootstrap/dependency failure; guest error; fatal VM/host error; resource exhaustion, timeout and cancellation. Only the declared language rejection can pass a negative test. Unexpected output cannot substitute for diagnostic/error identity. Legacy substring semantics (including stdout fallback) remain temporary migration compatibility only; new tests never use them. A known legacy false-positive risk is a blocker to retire until independently strengthened, not permission to relax the new matcher.
