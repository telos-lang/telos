# Testing implementation and migration plan

Status: **candidate implementation plan accompanying the Telos NEXT testing specification**, revised 2026-11-20.

## 1. Preserve the working baseline

Do not remove current `Suite`/`Harness`, the Archon harness parser, or existing
test-target behavior before replacement paths have parity.

## 2. T0 — common identity/result/event types

Introduce:

```text
TestId
SourceIdentity
TestRunIdentity
TestOutcome
FailureOrigin
TestEvent
TestContext
```

Keep `##archon-test` as a compatibility rendering.

## 3. T1 — static `@test` prototype

If generalized `RegistrationDerive` is not yet executable end-to-end, implement
a narrow compiler-known prototype with the same target semantics.

Required:

```text
nullary Unit shape checking
stable TestId
source identity
primary registration
policy contributions
duplicate/orphan diagnostics
```

**Status (commit `9352f2227`).** Partially landed. `@test` stays a library user
attribute; `telos-semantic` recognizes it by declaration identity
(`testing_attribute.rs`) and emits `testing.illegal_test_target`
(non-method target, class-side, parameters, generic parameters, non-`Unit`
result) and `testing.registration_key_conflict` (second `@test` on one member).
Not done: compiler-issued `TestId`, source identity, policy contributions,
orphan diagnostics (T2/T3). Limits: marker matched by module path
`registration` plus name `test` (no package identity on `ModuleId`); the
`Unit` result check is syntactic; only class and class-member attributes are
covered; codes use underscores like `attr.conformance_required`.

## 4. T2 — runtime catalog and private entry table

Emit:

```text
public RuntimeTestCatalog
private TestEntry table
```

Acceptance:

- `archon test --list` does not invoke bodies;
- descriptors cannot be used as arbitrary invocation capabilities;
- stale entry IDs are rejected.

**Status (prototype).** Landed as an optional `TEST_CATALOG` container section
(tag 8, capability bit `TEST_CATALOG`) projected from the package snapshot's
`@test` attribute analyses (`telos-semantic::testing_attribute::collect_test_targets`,
`telos-core` `project_test_catalog_section`). `archon test --catalog` reads the
section only; no program is loaded and no body runs. `TestId` is a 128-bit
domain-separated digest of package digest, module, owner, selector and
occurrence; validation recomputes it, so forged ids are rejected, and
`TestCatalogSectionV1::resolve(entry, id)` rejects stale plans. Gaps against
the full T2 shape: entries name their target by strings (not portable stable
refs); no `SourceLocation` span, tags, policy or kind descriptor; no generated
execution adapters, so the runtime still discovers by reflection; the
runtime does not yet verify `TestEntryId` before invocation (T3); default
`archon test --list` is still the runtime listing, so programmatic
`suite.case(...)` cases are not in the catalog.

## 5. T3 — pre-run plans

Move filters to catalog selection and pass selected entry IDs to the runtime.

Acceptance:

- filtered-out tests do not execute;
- expensive properties can be excluded without paying their generation cost.

**Status (prototype).** Archon plans before it starts the runtime
(`archon/src/test_plan.rs`): it reads the artifact's `TEST_CATALOG`, selects
entries by name filter or by `--id <TestId>` (ids as printed by
`archon test --catalog`), re-reads the artifact at launch and rejects the plan
if any entry id no longer resolves (stale plan), and sends the deselected
entries to the runtime as `ARCHON_TEST_DESELECT`; testkit skips them before an
instance, setup or generated data exists. Gaps: the runtime receives
`Class::method` names, not entry ids, and matches them to `suite::case`, which
holds only for default-named suites (`TestCatalog.suite`); the runtime does not
verify ids itself; hand-registered cases are outside the catalog and keep the
runtime name filter; only the name and explicit id selectors exist (no tags,
kinds, previous-failure, changed-dependency or shard selection); `--id` errors on
any target without a catalog.

## 6. T4 — generalized attribute registration

Migrate the prototype onto accepted `RegistrationDerive` once available.
Observable testing semantics remain stable.

## 7. T5 — assertions and event transport

Implement canonical assertion source capture and direct structured event
transport.

The sentinel becomes a compatibility adapter only.

## 8. T6 — isolation/reporting

Add:

```text
deadlines
VM/subprocess isolation
crash classification
output capture
attachments
JSON/JUnit
history
sharding
watch mode
```

## 9. T7 — compile/source tests

Add source-test discovery and structured diagnostic matching without pretending
compile-fail cases belong to a successful runtime artifact.

## 10. T8 — typed test doubles

Ship testkit/testing utilities over accepted typed interception/proxies.

## 11. Legacy removal gate

Remove a legacy runner/protocol only after:

- selected-case parity;
- failure/skip parity;
- timeout parity;
- CI reporter parity;
- package migrations;
- explicit compatibility tests.
