# Reflection for testing

Status: **candidate normative specification for Telos NEXT**, revised 2026-11-21.

## 1. Descriptive surface

Subject to ordinary reflection authority, testing/tooling may observe canonical
declaration identity, source identity/span, callable selector where applicable,
parameter/result metadata, retained declaration/component attributes, test
registration descriptors, and exposed registration/derivation provenance.

This extends ordinary callable reflection; it does not define a testing-only
reflection universe.

## 2. Reflection versus static catalog

Reflection and artifact catalogs serve different use cases:

~~~text
reflection
    running-program observation

artifact catalog
    pre-execution static runner selection
~~~

**TEST-REFLECTION-NONDISCOVERY.** General runtime reflection is not the
authoritative discovery mechanism for statically registered tests. A runner
does not scan Behavior.methods or declaration attributes to reconstruct the
static catalog.

Reflection may expose descriptive @test metadata without exposing invocation
authority.

## 3. Component metadata

Property derivation may consume canonical metadata for callable parameters,
data-product components, tuple/record-shaped components, and sum payload
components where ordinary reflection retains it.

## 4. Non-exposed authority

Reflection does not expose private TestEntry thunks/adapters, hidden test
receivers, fixture/resource capabilities, proxy captures, continuations,
attribute elaboration builders/contexts, or post-publication registration
mutation APIs.
