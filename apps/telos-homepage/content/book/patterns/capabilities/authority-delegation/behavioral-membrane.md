# Behavioral Membrane

**Status: package-backed source draft; execution unverified.**

## Intent and scenario

A delegated service must not return or accept values that bypass its authority restriction.

## Design

Mediate requests and results recursively at explicit boundary crossings. Wrap capability-valued outputs, constrain callbacks and avoid exposing raw receiver identities; specify how exceptions are sanitized.

### Revocable capability state

![Revocable capability state](diagrams/revocable-grant.diagram.svg)

Revocation changes future admission for the delegated grant. The receiver's owner authority remains distinct, and in-flight behavior is outside this model.

## Complete package-backed demonstration

The complete selected test case below is copied verbatim. It is not a standalone file: use the linked source bundle for imports, declarations, test discovery or entry point, and dependencies. This concrete example may exercise a smaller domain than the motivating scenario.

- [Package manifest and dependency declarations](../../../../../../../packages/weave/Archon.toml)
- [Complete test module (imports, fixtures and cases)](../../../../../../../packages/weave/tests/src/capability_test.telos)
- [Package implementation modules](../../../../../../../packages/weave/src)
- [Runtime test entry point](../../../../../../../packages/weave/tests/src/main.telos)
- [Shared test helpers](../../../../../../../packages/weave/tests/src/support)
- [testkit dependency](../../../../../../../packages/testkit)

```telos
suite.case("reflection never reaches the target or the interceptor") || {
  let proxy = Weave.of(Accounts()).with(Tag("secret", List<String>())).build
  let mirror = Mirror.of(proxy)
  for selector in mirror.selectors {
    let text = "\(selector)"
    Test.expect(text != "target" and text != "interceptor", "no unwrapping selector (REFL-NO-UNWRAP): \(text)")
  }
}
```

## Run and interpret the case

From the repository root, run the owning package suite:

```sh
cd packages/weave
archon test
```

Expected assertions (not observed): No target or interceptor selector appears; this is reflection opacity, not transitive confinement.

This command runs the package suite, not just the selected case. A syntax receipt does not establish semantic acceptance or execution.

## Demonstration contract

A permitted read result crosses the boundary; a nested writer capability remains restricted. A callback must not recover the unrestricted target.

The design scenario remains a broader demonstration obligation; the package-backed case above tests a concrete subset without claiming successful execution.

## Guarantees, obligations and alternatives

A membrane is an authority policy, not just a collection of wrappers. Identity, aliasing and termination require dedicated treatment.

## Verification and references

Verify the positive behavior and the relevant rejection or law independently; no successful execution is asserted.

- [Normative owner](../../../../../../../docs/spec/lang/dispatch/authority.md)
- [Related source or design material](../../../../../../../docs/spec/lang/dispatch/capabilities.md).
- [Family head](README.md)
- [Recipe standard](../../recipe-standard.md)
