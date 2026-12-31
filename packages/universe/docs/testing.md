# `universe.testing`

`universe.testing` is the builtin testing module inside `universe`. It replaces the former standalone `packages/testkit` package.

## Main exports

- Registration attributes: `@test`, `@example`, `@bench`, `@tag`, `@timeout`, `@isolate`, `@skip`, and `TestIsolation`.
- Runtime suite and runner types: `Suite`, `CasePolicy`, `Harness`, `TestCatalog`, `TestDescriptor`.
- Outcomes, events, and rendering: `TestOutcome`, `TestEvent`, `TestEventStream`, `EventWire`, `OutcomeRenderer`.
- Identity and context: `TestId`, `TestLane`, `TestRunIdentity`, `TestInstanceIdentity`, `SourceIdentity`, `TestContext`.
- Assertions live in `universe.testing.assertions`.

## Module headers

Test modules may declare `@!suite` (explicit suite using the module path as its name) or `@!suite("suite_name")` (explicit suite with a custom reporting and filter name). `suite` is a module-header attribute only and is rejected on classes and other declarations.
