# Attribute expressions and testing policies

**Depends on:** 00, 01. **Owns:** getter-based attribute families, typed policies, defaults and applicability.

## General language semantics

`@mode.release` is a static getter access on the resolved `mode` receiver, whose result is a value conforming to the existing Attribute protocol. It is not a dotted string name and not a variant. A variant would use normal Telos `::` syntax; do not alias getter notation to variant lookup.

~~~telos
@!mode.release
@!phase.run
@!contractMetadata.strip
@isolate.subprocess
@tag(#stress, #memoization)
@timeout(900s)
@skip("Awaiting implementation")
~~~

Extend attribute expressions to ordinary statically resolved receiver/member chains and optional calls, subject to attribute construction admissibility. A getter may return an internal policy value; the receiver need not itself be an Attribute. The result must be an admissible static attribute value with canonical identity and valid target conformance. Resolve getters/calls by normal member and static evaluator authority; no guest runtime invocation, textual special cases, or implicit variant construction. Existing `@name` and `@name(args)` construction remain valid. Dotted factories such as `@diagnostics.allowErrors("code")` are callable members, not getter-plus-extra syntax. Preserve full spans and arguments in the AST. Ordinary attributes use established registration/derivation transactions; validate all contributions before publication.

Logical family example (interface sketch, not compilable current Universe source): mode has static getters debug, release, unchecked returning a ModePolicy attribute value carrying a closed compile-mode choice. A policy implementation publishes typed canonical metadata, not the string "release". Use actual Telos static getter spelling when implementing. Do not introduce a special family declaration syntax.

## Header-safe policy authority

Module registration and compilation policy must work for invalid source. Define a narrow, versioned header expression profile over canonical testing policy declarations: known zero-argument registrations/getters, literal Symbols/Strings, admitted binding-backed numeric suffix expressions for durations, and admitted literal-argument policy factories. The preflight resolver uses an authenticated compiler/toolchain-owned registry of the same policy declarations and typed contributions; it does not infer authority from names in a user namespace. Canonical unqualified module testing names are available through this header environment, without imports. Reject shadowing/conflicting resolution and unadmitted expressions; do not evaluate arbitrary module constants or getters for early decisions. When ordinary semantic processing succeeds, independently verify agreement with the canonical attribute result. Failed-body tests use the authenticated preflight record. This is an explicit restriction on early module policy evaluation, not a general restriction on ordinary declaration attributes. General duration construction is supported at declaration scope; module preflight accepts admitted canonical duration suffix forms and may admit canonical Duration constructors only with literal arguments after qualification.

## Policy vocabulary

| Attribute expression | Scope | Effect/default |
| --- | --- | --- |
| mode.debug / release / unchecked | module | Compilation mode; inherit Archon mode, otherwise debug |
| phase.auto / parse / check / compile / run | module test only | Required maximum stage; auto by default |
| contractMetadata.retain / strip | module | Independent reflectable contract metadata policy; default by mode |
| diagnostics.strict / allowWarnings | module | Reject unmatched warnings / allow them; default allowWarnings |
| diagnostics.allowErrors(strings...) | module test only | Allow enumerated surplus error codes in intended negative tests; empty by default |
| tag(Symbol...) | both | Repeatable, additive selection labels |
| timeout(Duration) | both | Per-case execution deadline; inherit suite or Archon default |
| isolate.inProcess / virtualMachine / subprocess | both | Runtime isolation preference; default existing effective runner policy |
| skip(String) | both | Skip with mandatory nonblank reason; default active |

Module forms use @!; declaration forms use @. Registration itself has no options duplicating policies. Keep existing @propertyOptions, @strategy and other Hypothesis-owned policies independent. Existing @isolate(TestIsolation::Subprocess), @tag(singleSymbol), @timeout(Duration.seconds(n)) and @skip(reason) have equivalent canonical contributions; old isolate construction can remain compatible as an ordinary typed construction, not a second policy.

Tags accept one or more Symbols through variadic construction; duplicates are removed by exact Symbol identity; publication uses stable serialized identities. Repeated tag contributions are legal. Timeout is typed Duration, finite, positive and representable as catalog nanoseconds. Use existing binding-backed numeric suffix expressions: 900s is s(900), 500ms is ms(500), with ordinary lexical resolution and no special suffix coercion. Supply canonical statically admissible Universe time bindings as needed; ordinary source must resolve them in scope. Module preflight admits the canonical time bindings in its restricted header environment, independent of arbitrary body declarations. Use exact conversion and timeout overflow rejection. No new duration lexer, global suffix registry or test-specific suffix semantics. Additional suffix bindings require documented ordinary APIs. Explicit constructors remain available. See ../impl-spec/03-duration-suffix-and-timeout.md.

## Mode and phase

| Mode | requires | ensures | invariant | default metadata |
| --- | --- | --- | --- | --- |
| Debug | woven | woven | woven | retained |
| Release | woven | stripped | stripped | retained |
| Unchecked | stripped | stripped | stripped | stripped |

Release does not strip metadata by default. The target design permits explicit strip/retain as an independent axis, including debug-strip and unchecked-retain; those combinations need compiler changes and qualification (the inspected class lowering hardcodes defaults in debug and unchecked). Until supported, reject unsupported combinations rather than claim compliance. Preserve existing release-strip and unchecked-strip cases.

Phase is the required furthest processing stage; parse = parser acceptance, check = semantic checking, compile = lowering/executable or library product, run = execution. Auto derives requirements as defined in 04. A declared failure terminates only at its intended stage. Runtime suite callables require successful compile and execution.

## Inheritance and conflicts

Tags union module and case; timeout and isolation use nearest explicit value; module skip dominates child skip, never re-enable; compile mode, diagnostics and metadata bind compilation products. Separate products for incompatible module policy are necessary if suites share a target. Duplicate singleton at same scope is invalid even if equal; order cannot resolve conflicts. Strict and allowWarnings conflict; allowErrors is additive and independent. Unknown policy or incompatible target is a configuration error. A policy on a declaration without a primary registration is invalid per existing registration protocol. Module policies without explicit suite are allowed on implicit suites in admitted test worlds.

CLI tag/filter/ID/kind/shard selection operates on effective metadata. An explicit host deadline override must be reported, not silently change catalog policy. Keep compile/setup budget separate from per-case runtime timeout; parse/check-only tests have no guest execution deadline. Cancellation or timeout is never an expected guest error.
