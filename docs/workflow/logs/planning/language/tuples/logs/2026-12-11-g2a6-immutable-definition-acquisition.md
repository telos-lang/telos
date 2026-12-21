# G2a6 — Immutable imported definition acquisition (partial)

HEAD c444b3e76, feat/const-data, dirty shared worktree. This slice implements
the early definition-only acquisition boundary, not full external callable
execution or G2 completion.

## Changes

- session.rs: derive immutable imported static definition authority from the
  validated external session seed or canonical image, separately from the
  composed mutable definition table. Pass it into all five demand drivers.
- static_constant_demand.rs: admit only the exact imported definition whose
  owner, canonical operational program, composed-table entry and resolver
  product agree. Imported products have no checked source body; the body and
  canonical program must share the same immutable Arc. Missing authority
  blocks instead of reopening source. Preserve existing source preparation
  for local definitions. Do not insert an imported parent entry into the
  prepared overlay; traverse its canonical applications and constant reads
  through the existing mixed frontier and force constant dependencies.
- External nonnative callable requests without source now block on the exact
  CallableBody owner rather than demand an unserviceable source query.
  Dedicated portable executable fingerprint/edge authority is still required;
  no weakening of cross-package callable authorization.
- New semantic unit test checks one accepted exact shared owner and seven
  negative controls (copied composed/resolver products, missing resolver,
  wrong requested/program owner, missing canonical program and mismatched
  operational body).
- New core regression
  stable_tuple_static_key_demand_executes_source_denied_definition_chain:
  provider exports nested static definitions and a Symbol constant; assert
  nonempty canonical application inventory; remove provider source before
  consumer computed Record-key signature formation; require reduced Key,
  remove consumer source and load/run independent artifacts, expect 7 LF.
  This exercises the shared key-demand driver, not completed Tuple lookup or
  checked contribution publication.

## Evidence

- RUSTFLAGS='' RUST_MIN_STACK=16777216 cargo test -p telos-semantic --lib
  immutable_static_definition_requires_exact_operational_owner -j 2 --
  --nocapture: compiled and passed (1 test, 820 filtered), 70.45s process.
  Log /tmp/telos-g2a6-immutable-definition-unit.uBnkvn.
- Fresh semantic lib-test binary telos_semantic-e71e97d55eec2a77: 5 distinct
  tests passed, zero failed, 25.04s test time. Includes the new test (do not
  sum the earlier 1), dependency-only constant import/export and relocated
  leaf authority regressions, and V57 application round-trip/mutation test.
- Core targeted command for new source-denied definition chain exited 101
  before execution, 123.25s. Log /tmp/telos-g2a6-imported-definition.rcUZTz.
  Six compiler errors in other concurrently modified surfaces: AttrKind
  UserMember missing in compiler/attributes.rs:2324; LabeledTuple arms
  missing in typing/descriptor_plan.rs:674, environment.rs:2570,
  membership.rs:778/2024 and relation.rs:1895. Preserved these changes.
  Test source syntax, provider publication, early acquisition and final VM
  execution therefore remain unverified. No stale binary/freshness bypass.
- git diff --check scoped to changed production/test files passed.
  No new full semantic integration run, workspace/release qualification,
  Universe replacement, staging, commit or push. All initiated test commands
  completed.

## Remaining

Rerun the new core regression after the concurrent AST/static-value carrier
interfaces compile. Check provider/consumer artifact closure and exact
dependency replay; the helper unit test does not certify those boundaries.
External callable programs require separately authenticated executable
fingerprint authority and exact transitive edges, not source CallableBody
replay or a synthetic current product. General scheduling, kinded/assumed/
family execution, full G2a7 contribution portability, G2b kinded bridge and
G2 acceptance remain open. Preserve earlier passing scoped evidence.
