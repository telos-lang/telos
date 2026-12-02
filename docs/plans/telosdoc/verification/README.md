# Verification

## Foundational documentation content

For each P0 declaration:

- the first paragraph is meaningful in isolation as an IDE hover;
- the comment is self-contained for normal developer use;
- required neighboring distinctions from `docs/dev/telosdoc/universe.md` are explicit;
- no specification invariant IDs, compiler passes, witness machinery, storage representations, or migration history leak into public prose;
- declaration references resolve without ambiguity;
- every `telos` fenced example compiles/runs/fails according to its declared example mode;
- conceptual `text` examples are not accidentally treated as source code;
- rendered documentation preserves headings, lists, code blocks, and references.

Specific semantic regression checks:

- `AnyForm` is documented as a more specific type of reified form values, not as a domain disjoint from `Any`;
- generated/source documentation exposes one public `Any` declaration only: the root class object that is also the runtime value of the top proper type;
- `Type` is the `Kind::Type` specialization of `TypeForm`;
- `SubtypeOf<B>` does not imply runtime testability;
- `TestOf<B>`/`Narrow<B>` do not define a second membership relation;
- `Meta<C>` is not described as a `Metaclass`;
- `Class` is not described as the exact runtime class of class objects;
- `Behavior.hasInstance` is distinguished from semantic `is`;
- `Object` and `Value` are sibling strata beneath `Any`;
- `Dynamic` is described as a gradual boundary, not an ordinary proper type.

## Everyday semantic foundations

For P1 comments:

- `Option` vs `Result` selection guidance is explicit and concise;
- `Iter.next` documents sticky exhaustion;
- `Iter` documents laziness without implying all operations are lazy;
- `Iterate` does not promise fresh or repeatable traversal;
- `Eq` states reflexive/symmetric/transitive laws;
- `Hash` explains that canonical key equivalence and hashing are paired obligations;
- `KeyEq` is distinguished from public `==` and exact sameness `===`;
- `PartialOrd` includes `Ordering::Unordered`;
- `Ord` forbids `Ordering::Unordered` and agrees with `Eq` on equality;
- `Error` vs `Result` control-flow guidance is explicit;
- `Unit` is documented as the one-valued empty tuple type;
- `Bool` is documented as the closed two-variant truth type without exposing VM representation.

## High-leverage developer surfaces

For P2 comments:

- `Selector` is one exact dispatch identity while `SelectorPattern` may match a family;
- `Message` is documented as a typed invocation value, not as a VM container;
- `Method` denotes one reflected implementation while `Family` denotes a live callable capability over a selector domain;
- `Family`/`Invocation`/`Proceed` preserve live-send semantics rather than implying a frozen implementation call;
- `TypeDescriptor` is distinguished from the represented `Type` value and from `value.class`;
- `TypeShape` is documented as a one-level public view, not compiler representation;
- `Tuple`, `Record`, and `Pack` document shape as part of type and have distinct developer-use guidance;
- `List`/`Array`/`Vector`/`Buffer` distinguish mutability, growth, static dimension, and bounded construction;
- `Map`/`Set` vs `MutMap`/`MutSet` distinguish persistent value semantics from mutable identity;
- keyed collection docs preserve canonical key-equivalence semantics and encounter-order guarantees without exposing storage layout;
- mutable keyed collection docs state fail-fast active-iterator behavior where applicable;
- `Future` states pending -> fulfilled/rejected settle-once semantics;
- `await` returns fulfillment or re-raises rejection;
- `CompletionSource` is producer-side control while `Future` is the consumer-visible outcome;
- `Fiber` is positioned as lower-level cooperative execution rather than the default async abstraction.

## Documentation-density checks

Review rendered and source forms together:

- type-level comments should not become method inventories;
- repeated contrasts should be limited to likely independent entry points;
- obvious parameters should not receive boilerplate `@param` text;
- examples should demonstrate a semantic decision or guarantee;
- member comments should not repeat type-level prose unless the member changes evaluation, failure, identity, or ownership behavior.

## `@since`

- Canonical `MAJOR.MINOR.PATCH` parses and survives documentation resolution.
- Duplicate `@since` is diagnosed.
- Shorthand, free-form, prefixed, prerelease/build, overflow, and leading-zero
  versions are rejected by the v1 grammar.
- `@since` survives compiler artifact serialization/deserialization.
- Generated docs render it once and consistently.
- Existing directives remain behaviorally unchanged.

## `@deprecated`

- V1 accepts only classes, traits, data declarations/components/cases,
  fields/stored properties, and callable members supported by the canonical
  attribute-host pipeline.
- Parameters, modules/packages, type members, and unsupported hosts are rejected.
- `message` is required; `since` is optional; replacement metadata is not part of v1.
- Malformed metadata is diagnosed at the declaration.
- A use of a deprecated declaration produces the expected diagnostic.
- The declaration's own implementation/migration shim behavior follows the ratified policy.
- Generated docs and symbol presentation show deprecated state without a doc directive.
- Replacement references, if supported, resolve as declarations rather than unchecked strings.
- Deprecation metadata survives artifacts and incremental/reloaded compilation paths.

## Combined metadata

A declaration may be both available-since and later-deprecated:

```text
available since 0.4.0
deprecated since 0.9.0
```

Tests must verify these values remain independent and are rendered with their distinct meanings.

## Regression gates

- Telosdoc parser and directive tests.
- Telosdoc reference-resolution tests.
- Telosdoc checked-example tests.
- Telosdoc artifact round-trip tests.
- Doc-site rendering tests, including hover/summary presentation where applicable.
- Attribute semantic tests.
- Compiler diagnostic tests.
- Native/generated-surface checks if attributes are carried there.
- Universe documentation lint for missing summaries and unsupported directives.