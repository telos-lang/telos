# Test identity, names, and selection

Status: **candidate normative specification for Telos NEXT**, established 2026-11-21.

This document defines logical test-target identity, stable test identity,
human-readable names, repeat identities, and the selection algebra used by
Archon. Display strings are deliberately separated from semantic identity.

## 1. Test-target identity

A runtime test target has a structured logical identity equivalent to:

~~~telos
data TestTargetRole {
  LibraryUnit,
  BinaryUnit(_ name: Symbol),
  Integration(_ name: Symbol),
  Example(_ name: Symbol),
  Bench(_ name: Symbol),
}

data TestTargetIdentity(
  package: StablePackageIdentity,
  role: TestTargetRole,
)
~~~

Whether an integration target was inferred from convention or written as an
explicit [[test]] entry is provenance, not a different target kind. An inferred
and explicit target with the same normalized package/role/name therefore
collide.

`Example(name)` and `Bench(name)` are package-target roles corresponding to
manifest `[[example]]` and `[[bench]]` targets. They are intentionally
different from declaration registrations `@example` and `@bench`.
A declaration registration never changes its owning package target's role and
never manufactures a package target.

**TEST-TARGET-IDENTITY.** Runtime target identity is structured package + role
identity. It is not an entry-module string and not an artifact file name.

## 2. Stable static TestId

A static declaration test is identified from stable semantic provenance:

~~~text
package identity
target identity
module identity
canonical declaration identity
primary test-kind identity
registration occurrence when the owning attribute model requires it
~~~

The artifact digest, target build directory, checkout path, VM allocation, and
display name are excluded.

**TEST-ID-NONARTIFACT.** Rebuilding an otherwise logically unchanged test does
not intentionally change its stable TestId merely because artifact bytes or
package digests changed.

Renaming or moving a declaration follows the owning stable declaration/module
identity rules; testing does not add a separate aliasing system.

## 3. Source-test identity

A source/toolchain test uses equivalent package-relative logical provenance:

~~~text
package identity
source-test kind
canonical fixture-relative path
fixture case/subcase identity where present
~~~

Absolute host checkout paths do not participate.

The current source-fixture implementation issues the same opaque 128-bit
`TestId` type used by runtime registrations from a separate source-test hash
domain over logical package identity and canonical fixture-relative path.
Runtime and source TestIds therefore share persistence/selection machinery
without sharing an identity namespace.

## 4. TestInstanceIdentity

One logical test may execute more than once in one run. Runtime observations
therefore use:

~~~telos
data TestInstanceIdentity(
  run: TestRunIdentity,
  test: TestId,
  ordinal: Int,
)
~~~

The ordinal distinguishes explicit repeats, reruns, property engine attempts
that are exposed as separate common test instances, or other runner-controlled
re-executions. Internal Hypothesis examples normally remain progress beneath one
property TestInstance rather than becoming common static tests.

**TEST-INSTANCE-DISTINCT.** Failure/event attribution uses TestInstanceIdentity
when one TestId can execute more than once in a run.

## 5. Canonical display projection

Tools derive a stable human-readable projection from structured descriptor
fields. The baseline textual form is:

~~~text
<package>::lib::<module>::<declaration>
<package>::bin:<binary>::<module>::<declaration>
<package>::test:<target>::<module>::<declaration>
<package>::example:<target>::<module>::<declaration>
<package>::bench:<target>::<module>::<declaration>
<package>::source::<fixture-path>
~~~

Examples:

~~~text
state::lib::state.cells::CellTests::read
server::bin:server::server.cli::CliTests::help
parse::test:public_api::parse_tests.public_api::rejectsInvalidInput
docs::example:quickstart::docs.quickstart::renders
measure::bench:throughput::measure.hash::throughput
parse::source::types/return-mismatch
~~~

The declaration component may include an owner and selector projection where
needed to disambiguate overloads.

**TEST-DISPLAY-NONSEMANTIC.** Display projections are filterable and
diagnostic-friendly but are not TestId, TestEntryId, or invocation authority.

## 6. Text filter semantics

The compatibility positional filter and --filter form use a literal,
case-sensitive substring match over the canonical display projection unless a
future CLI specification explicitly introduces another syntax.

A module name therefore narrows tests by text; it does not create or select a
module-as-target.

## 7. Structured selectors

Structured selectors operate on descriptor fields rather than parsing display
text:

~~~text
package/workspace selector
runtime/source lane selector
target-role selector
named target selector
test kind
tag include/exclude
stable TestId
previous-failure set
changed-dependency set
shard
text filter
~~~

Selection is conceptually set intersection after the initial package/workspace
candidate set. Positive explicit TestId values first restrict the candidate set
to those IDs; other supplied selectors may narrow it further.

**TEST-SELECTION-COMPOSITIONAL.** Reordering independent declarative selectors
does not change the selected set.

A selector naming a TestId absent from the selected workspace/package catalog is
an error, not a silent empty match.

## 8. Target selector versus test selector

--test NAME selects one integration/explicit test target. It does not select a
case named NAME.

A positional text filter selects tests after target selection.

This distinction is intentionally Cargo-like and must remain visible in help and
diagnostics.

## 9. Listing

Human listing should include the canonical display projection and may include
the stable TestId. Machine listing exposes structured descriptor fields.

Listing never fabricates dynamic children that do not exist before execution.

## 10. History and persistence

Failure history, timing history, flakiness metadata, IDE test nodes, replay
routing, and changed-test caches key logical tests by stable TestId.

ArtifactIdentity and TestEntryId may be retained as provenance for one result
record, but they are not the persistent primary key.
