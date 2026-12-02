# Consumer-Defined Protocol

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

A quote consumer depends on pricing behavior, not engine ancestry.

## Design

Declare QuoteService from the required selector contract, with an open extension tail in the source example. Independent providers can satisfy the contract when their route set covers every admitted call.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/compat_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("conformance explains and agrees with the is operator") || {
  let circle = Circle(radius: 3)
  let text = Text("hi")
  Test.expect(Conformance.agreesWithIs<HasArea>(circle), "circle satisfies area")
  Test.expect(Conformance.agreesWithIs<HasArea>(text), "text does not, and both ways agree")
  Test.expect(Conformance.agreesWithIs<HasTitle>(text), "text has no title either")
  let report = Conformance.explain<HasArea>(text)
  Test.expect(not report.isCompatible, "explain reports the gap")
  Test.expectContains(report.render, "missing area", "and names it")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): Consumer-defined HasArea: Circle agrees with membership; Text lacks area.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Calling requestQuote with a physical offering selects the physical price route; a provider missing required coverage is rejected.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Structural compatibility is behavioral, not an automatic security membrane. Additional operations on the original receiver may still be accessible.

## Alternatives and trade-offs

Use a nominal trait for owned conformance/evidence or an authority-confined capability for security.

## References

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/surfaces.md)
- [Full repository source](../../../../../../../examples/ecom/src/dispatch_pricing.telos) — locate `protocol QuoteService`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
