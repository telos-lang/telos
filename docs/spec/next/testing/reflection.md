# Reflection for testing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-20.

## 1. Required descriptive surface

Subject to ordinary reflection authority, testing/tooling should be able to
observe:

- canonical declaration identity;
- source identity/span;
- callable selector where applicable;
- parameter descriptors and labels;
- parameter/result types;
- declaration attributes;
- parameter/component attributes where retained;
- test registration descriptors;
- registration/derivation provenance where exposed by ordinary reflection.

This extends ordinary callable reflection; it does not define a testing-only
reflection universe.

## 2. Parameter/component metadata

Property derivation benefits from canonical metadata on:

```text
callable parameters
data product components
tuple-shaped components
record-shaped components
sum variants and payload components where applicable
```

The candidate attribute specification already identifies component attribute
retention as an implementation gap.

## 3. Reflection versus catalog

Runtime reflection and artifact test catalogs serve different use cases.

```text
reflection
    running-program observation

artifact catalog
    pre-execution runner selection
```

They may share descriptor structures but neither should force the other's
execution model.

## 4. Non-exposed authority

Reflection does not expose:

- private `TestEntry` thunks;
- hidden test receivers;
- fixture/resource capabilities;
- proxy target/interceptor captures;
- continuations;
- attribute elaboration builders/contexts;
- post-publication registration mutation APIs.
