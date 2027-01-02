# Universe error implementation tickets

The 44 tickets cover the [eleven ratified decisions](../../../plans/universe/errors/decisions.md#ratification-register) and [nine work units](../../../plans/universe/errors/implementation.md#dependency-order). The [baseline](../../closed/universe.errors.baseline.md) and [specification map](../../closed/universe.errors.authority.md) support [bootstrap](../../closed/universe.errors.bootstrap.md).

The core release depends on 41 tickets. Two more deliver postfix `?` and checked conversions together. One qualifies a platform I/O provider when a real provider exists. List the enabled features in the [portability ticket](universe.errors.portability.md). Omitting either extension leaves its tickets planned.

The [checkpoint](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md#g5-recipe-admission)
tracks 27 planned, 0 open and 17 closed tickets. The coordinated G2–G4
debug checks passed. G5 closed [T0253](../../closed/universe.errors.recipes.md),
[T0254](../../closed/universe.errors.generation.md) and
[T0255](../../closed/universe.errors.recipe-artifacts.md).
[T0256](universe.errors.reports.md) is ready for G6. Retirement remains at G9.

## How to use the queue

- Each file owns its scope, implementation steps, acceptance checks and verification evidence. Its frontmatter carries the stable ticket code, status, priority, work unit, gate, decisions and direct prerequisites. Follow the dependency links in the ticket. Rows within one work unit can have different prerequisites.
- P0 covers the shared ABI change through G4. P1 completes the standard migration and release. P2 covers extensions with separate enablement. Priority never waives a dependency. G7 also records the migration wave.
- This dedicated folder holds the planned queue. Follow the [workflow lifecycle](../../README.md) when commissioning work. Keep one copy of each ticket and preserve its code across moves. Update links, counts and the owning record together. [DIAG001.C1.P2](../../../../implementation/DIAG001-result-error-surface/C1-result-errors/CHECKPOINT.md) owns execution.
- Record the exact source revision, local changes, toolchain, image, feature set, selected tests and observations in the [implementation record](../../../../agents/implementation-record-lifecycle-convention.md). Keep implementation and verification status separate. A failing required check stays open.

## Dependency map

After G2, handler work and recipe generation can proceed independently. Keep the G2–G4 ABI private until handlers, extraction and the application bridges work together, with explicit witnesses for every remaining guest class. G6 joins the G4 and G5 branches. G7 moves each family with its consumers. G8 can proceed alongside reporting and migration once its own prerequisites hold. G9 tests the selected combination.

### [T1 · Baseline and specification owners](../../../plans/universe/errors/implementation.md#t1-baseline-and-specification-changes)

| Ticket | Requires | G1 evidence |
|---|---|---|
| [Freeze the existing behavior](../../closed/universe.errors.baseline.md) | Ready | Prior image, consumer fixtures and observed failures |
| [Reconcile the owning specifications](../../closed/universe.errors.authority.md) | Ready | Approved rule, owner and test for each decision |

### [T2 · One structured raise](../../../plans/universe/errors/implementation.md#t2-prove-one-structured-error-from-source-to-runtime)

| Ticket | Requires | G2 evidence |
|---|---|---|
| [Register the trait and alias](../../closed/universe.errors.bootstrap.md) | Freeze the existing behavior · Reconcile the owning specifications | Distinct trait, alias and temporary class identities |
| [Prove conformance and class composition](../../closed/universe.errors.conformance.md) | Register the trait and alias | Generic and erased calls plus an identity-bearing plugin |
| [Check throw and raise](../../closed/universe.errors.raise-checking.md) | Prove conformance and class composition | One checked operation with a terminating mediated route |
| [Run the first structured raise](../../closed/universe.errors.raise-execution.md) | Check throw and raise | Root catch preserves the original TypeError and call site |

### [T3 · Handler matching and cleanup](../../../plans/universe/errors/implementation.md#t3-extend-the-existing-control-machinery)

| Ticket | Requires | G3 evidence |
|---|---|---|
| [Parse typed handlers](../../closed/universe.errors.handler-syntax.md) | Run the first structured raise | Ordered clauses, exact targets and a hygienic catch-all |
| [Check handler membership](../../closed/universe.errors.handler-proof.md) | Parse typed handlers | Authorized type tests, callback arity and branch joins |
| [Root the occurrence](../../closed/universe.errors.occurrence.md) | Run the first structured raise | Surviving roots and bounded frames across suspension |
| [Execute handlers and cleanup](../../closed/universe.errors.control.md) | Check handler membership · Root the occurrence | Saved exits, handler misses and a failing cleanup |

### [T4 · Result, Option and asynchronous boundaries](../../../plans/universe/errors/implementation.md#t4-correct-extraction-and-preserve-application-boundaries)

| Ticket | Requires | G4 evidence |
|---|---|---|
| [Fix Result and Option extraction](../../closed/universe.errors.extraction.md) | Execute handlers and cleanup | Wrong-case assertion versus domain propagation |
| [Type the capture bridges](../../closed/universe.errors.capture.md) | Execute handlers and cleanup | Returned values, nested Results and captured occurrences |
| [Preserve asynchronous failures](../../closed/universe.errors.async.md) | Type the capture bridges | Rejection, captured raise and independent awaiters |
| [Diagnose discarded outcomes](../../closed/universe.errors.discard.md) | Fix Result and Option extraction · Preserve asynchronous failures | Discard diagnostics and one compatible bridge image |

### [T5 · Error attributes and generated witnesses](../../../plans/universe/errors/implementation.md#t5-generate-ordinary-evidence-and-tooling-metadata)

| Ticket | Requires | G5 evidence |
|---|---|---|
| [Bind error recipes](../../closed/universe.errors.recipes.md) | Run the first structured raise | Canonical annotation, checked fields and format specs |
| [Generate ordinary witnesses](../../closed/universe.errors.generation.md) | Bind error recipes | Complete declarations, causes and atomic publication |
| [Transport recipe evidence](../../closed/universe.errors.recipe-artifacts.md) | Generate ordinary witnesses | Remapped recipes and precise invalidation |

### [T6 · Reports, console output and developer tools](../../../plans/universe/errors/implementation.md#t6-produce-one-diagnostic-per-chosen-sink)

| Ticket | Requires | G6 evidence |
|---|---|---|
| [Compose application reports](universe.errors.reports.md) | Diagnose discarded outcomes · Transport recipe evidence | Lazy context, typed search and occurrence round trips |
| [Render bounded diagnostics](universe.errors.rendering.md) | Compose application reports | Bounded output, fallback and hint precedence |
| [Connect console and host sinks](universe.errors.console.md) | Render bounded diagnostics | One delivery to the selected sink and host format |
| [Integrate editor assistance](universe.errors.assistance.md) | Compose application reports | Completion, rename, fixes and documentation |
| [Verify disclosure and reporting](universe.errors.disclosure.md) | Connect console and host sinks · Integrate editor assistance | Redaction, failed rendering and access controls |

### [T7 · Universe migration](../../../plans/universe/errors/implementation.md#t7-migrate-families-in-waves)

Use the [family checks](#shared-family-checks) for each row. Within a wave, independent owners can work together. The client audit closes wave 6. A provider may qualify separately before its first release.

| Wave | Ticket | Requires | G7 evidence |
|---|---|---|---|
| 1 | [Migrate structured conditions](universe.errors.structured.md) | Verify disclosure and reporting | TypeError, Unimplemented, Unsupported, acquisition and URI |
| 1 | [Preserve decoding facts](universe.errors.text.md) | Verify disclosure and reporting | UTF-8, Int, Float and Bool parsing through real callers |
| 1 | [Return selector failures](universe.errors.selectors.md) | Verify disclosure and reporting | Exact decoder failures returned in the declared Result |
| 2 | [Retain argument coordinates](universe.errors.arguments.md) | Migrate structured conditions · Preserve decoding facts · Return selector failures | Arguments, intervals, overlap and shared indexing declarations |
| 2 | [Migrate collection failures](universe.errors.collections.md) | Retain argument coordinates | Index, key, slice and conflict payloads without partial writes |
| 2 | [Qualify tuples and strict zip](universe.errors.iteration.md) | Retain argument coordinates | Tuple bounds and strict zip coordinates across both paths |
| 3 | [Migrate contract checks](universe.errors.contracts.md) | Migrate collection failures · Qualify tuples and strict zip | Three contract cases and protected attribute contexts |
| 3 | [Migrate the test framework](universe.errors.testing.md) | Migrate contract checks | Assertion operands, registration, classification and event order |
| 4 | [Classify numeric failures](universe.errors.numeric.md) | Migrate the test framework | Arithmetic operations, range and evaluation failures |
| 4 | [Migrate time and random guards](universe.errors.domain-guards.md) | Migrate the test framework | Calendar, clock, backoff, random input and entropy guards |
| 4 | [Separate resource limits](universe.errors.limits.md) | Migrate the test framework | Managed capacity versus terminal host policy |
| 4 | [Classify dynamic boundaries](universe.errors.dynamic.md) | Migrate the test framework | Dynamic arguments, class failures, mutations and malformed state |
| 5 | [Preserve dispatch distinctions](universe.errors.message-misses.md) | Classify numeric failures · Migrate time and random guards · Separate resource limits · Classify dynamic boundaries | Sent message, access denial and filtered suggestions |
| 5 | [Migrate scheduler failures](universe.errors.fiber-errors.md) | Classify numeric failures · Migrate time and random guards · Separate resource limits · Classify dynamic boundaries | Fiber states, deadlock, self-adoption and timeout winner |
| 5 | [Protect buffered stream state](universe.errors.streams.md) | Migrate scheduler failures | Pending bytes, retries, busy flags and both finish outcomes |
| 5 | [Qualify a platform I/O provider](universe.errors.io-provider.md) | Protect buffered stream state | Optional provider with genuine platform evidence |
| 6 | [Migrate clients and exports](universe.errors.clients.md) | Preserve dispatch distinctions · Protect buffered stream state | Resolved declarations, packages, examples and embedded sources |

### [T8 · Optional postfix propagation](../../../plans/universe/errors/implementation.md#t8-postfix-propagation-and-checked-conversion)

| Ticket | Requires | G8 evidence |
|---|---|---|
| [Check explicit conversions](universe.errors.conversions.md) | Diagnose discarded outcomes · Transport recipe evidence | Direct destination-owned witnesses and overlap diagnostics |
| [Lower postfix propagation](universe.errors.propagation.md) | Check explicit conversions · Compose application reports · Parse typed handlers | Local return, single evaluation and no implicit trace |

### [T9 · Compatibility and release](../../../plans/universe/errors/implementation.md#t9-version-and-retire)

The first row also requires [postfix propagation](universe.errors.propagation.md) when enabled and [provider qualification](universe.errors.io-provider.md) for a release with that provider. The remaining rows inherit those prerequisites.

| Ticket | Requires | G9 evidence |
|---|---|---|
| [Reject stale or malformed artifacts](universe.errors.portability.md) | Migrate clients and exports | Strict image, independent consumer and rejected stale artifacts |
| [Remove the transitional root](universe.errors.retirement.md) | Reject stale or malformed artifacts | Rebuilt image without class slots and a rehearsed rollback |
| [Certify and publish](universe.errors.release.md) | Remove the transitional root | Cost measurements, client guide and release evidence |

## Shared family checks

Start with the [inventory](../../../plans/universe/errors/inventory.md), [class ledger](../../../plans/universe/errors/migration.md#class-ledger), [existing data errors](../../../plans/universe/errors/migration.md#existing-structured-errors) and [VM producer table](../../../plans/universe/errors/migration.md#vm-disposition). The reviewed baseline counted 31 subclasses, five structured errors and 61 VM variants. Reconcile counts with the actual revision. A variant may have several producers with different outcomes.

For each G7 family, attach the following evidence to its ticket or linked execution record. If a check has no applicable path, record the producer evidence that explains why.

1. Identify each constructor, native producer, compiler-generated check, export and client by its resolved owner. List old and new payloads, selector shapes, visibility, group membership and failure channel. Preserve unavailable information as absent.
2. Exercise a real producer, a successful neighboring input and a negative control. Assert exact fields, the intended narrow and broad matches, a handler that must miss, and the returned branch or raised occurrence. Check original values and pre-operation state after a rejected mutation.
3. Compare Display, approved Debug, help, host output and the legacy kind where applicable. Verify that private values stay private. Mark a terminal failure as a host outcome and verify that no guest handler observes it.
4. Compare a cold build, an incremental edit and an independent consumer running in a fresh process with provider source denied. Test stale inputs at the time an artifact changes. A strict Universe image alone cannot establish source denial.
5. Record the compatibility edit or explicit break for every old use. Retain the immutable product if a proposed consolidation cannot reproduce an exact catch set. Keep the last matching toolchain and image pair available until the replacement passes.

## Source and acceptance guide

The [Telos overlay and Rust reference](../../../plans/universe/errors/source/README.md#source-map) supply the proposed behavior. Each ticket links those files separately from its live integration points. Rust symbols identify the relevant operation or test. For families without a dedicated Rust adapter, the reference shows the shared dispatch, boxing or control contract. The linked production primitive still needs its own implementation and tests.

The [reference check](../../../plans/universe/errors/source/verify.py) assembles whole modules against the prior hierarchy. Preserve that snapshot before migration and reconcile live edits before promoting a module. The [reference record](../../../plans/universe/errors/source/README.md#evidence-and-integration-boundaries) reports 29 Rust integration tests and five parser preview tests. The 16 new Telos tests still need guest execution on the matching runtime. The fixture links below point to the proposed guest tests. Add production tests for proxy interception, conversions, sink faults and malformed artifacts at their individual owners. Use [the first experiment](../../../plans/universe/errors/verification.md#first-experiment) and [focused commands](../../../plans/universe/errors/verification.md#focused-commands-for-implementation) to select production checks.

Start with [`aDynamicRouteMissSurvivesTheRootCatch`](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos#L211) in [experience.telos](../../../plans/universe/errors/source/universe/tests/testing/errors/experience.telos). The other tests in that file cover direct and erased error handling, cleanup, extraction, reporting, concurrency and indexing. Use fixture-local domain types before G7. The checkout example uses explicit construction and `mapErr`. Its use of `IoError` needs no platform provider. Add a separate comparison with an automatically converted failure for G8. Track the [five design examples](../../../plans/universe/errors/examples.md) through [scenarios.telos](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos).

| Scenario | Guest test | Tickets that establish the behavior |
|---|---|---|
| Binary parser and generic location | [`binaryFailureHasCoordinates`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L66) | [Recipes](../../closed/universe.errors.recipes.md) · [Generated witnesses](../../closed/universe.errors.generation.md) |
| Shared HTTP payload and conditional Display | [`aRetryHintDoesNotStartAnotherRequest`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L131) | [Generation](../../closed/universe.errors.generation.md) · [Rendering](universe.errors.rendering.md) |
| Explicit wrapping and a unique conversion | [`forwardedPaymentStopsLaterWork`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L192) | [Manual and generated causes](../../closed/universe.errors.generation.md) · [Optional conversions](universe.errors.conversions.md) |
| Deployment report and exit policy | [`deploymentClassifiesTheDomainAndKeepsTheTypedValue`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L254) | [Reports](universe.errors.reports.md) · [Console](universe.errors.console.md) |
| Secret handling and a plugin class | [`groupHandlerAcceptsDataAndClassErrors`](../../../plans/universe/errors/source/universe/tests/testing/errors/scenarios.telos#L327) | [Class composition](../../closed/universe.errors.conformance.md) · [Handlers](../../closed/universe.errors.handler-proof.md) · [Disclosure](universe.errors.disclosure.md) |

Follow the [stop conditions](../../../plans/universe/errors/implementation.md#implementation-latitude-and-stop-conditions) when evidence conflicts with an approved rule. Preserve the failing fixture and [consult the owner](../../../../agents/shared-consultation-escalation-protocol.md) before changing identity, lifetime, catch membership or a release oracle.
