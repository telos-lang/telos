# Common testing developer API

Status: **candidate developer-facing specification for Telos NEXT**, revised 2026-11-21.

This document defines the intended ergonomic source and CLI surface. Exact
library qualification may evolve, but the semantics are normative for this
proposal.

## 1. Minimal unit test

A test may live in any reachable module of a test-enabled production target:

~~~telos
@test
emptyListHasZeroSize() -> Unit {
  expect(List<Int>().size == 0)
}
~~~

The ordinary case requires no explicit suite, runner, registration call,
reflection scan, [tests] table, or [[test]] entry.

## 2. Minimal integration test

With default manifest conventions:

~~~text
project/
├── Archon.toml
├── src/
└── tests/
    └── public-api.telos
~~~

public-api.telos is inferred as integration target public_api. Static tests
registered in its module graph exercise the package through the external library
surface.

A grouped target may use:

~~~text
tests/http/.telos
tests/http/client.telos
tests/http/server.telos
~~~

which is one target http, not one target per nested module.

## 3. Non-default runtime tests world

Authors only need [tests] when changing defaults or resolving a collision:

~~~toml
[tests]
namespace = "parse_conformance"
path = "conformance/runtime"
~~~

Explicit [[test]] remains available for a non-conventional entry.

The source-fixture convention remains package-relative tests/source regardless
of this runtime path.

## 4. Common policy attributes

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

Tags are repeatable/deduplicated; timeout, isolation, and skip are singleton
contributions; orphan policy contributions are errors; incompatible primary test
kinds conflict.

## 5. Programmatic suites

Programmatic Suite/Harness remains available for genuinely dynamic cases and
migration:

~~~telos
let suite = Suite("users")
suite.case("creates user", || { ... })

let harness = Harness()
harness.register(suite)
harness.run
~~~

It is not the preferred registration mechanism for statically knowable tests.
Static tests must be catalogable without executing an authored runner.

## 6. Assertions and context

Baseline assertion APIs include expect, expectEqual, and fail.

Tests needing runtime facilities use scoped helpers backed by TestContext for
temporary directories, cancellation/deadline observation, deterministic seed,
attachments/output, and cleanup.

Filtered/skipped static tests do not acquire test-scoped fixtures.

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

--test public-api selects a target. A positional parser argument is a test text
filter after target selection.

The precise staged flag availability is tracked in the [historical migration plan](../../../implementation-spec/architecture-history/testing/candidate-spec-migration.md) and
[verification record](../../../implementation-spec/architecture-history/testing/candidate-spec-verification.md).
