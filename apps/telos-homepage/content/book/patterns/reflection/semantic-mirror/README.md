# Semantic Mirror

**Status: substantive head draft; package-backed representative source, execution unverified.**

## Central pattern

Inspect reified semantic metadata without assuming authority to execute.

The family groups related solutions; the linked recipes isolate their design, semantic obligations and verification cases.

## Visual overview

![Exact descriptor and observation](diagrams/reflection-semantic-mirror-overview.diagram.svg)

Exact metadata and viewer-specific observation are distinct. Reflection is not invocation authority.

## Representative design

Inspect semantic type identity instead of treating runtime class names as a complete type system.

Weave Mirror owns a TypeDescriptor and viewer; reflect<T> acquires a type-directed mirror. Compare descriptors with canonical semantic equality rather than their display strings.

## Guarantees and trade-offs

Reflection authority controls the available metadata. Runtime support for every symbolic or applied target remains a separate verification concern. Use a simple enum tag when the domain only needs one closed application classification.

## Representative walkthrough

Read [Exact Type Descriptor](exact-type-descriptor.md) for the source-oriented design and expected demonstration. Different applied or indexed types remain distinguishable under the specified descriptor rules; repeated reflection of the same canonical type agrees. This is not an execution receipt.

### Reified Method metadata and binding

![Reified Method metadata and binding](diagrams/universe-method-reflection.diagram.svg)

Selected actual Method and BoundMethod declarations from Universe. Observational metadata belongs to the reified exact method, while binding produces a Function. The drawing does not invent additional invocation methods.

## Complete package-backed representative example

Read the [complete test module](../../../../../../../packages/weave/tests/src/mirror_test.telos) and [package manifest](../../../../../../../packages/weave/Archon.toml) for the dependency context. Selected test case:

```telos
suite.case("a value's mirror is its exact reified type") || {
  let mirror = Mirror.of(List<Int>())
  Test.expectEqual(mirror.name, "List<Int>", "type arguments are reified (REIFY-EXACT)")
  Test.expect(Mirror.of(List<String>()).descriptor != mirror.descriptor, "different arguments, different types")
  Test.expect(Mirror.of(1).descriptor == TypeDescriptor.reflect<Int>(), "literal types are not singletons")
}
```

Expected assertions (not observed): List<Int> and List<String> descriptors differ; 1 has Int descriptor.

See [Exact Type Descriptor](exact-type-descriptor.md) for invocation and dependencies.

## Named recipe chapters

| Recipe chapter | Scenario and verification target | Chapter |
|---|---|---|
| Exact Type Descriptor | Reify applied and indexed types; equality and hash | [exact-type-descriptor.md](exact-type-descriptor.md) |
| Product Mirror | Observe components under viewer authority | [product-mirror.md](product-mirror.md) |
| Callable Mirror | Inspect selectors and typed route contracts | [callable-mirror.md](callable-mirror.md) |
| Authorized Reflective Invocation | Acquire executable capability only under admitted authority | [authorized-reflective-invocation.md](authorized-reflective-invocation.md) |

## Source and verification notes

- Source seed: [examples/ecom/src/schema.telos](../../../../../../../examples/ecom/src/schema.telos). Source provenance; it is not a verified implementation of every recipe.
- Initial semantic owner: [docs/spec/lang/reflection/metadata.md](../../../../../../../docs/spec/lang/reflection/metadata.md). Consult related owners where the contracts overlap.
- Executable recipes require complete source, observable behavior and relevant negative or law checks. Design drafts describe the remaining demonstration obligations. See [recipe standard](../../recipe-standard.md).
- Design and source status are independent of compiler verification. Spec-level recipes identify the required mechanism without claiming successful execution.

Legacy catalogue cross-references: R01.
