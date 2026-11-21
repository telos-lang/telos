# Common testing developer API

Status: **candidate developer-facing specification for Telos NEXT**, revised 2026-11-21.

This document defines the intended ergonomic source and CLI surface. Exact
library qualification may evolve, but the semantics are normative for this
proposal.

## 1. Minimal unit test

A test may live in any module that belongs to the selected production target:

~~~telos
@test
emptyListHasZeroSize() -> Unit {
  expect(List<Int>().size == 0)
}
~~~

The ordinary case requires no explicit suite, runner, registration call,
reflection scan, or test-target manifest entry.

## 2. Integration test roots

A conventional integration root creates an integration target:

~~~text
tests/public-api.telos
~~~

Tests registered in that target exercise the package as an external consumer.

A multi-module integration target uses one root plus ordinary modules:

~~~text
tests/http/<canonical root>
tests/http/client.telos
tests/http/server.telos
~~~

This is one integration target named "http", not one target per file.

## 3. Common policy attributes

Test identity is separate from optional policy:

~~~telos
@test
@tag(#fast)
@tag(#storage)
@timeout(Duration.seconds(1))
createsUser() -> Unit {
  ...
}
~~~

Representative attributes are @test, @tag(Symbol), @timeout(Duration),
@isolate(IsolationPolicy), and @skip(String).

For one registered test, tags are repeatable and value-deduplicated; timeout,
isolation, and skip are singleton contributions; orphan policy contributions
are errors; incompatible primary kinds such as @test and @property conflict.

## 4. Programmatic suites

Programmatic suites remain available for genuinely dynamic cases and migration:

~~~telos
let suite = Suite("users")
suite.case("creates user", || { ... })

let harness = Harness()
harness.register(suite)
harness.run
~~~

They are not the preferred registration mechanism for statically knowable
tests. Static tests must be catalogable without executing a user-authored
runner.

## 5. Assertions

Baseline APIs include:

~~~telos
expect(condition)
expectEqual(actual, expected)
fail(message)
~~~

Compiler assistance is keyed by canonical assertion declaration identity, not
source spelling.

## 6. Runtime context

Tests that need runtime facilities may use scoped APIs backed by TestContext,
including temporary directories, cancellation/deadline observation,
attachments/output, deterministic seed roots, and cleanup registration.

The developer API should prefer scoped helpers over a mutable global current
test object.

## 7. Archon workflows

Target workflows include:

~~~sh
archon test
archon test parser
archon test --lib
archon test --bin server
archon test --test public-api
archon test --tests
archon test --source
archon test --runtime
archon test --list
archon test --tag fast
archon test --kind property
archon test --failed
archon test --replay <token>
~~~

The precise set of implemented flags is tracked in migration.md and
verification.md. The semantic distinction between unit, integration, source,
and runtime selection is defined here and in targets-and-discovery.md.
