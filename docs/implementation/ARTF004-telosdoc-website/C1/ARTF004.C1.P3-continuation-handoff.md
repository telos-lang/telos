# Continuation handoff: Telosdoc Universe and package stabilization

Updated 2026-10-26 on `main`. This note is for the next implementation agent.

## Goal

Continue the audit recorded in
[`ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md`](ARTF004.C1.P3-telosdoc-2.0-audit-handoff.md)
and the progress ledger in
[`ARTF004.C1.P3-audit-execution-log.md`](ARTF004.C1.P3-audit-execution-log.md).
Finish the Telosdoc 2.0 requirements, generate and verify a Telosdoc site for
the `universe` package itself, and make sure Archon accepts `universe` as an
ordinary package name. Archon must not report that `universe` is a reserved
package name.

## Workspace state

There are uncommitted implementation changes in the working tree. Preserve and
review them; do not reset or overwrite them. Key current changes:

- Semantic API projection filters members by visibility under public
  retention and generates callable anchors from complete selectors.
- Canonical Universe artifacts now project public presentation data and carry
  it through full artifact lowering; the reader accepts presentation
  capabilities.
- Package publishing now returns and reuses the final-identity compiled
  program for executable capture, intended to align runtime recipes with
  metadata. A slotmap runtime regression exercises imported generic assertion
  identity.
- `nanoid` private storage components were renamed to avoid generated getter
  conflicts.
- `telogue` constructor calls were changed to positional form for mutable
  fields. Its focused check was still running when this note was written; see
  the process note below.

The committed `artifacts/universe.telosc` is still stale and lacks
`PRESENTATION`. A prior attempt to regenerate it was interrupted under memory
pressure. The React renderer dependency install was blocked by the configured
minimum release-age policy; do not bypass that policy. Prefer the available
Rust site renderer once a fresh artifact exists.

## Immediate continuation

1. Check whether the active `target/debug/archon check --toolchain .
   --manifest-path packages/telogue/Archon.toml` has completed. It was PID
   `23137` at handoff time. Record its actual result in the execution log and
   capture diagnostics with stderr redirected if it failed.
2. Rebuild Archon after the package-artifact changes, if not already built:
   `cargo build -p archon --bin archon`.
3. Run the targeted slotmap runtime target after the rebuild:
   `target/debug/archon test --toolchain . --manifest-path packages/slotmap/Archon.toml --test runtime`.
   Resolve any remaining canonical callable identity mismatch before moving
   on.
4. Check and run the targeted runtime tests for `nanoid`, `uuid`, `parse`,
   `snowflake`, `telogue`/`prolog`, and `toml`, one package at a time. The
   latest recorded check results are in the execution log; `numerics` remains
   unchecked. Keep each test command focused and small, and update the ledger
   with pass/fail/fixed/deferred outcomes.
5. Investigate the `universe` package-name behavior directly. The current log
   says the reserved-name authority fix is present and ordinary `universe`
   packages remain rejected; that conflicts with the task requirement. Fix
   Archon so an ordinary package named `universe` is accepted while the
   canonical compiler Universe remains internally identifiable. Add or update
   only a focused test for that behavior, then run it.
6. Rebuild `artifacts/universe.telosc` with incremental artifacts and verify
   the presentation section exists. Then use the compiler/site command in the
   audit to build the Universe-owned site and verify the output locally. Avoid
   concurrent heavyweight builds because previous attempts hit the 8.59 GB
   cgroup memory ceiling.
7. Finish the remaining audit requirements and update the execution log and
   checkpoint with concrete verification results.

## Verification known at handoff

- PASS: `cargo check -p phalcom-core` before the latest package-image
  simplification; rerun after final edits.
- PASS: focused semantic documentation tests (9 tests).
- PASS: `archon check` for `nanoid`, `uuid`, `parse`, `snowflake`, and `toml`.
- PENDING: Archon rebuild and slotmap runtime regression after final compiled
  program reuse change.
- PENDING: `telogue` focused check after positional constructor changes; PID
  `23137` was still active at note creation.
- PENDING: runtime targets for all requested packages; `numerics` check/build.
- INTERRUPTED: Universe artifact build and canonical bootstrap test under
  memory pressure; no fresh artifact/site has been verified.
- BLOCKED: React renderer install due release-age policy; Rust renderer remains
  the available path to verify.

## Constraints from the user

Run only targeted checks/tests, never full suites. Reuse incremental Rust and
Telos artifacts. Keep a lifecycle ledger, work incrementally, and do not spawn
implementer subagents. One advisory consultation is allowed if architectural
reasoning is needed.
