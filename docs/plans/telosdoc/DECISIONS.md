# Planning decisions

| ID | Decision | Status |
| --- | --- | --- |
| D01 | Telosdoc documents the programmer-visible contract and conceptual model, not compiler implementation machinery. | Accepted |
| D02 | Add structured `@since <version>` metadata to Telosdoc. | Accepted |
| D03 | `@since` records when an API first became available; it does not affect type checking or execution. | Accepted |
| D04 | Deprecation is represented by a declaration attribute, not a Telosdoc directive. | Accepted |
| D05 | Generated documentation renders declaration deprecation metadata automatically; authors do not duplicate it as `/// @deprecated`. | Accepted |
| D06 | A deprecated declaration may independently carry `@since`; deprecation may also record the version in which deprecation began. | Accepted |
| D07 | Do not add `@experimental` to Telosdoc. Experimental/stability policy, if introduced later, must be designed separately as machine-actionable API state. | Accepted |
| D08 | New documentation uses canonical `@returns` and `@raises`; legacy aliases may remain parser-compatible. | Accepted |
| D09 | Lifecycle version v1 uses strict `MAJOR.MINOR.PATCH` numeric triples with no free-form labels, prerelease/build suffixes, or shorthand. | Accepted |
| D10 | Deprecation v1 is `@deprecated(message: String, since: String?)`; `message` is required, `since` is optional and must parse as the canonical version. Structured replacement references are deferred until declaration-reference attribute syntax is sound. | Accepted |
| D11 | First Universe documentation migration is priority-tiered: P0 language-model foundations, then P1 everyday semantic contracts, then P2 high-leverage developer surfaces. | Accepted |
| D12 | Documentation richness follows semantic density, not declaration size. Category-boundary types receive rich comments; obvious members remain concise. | Accepted |
| D13 | Critical neighboring distinctions are repeated at each likely editor-hover entry point, but full conceptual explanations are not duplicated. | Accepted |
| D14 | `Iterate` does not itself promise fresh/repeatable traversal; freshness belongs to concrete source contracts. | Accepted from current source semantics |
| D15 | Remove `intrinsic type Any`. The canonical top proper type `Any` is the root `primitive abstract base class Any`; the `Any` class object is the runtime value of that proper type. Telosdoc must expose one public `Any` identity. | Accepted |
| D16 | The first-wave Universe Telosdoc scope is P0 language foundations + P1 everyday semantic contracts + P2 high-leverage developer surfaces (dispatch, type reflection, structural products, core collections, concurrency). Specialized domain APIs are P3. | Accepted |
| D17 | `Hash` documentation must distinguish canonical key equivalence from public `==` and exact sameness `===`; `KeyEq` is documented as the companion capability when public `Eq` cannot supply the key relation. | Accepted |
| D18 | Runtime type reflection must explicitly distinguish `Type`/`TypeForm`, `TypeShape`, `TypeDescriptor`, and `value.class`. | Accepted |
| D19 | Collection entry-point docs optimize for representation choice: mutability, persistence, identity/value semantics, size/dimension, encounter order, and iterator mutation behavior. | Accepted |
| D20 | Concurrency entry-point docs distinguish `Future` consumer semantics, `CompletionSource` producer settlement, and low-level `Fiber` execution. | Accepted |
| D21 | Deprecation produces a warning by default; a declaration's own implementation does not warn on self-reference. Broader suppression is not implicit. | Accepted |
| D22 | `@since` lives only in retained documentation/PRESENTATION metadata; deprecation survives independently in semantic/API lifecycle metadata even when documentation retention is disabled. | Accepted |
| D23 | Native lifecycle strings are normalized/validated into the same public lifecycle presentation model, but native lifecycle authoring is not the source `@since` Telosdoc channel. | Accepted |
| D24 | Deprecation v1 targets existing canonical attribute-host API units: classes, traits, data declarations/components/cases, fields/stored properties, and callable members. Parameters, modules/packages, type members, and other unsupported hosts are deferred. | Accepted |

## Intended source shape

Availability provenance:

```telos
/// Returns a frozen view of this collection.
///
/// @since 0.7.0
freeze() -> FrozenList<T>
```

Deprecation:

```telos
@deprecated(
  since: "0.9.0",
  message: "Use `Iterator.fromNext` instead.",
)
oldFactory(...) -> Iter<T>
```

Combined provenance and deprecation:

```telos
@deprecated(
  since: "0.9.0",
  message: "Use `Iterator.fromNext` instead.",
)
/// Creates an iterator from a pull function.
///
/// @since 0.4.0
oldFactory(...) -> Iter<T>
```

The two version values have distinct meanings: `@since` is first availability; `@deprecated(since: ...)` is the start of deprecation.