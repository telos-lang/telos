# TelosDoc expectations and unified testing

**Status:** proposed normative specification, 2026-12-11.
**Scope:** general TelosDoc observations; language-level module attributes and attribute expressions; Archon discovery, execution and corpus migration.
**Owns:** scope, invariants, specification authority and release boundaries.

## End state

A module in a configured tests world is an implicit suite unless it declares `@!test`. Explicit `@!suite` configures a suite; ordinary `@test` registers an executable callable. TelosDoc `@expect` describes independently verifiable source properties, including inside ordinary production modules. It never registers a test. Existing executable testkit assertions remain supported.

~~~telos
//! Stress qualification of memoization.
//!
@!suite
@!tag(#stress, #memoization)
@!timeout(900s)

from testkit import test, tag, timeout
from universe.time.testing import ManualClock
from weave_composable_api import Weave
from weave_composable_api.intercept import Memoize
from .support.fixtures import Pure

/// The store remains bounded under key churn.
/// @issue [memo.key_churn](https://...)
@test
fn aMemoStoreNeverExceedsItsCapacityUnderKeyChurn() -> Unit {
  let memo = Memoize.everything(capacity: 64, clock: ManualClock(0))
  let svc = Weave.of(Pure()).with(memo).build
  let mut n = 0
  while n < 5000 {
    svc.square(n)
    n = n + 1
  }

  /// Bounded by construction.
  /// @expect 64
  /// @expect.type Int
  memo.stats.entries

  /// @expect 4936
  /// @msg Every overflow must evict exactly one entry.
  memo.stats.evictions
}
~~~

The example preserves the original final-state checks. Checking the invariant on every iteration is a separate strengthening. The issue URL is illustrative.

## Non-negotiable invariants

- An expectation consumes established authority; it does not contextualize the expression, supply an implicit type annotation, resolve overloads, change static demand in the ordinary checker, or rewrite executable source.
- Expected types and patterns are independently resolved. Canonical identities, not formatted names or guest equality, establish equality where identity is required.
- An actual required observation must be available and match. Each active runtime site must execute at least once; every occurrence must match.
- Intended language rejection cannot be satisfied by setup, resource, host, stale-artifact or verifier failures.
- Production execution has no observation machinery or overhead when disabled. Observation-enabled execution is not physical optimization evidence.
- Registration and policy are language attributes; descriptions, issue references and observations are TelosDoc. No duplicate metadata authority for selection policy.
- End state has no dedicated fixture registration directive, separate fixture descriptor or golden expectation sidecars. Ordinary Archon package manifests and host-level tests remain.
- No named source-location annotation or location-reference grammar is part of the new design. Diagnostics attach directly to source constructs; exact range and related-label tests that cannot be represented retain host-level coverage.

## Authority map

| Document | Responsibility |
| --- | --- |
| [01](01-module-registration-and-discovery.md) | Module attributes, suite/test topology, early discovery |
| [02](02-attribute-expressions-and-policies.md) | Getter-based attribute expressions, policy vocabulary, inheritance |
| [03](03-telosdoc-syntax-and-metadata.md) | Dotted directives, arguments, payload delimiters, issue and message metadata |
| [04](04-attachment-and-activation.md) | Site identity, attachment, verification ownership and phase requirements |
| [05](05-semantic-and-static-observations.md) | Canonical types, static values, checked Tuple facts |
| [06](06-runtime-and-value-observations.md) | Pattern algebra, VM protocol, multiplicity |
| [07](07-output-and-failure-observations.md) | Output, diagnostics, guest errors and outcome matching |
| [08](08-archon-execution-and-artifacts.md) | Shared engine, catalog, execution, isolation, cache boundaries, reports |
| [09](09-migration-and-qualification.md) | Legacy preservation, migration and acceptance |

This plan extends and, when implemented and accepted, supersedes overlapping general expectation syntax/runner rules in ../../../language/tuples/spec/40-functional-conformance-and-observational-expectations.md and ../../../language/tuples/impl-spec/08-expectations-migration-and-qualification.md. Those files still own Tuple-specific evidence and gate obligations, including independent physical and artifact qualification in 41–43. It also proposes changes to docs/spec/next/testing/{registration,targets-and-discovery,developer-api,compile-time-testing,catalog-and-planning}.md. Do not interpret the unchanged historical documents as a second new syntax authority. Until migration, legacy fixtures remain legacy inputs. Update canonical specs and migration dispositions together at integration; no retroactive claims of passing tests.

## Source baseline

Inspected live worktree: packages/testkit/src/registration.telos (typed policy contributions), telos-compiler-artifact/src/test_catalog_v2.rs (stable IDs and metadata), archon/src/source_test/{fixture,matcher,extract,materialize,mod}.rs (legacy check-only source lane), archon/src/cli.rs and test_plan.rs (selection), telos-ast/src/parser.rs (single-name attributes), telos-doc/src/directive.rs and telos-semantic/src/documentation.rs (existing doc vocabulary/attachment), telos-core/src/compiler/attributes.rs and compiler/lib/class_decl.rs (mode/metadata axes), packages/weave-composable-api/tests/stress_test.telos (actual stress fixture).

Implementation-grounded review: existing @! syntax already parses inert module metadata, and ordinary numeric suffix expressions already desugar to lexical calls. Extend those facilities; do not introduce a parallel header grammar or dedicated duration lexer. Typed module policy, getter-based attribute expressions, duration suffix bindings/header admission, local docs, semantic extraction, runtime probes and full isolation enforcement remain requirements. See ../impl-spec/00-architecture-verification.md. No production implementation is authorized by this specification alone.
