# Exact Type Descriptor

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

Inspect semantic type identity instead of treating runtime class names as a complete type system.

## Design

Weave Mirror owns a TypeDescriptor and viewer; reflect<T> acquires a type-directed mirror. Compare descriptors with canonical semantic equality rather than their display strings.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/mirror_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("a value's mirror is its exact reified type") || {
  let mirror = Mirror.of(List<Int>())
  Test.expectEqual(mirror.name, "List<Int>", "type arguments are reified (REIFY-EXACT)")
  Test.expect(Mirror.of(List<String>()).descriptor != mirror.descriptor, "different arguments, different types")
  Test.expect(Mirror.of(1).descriptor == TypeDescriptor.reflect<Int>(), "literal types are not singletons")
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): List<Int> and List<String> descriptors differ; 1 has Int descriptor.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration and verification obligations

Expected behavior to establish: Different applied or indexed types remain distinguishable under the specified descriptor rules; repeated reflection of the same canonical type agrees.

Check semantic acceptance before execution; verify the intended negative or law case independently. No passing receipt is claimed.

## Guarantees and limits

Reflection authority controls the available metadata. Runtime support for every symbolic or applied target remains a separate verification concern.

## Alternatives and trade-offs

Use a simple enum tag when the domain only needs one closed application classification.

## References

- [Normative owner](../../../../../../../docs/spec/lang/reflection/metadata.md)
- [Full repository source](../../../../../../../packages/weave/src/mirror/mirror.telos) — locate `class Mirror`.
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
