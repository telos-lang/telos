---
id: LANG010.C1.P1
kind: implementation-plan
title: Universe zero-diagnostic authority
status: BLOCKED
completion: PARTIAL
verification: BASELINE_BLOCKED
branch: codex/proof-refinement-measure-integration
baseline_commit: 0f2d2f7b8e204e1e103ca2d01dae550d11d95cc8
---

# P1 — Universe zero-diagnostic authority

## 1. Objective

Establish a precise, reproducible Universe correctness baseline for the
`codex/proof-refinement-measure-integration` branch without turning Universe
bootstrap into the inner-loop bottleneck for the broader P0–P5 Measure
integration program.

P1 must prove two independent properties:

1. **Source semantic authority:** the current Universe source graph parses,
   resolves, and semantically analyzes with **zero error-severity diagnostics**
   under the current branch compiler.
2. **Committed artifact authority:** the repository's configured
   `artifacts/universe.telosc` is explicitly checked for freshness and
   compatibility through the existing artifact-currentness gate.

The two properties must remain separate. A successful package analysis against
the committed artifact does not prove that current Universe source is clean.
Conversely, a clean source analysis does not prove that the committed artifact
matches the source or is compatible with all artifact-loading contracts.

P1 is complete only when both authorities are known and recorded.

---

## 2. Position in the bounded P0–P5 program

P1 is an infrastructure certification phase, not the main compiler-debugging
loop.

It may proceed in parallel with P0/P2 implementation, but the normal P0/P2/P3
inner loop must continue to use the configured committed Universe artifact.
Repeated source bootstrap is explicitly excluded from those phases.

Dependency model:

```text
P0 — static iteration correctness ───────┐
                                        │
P2 — open static applications ──────────┼──> P3 prototype/P10
                                        │
P1 — Universe authority ────────────────┘
                                              │
                                              v
                                       P4 production Measure
```

P1 must be green before final P4 production acceptance is claimed.

---

## 3. Baseline repository facts

Target branch:

```text
codex/proof-refinement-measure-integration
```

Baseline commit:

```text
0f2d2f7b8e204e1e103ca2d01dae550d11d95cc8
```

Current repository Cargo configuration includes:

```toml
[build]
rustc-wrapper = "sccache"
jobs = 6

[env]
RUST_MIN_STACK = "33554432"
TELOS_UNIVERSE_ARTIFACT = { value = "artifacts/universe.telosc", relative = true }
TELOS_UNIVERSE_STATE = { value = "packages/universe/.telos", relative = true }
TELOS_UNIVERSE_SOURCE = "live"
ARCHON_TOOLCHAIN = { value = ".", relative = true }
```

The C2 plan pins the existing Universe artifact and forbids refreshing or
replacing it during C2.

Pinned artifact SHA-256 recorded by the active plan:

```text
0b5600383dba69963f2756d2387d23e196657b33fe658cb6b6699ecfcc34150c
```

The branch already contains relevant Universe and artifact tests, including:

```text
telos-core/tests/core/modules/universe.rs
telos-core/tests/core/modules/universe_artifact_store.rs
```

The existing artifact-currentness test is:

```text
committed_universe_artifact_is_current
```

That test performs a stronger and more expensive source-to-artifact comparison
than is appropriate for the normal P1 development loop.

---

## 4. Scope

P1 owns only the following:

### 4.1 Universe source semantic cleanliness

- Parse the maintained Universe source graph.
- Resolve all required imports and canonical Universe names.
- Run semantic analysis with the current branch compiler.
- Collect all error-severity diagnostics.
- Require the error set to be empty.
- Ensure the intended source graph is actually loaded rather than passing by
  silently omitting modules.

### 4.2 Focused Universe graph correctness

Where the zero-diagnostic gate exposes a graph/discovery defect, P1 may repair:

- Universe import discovery;
- transitive source closure;
- seeded support-module discovery;
- maintained syntax migration;
- name-resolution authority;
- source graph root/support classification;
- Universe declarations directly blocking semantic closure.

### 4.3 Artifact currentness status

- Run the existing committed-artifact currentness test at the P1 exit gate.
- Record whether the committed artifact exactly matches the current source and
  artifact producer.
- Do not silently rebuild or overwrite the committed artifact.

### 4.4 Artifact load sanity

- Verify that the configured committed artifact remains loadable under the
  current compiler.
- Preserve strict mode for package checks so a stale artifact cannot be
  regenerated opportunistically.

### 4.5 Primary constructor migration (amendment P1.A1)

Complete the in-progress primary-constructor migration across the maintained
Universe and its runtime-backed native factories. This includes changing
native selector bindings and their focused dependent fixtures from `new(...)`
to `call(...)` where the factory is a primary construction path. Keep named
initializers and explicitly ordinary methods named `new` unchanged. Do not add
selector aliases or change `Class.allocate()` visibility.

---

## 5. Explicit non-goals

P1 must **not** become a general Universe modernization project.

Out of scope:

- refreshing `artifacts/universe.telosc`;
- changing the artifact version solely to satisfy P1;
- broad standard-library redesign;
- collection API redesign;
- unrelated syntax modernization;
- Measure-specific semantic fixes;
- P0 static-iteration fixes;
- P2 open static-application redesign;
- VM performance work;
- workspace-wide test cleanup;
- static-evaluation budget increases;
- broad artifact packaging refactors unless a focused P1 failure proves them
  necessary.
- unrelated VM or primitive changes; the narrowly required native
  `new(...)`-to-`call(...)` selector migration is covered by amendment P1.A1.

If the committed artifact is stale after source semantics are proven correct,
P1 records that fact and escalates an artifact-refresh follow-up. It does not
rewrite the artifact as part of this plan.

---

## 6. Guardrails

The implementer must preserve all of the following:

1. Do not modify or replace `artifacts/universe.telosc`.
2. Do not clean the Cargo target directory.
3. Do not disable or bypass the configured Universe artifact for ordinary
   P0/P2/P3 development.
4. Do not make semantic analysis ignore Universe diagnostics.
5. Do not suppress unresolved-name diagnostics to obtain a green count.
6. Do not remove Universe modules from discovery to reduce diagnostics.
7. Do not broaden source bootstrap into every package test.
8. Do not use stale binary results after changing Rust compiler code.
9. Do not run workspace-wide Cargo verification as part of P1.
10. Preserve unrelated branch work.

Artifact freshness and source semantic correctness are separate claims and must
be reported separately.

---

# 7. Verification policy

## 7.1 Local execution environment

Use a consistent Cargo fingerprint and bounded concurrency:

```bash
export RUSTFLAGS=''
export RUST_TEST_THREADS=2
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
```

Every local Cargo command in this plan should use:

```bash
-j 2
```

unless the command does not accept Cargo job controls.

Heavy tests that build a full Universe artifact or spawn multiple package
builds should use:

```bash
--test-threads=1
```

Do not alternate between different `RUSTFLAGS` settings. Do not run
`cargo clean`.

## 7.2 Cargo policy

Prefer direct focused tests over a preceding `cargo check`.

If a focused test exists, run:

```bash
cargo test ...
```

directly. This already compiles the owning crate and test target.

Use `cargo check` only when a compiler edit has caused structural compilation
failure before the focused behavioral test can run.

Never use as a normal P1 command:

```bash
cargo check --workspace
cargo test --workspace
cargo test --all
```

## 7.3 Verification tiers

### V1 — cheap semantic discriminator

One dedicated Universe zero-error semantic test.

Run repeatedly while fixing Universe source/discovery issues.

### V2 — focused graph regression

Run only the specific existing Universe graph test corresponding to the
identified root cause.

Examples include:

```text
standalone_universe_transitive_import_closure
standalone_universe_seeded_bytes_import_closure
standalone_universe_time_package_import_closure
```

Do not run the complete `modules_universe` group for every edit.

### V3 — artifact/currentness gate

Run only at P1 milestone/exit:

```text
committed_universe_artifact_is_current
```

This is intentionally expensive and should not be part of the inner loop.

---

# 8. Task P1.T1 — establish a dedicated zero-diagnostic semantic gate

## Objective

Create or identify one focused test whose sole claim is:

> Current maintained Universe source semantically analyzes with zero
> error-severity diagnostics.

The test must be materially cheaper than rebuilding a complete `.telosc`
artifact.

## Requirements

The test must:

1. construct the canonical/current Universe source graph using the production
   source-loading path;
2. analyze all required maintained Universe modules;
3. fail if source graph construction itself fails;
4. collect semantic diagnostics from every loaded Universe module;
5. filter to error severity;
6. assert the error list is empty;
7. print enough module/range/code/message information on failure to identify
   the first root diagnostics;
8. assert the source graph contains expected representative modules so the
   test cannot pass by accidentally loading only a partial graph.

Representative graph assertions should include at least:

```text
root/prelude authority
collections support
time/calendar support
callable/object support
```

Use canonical module identities rather than filesystem string matching where
the compiler already exposes those identities.

## Preferred test location

Prefer:

```text
telos-core/tests/core/modules/universe.rs
```

Suggested test name:

```rust
universe_source_analyzes_without_error_diagnostics
```

## Anti-patterns

The test must not:

- build a full Universe `.telosc`;
- instantiate a VM;
- load the committed artifact instead of source;
- ignore errors from "support" modules;
- exclude unresolved-name errors;
- compare only diagnostic counts from a historical baseline.

## Gate G1

Run only:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  universe_source_analyzes_without_error_diagnostics \
  -j 2 \
  -- --test-threads=1 --nocapture
```

Expected result:

```text
1 passed
0 failed
0 Universe error diagnostics
```

---

# 9. Task P1.T2 — classify diagnostics by root cause

If G1 fails, do not immediately patch each diagnostic independently.

Create a diagnostic census grouped by:

```text
diagnostic code
primary module
canonical unresolved/resolved symbol
import/discovery ancestry
```

The implementer should identify the earliest causal defect and determine which
diagnostics are cascades.

Likely classes include:

### Class A — source discovery failure

Symptoms:

- unresolved names that are valid in another Universe module;
- entire module export surfaces absent;
- support modules not seeded/discovered.

Repair at the module discovery/import-closure layer.

### Class B — syntax migration failure

Symptoms:

- parser errors;
- retired declaration syntax;
- class-side declaration shape mismatch;
- initializer/callable declaration no longer accepted.

Repair maintained Universe source or parser semantics only if the maintained
source matches the accepted language specification.

### Class C — declaration publication/resolution failure

Symptoms:

- declaration exists in loaded source but is not visible through the expected
  import/export surface;
- prelude or package-root publication differs between source and artifact
  paths.

Repair semantic publication or resolver authority.

### Class D — true Universe type error

Symptoms:

- module graph and name resolution are correct;
- diagnostic is a real type, conformance, initialization, or callable error in
  maintained Universe source.

Repair the source or semantic implementation according to the current
language specification.

### Class E — compiler regression outside Universe

Symptoms:

- a minimal equivalent non-Universe fixture reproduces the error;
- Universe only exposes a general semantic defect.

Move the implementation fix to the owning compiler layer, add the minimal
regression there, then return to G1.

Do not build a large Universe-specific workaround for a general compiler bug.

---

# 10. Task P1.T3 — repair source graph closure only as required

If the root cause is source discovery, preserve the architecture established in
the branch:

- the entry project remains the root;
- Universe support modules may participate in source analysis without becoming
  executable project roots;
- transitive imports must be discovered;
- seeded modules must not block discovery of their imported support modules;
- canonical module identity must remain stable.

The repair must not rely on a hard-coded list of only the modules currently
needed by Measure.

## Focused graph gates

Use the narrowest relevant existing test.

Examples:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  standalone_universe_transitive_import_closure \
  -j 2 \
  -- --test-threads=1
```

or:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  standalone_universe_seeded_bytes_import_closure \
  -j 2 \
  -- --test-threads=1
```

After the focused graph test passes, rerun G1.

Do not run all 25 tests in `modules_universe` unless the repair changes the
general Universe graph architecture rather than one bounded discovery path.

---

# 11. Task P1.T4 — certify maintained syntax and declaration surface only if needed

If G1 exposes syntax/declaration failures, audit the failing maintained source
only.

Required checks:

- no maintained positive uses of retired `@class`, `@constructor`, or
  `@construct` forms;
- `Self.` class-side declarations resolve through the current parser/semantic
  pipeline;
- expression-bodied members have the current expected declaration contract;
- constructor/initializer declarations preserve their current generic and
  ownership semantics;
- migrated source does not silently change runtime dispatch side.

Reuse existing parser/semantic tests when available.

Do not introduce a new broad syntax migration inside P1.

---

# 12. Task P1.T5 — zero-error source acceptance

Once root causes are repaired, G1 must pass from a fresh test process.

Run:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  universe_source_analyzes_without_error_diagnostics \
  -j 2 \
  -- --test-threads=1 --nocapture
```

Then rerun the one or two focused graph/syntax regressions that actually own
the fixes.

Do not run the complete core suite.

## Gate G2

Required evidence:

```text
Universe source graph constructed successfully
representative expected modules present
error-severity diagnostics = 0
focused owner regressions = pass
```

---

# 13. Task P1.T6 — verify configured artifact loading remains strict

Normal package work uses the configured committed artifact:

```text
artifacts/universe.telosc
```

P1 must verify that strict mode remains active and package checks do not
silently regenerate it.

Use:

```bash
export TELOS_UNIVERSE_ARTIFACT_STRICT=1
```

A package or test that encounters a stale artifact under strict mode must fail
rather than rewrite the repository artifact.

No artifact-producing command may target the committed artifact path during
this plan.

If a temporary artifact is needed for debugging, write it under a temporary
directory and never copy it into `artifacts/universe.telosc`.

---

# 14. Task P1.T7 — run the committed artifact currentness gate once

After source semantic authority is green, run the existing expensive
currentness test:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  committed_universe_artifact_is_current \
  -j 2 \
  -- --test-threads=1 --nocapture
```

This gate rebuilds Universe from source and compares the resulting authority
with the committed artifact/current source digest contract.

## Possible outcomes

### Outcome A — pass

Record:

```text
source semantics: clean
committed artifact: current
artifact/source authority: aligned
```

P1 can proceed to completion.

### Outcome B — source clean, artifact stale

Record:

```text
source semantics: clean
committed artifact: stale
```

Do **not** refresh the artifact inside P1.

Create/escalate a separate artifact-refresh work item after C2, or according to
the repository's explicit artifact update process.

P1's source-authority objective is still satisfied, but final program
acceptance must explicitly account for the stale artifact before claiming full
release readiness.

### Outcome C — currentness test fails for a compiler/artifact semantic defect

If the failure is not merely byte/source-digest staleness but an actual
serialization/import incompatibility, P1 may repair the owning artifact code
only if the defect prevents establishing artifact authority.

Such a repair requires:

- focused artifact regression;
- no version/schema widening without review;
- no committed artifact replacement;
- rerun of G1 and the currentness gate.

---

# 15. Task P1.T8 — optional artifact load sanity check

If the currentness gate passes but recent P0/P2 work changed artifact-loading
code, run one focused load/use sanity test.

Prefer an existing narrow test that loads the configured Universe artifact or a
canonical temporary Universe image.

Do not run the complete package-acceptance suite during P1.

The P4 source-denied Measure artifact tests are the final downstream proof that
Universe artifact authority composes correctly with Measure.

---

# 16. Failure triage protocol

When any P1 gate fails, classify it before changing code.

| Failure | Owner | Next action |
|---|---|---|
| Parse failure in maintained Universe source | AST/source syntax | focused parser regression |
| Missing imported Universe module | module discovery | focused import-closure test |
| Symbol absent despite module loaded | export/resolver | declaration publication test |
| Real type/conformance error | semantic checker or source | minimal reproducer + owner test |
| Artifact stale only | artifact lifecycle | record/defer refresh |
| Artifact cannot load | artifact import/schema | focused artifact test |
| Package succeeds only when source fallback exists | not P1 alone | defer to P2/P4 source-denied gate |

Do not treat "many diagnostics disappeared" as sufficient. G1 requires exactly
zero error diagnostics.

---

# 17. Testing efficiency rules

## 17.1 Inner loop

For each implementation patch:

```text
one owning focused test
    ↓
G1 zero-diagnostic Universe semantic test
```

Nothing broader.

## 17.2 Milestone loop

After a root-cause family is fully repaired:

```text
focused owner regression(s)
G1
```

## 17.3 Exit loop

Once only:

```text
G1
focused owner regressions
committed_universe_artifact_is_current
optional narrow artifact-load sanity test
```

## 17.4 Prohibited repeated work

Do not repeatedly run:

```text
modules_universe
modules_measure_probes
package_acceptance
workspace tests
source-denied Measure artifact tests
```

during P1 implementation.

Those belong to broader milestone/final gates.

---

# 18. Cargo cache policy

P1 must preserve the existing local incremental build lane.

Requirements:

- same integration worktree;
- same `target/`;
- no `cargo clean`;
- `RUSTFLAGS=''` consistently;
- local `sccache` remains enabled;
- `-j 2`;
- `RUST_TEST_THREADS=2` globally;
- heavy individual tests use `--test-threads=1`.

Do not rebuild Archon for P1 unless a P1 fix changes code used by the Archon
binary and a downstream sanity check specifically requires it.

P1's primary authority is the compiler test harness, not repeated Archon
rebuilds.

---

# 19. Required implementation artifacts

P1 should produce only the minimum durable changes required by the discovered
defects.

Expected possible changes:

```text
telos-core/tests/core/modules/universe.rs
telos-core/src/modules/...             # only if source graph/discovery defect
telos-semantic/src/...                 # only if a general semantic defect
packages/universe/src/...              # only for real maintained-source error
```

The plan does not require all of these areas to change.

No change is required if the new zero-diagnostic test passes immediately.

---

# 20. Acceptance criteria

P1 is complete only when all mandatory conditions below are satisfied.

## Source authority

- [ ] Dedicated zero-diagnostic Universe semantic test exists.
- [ ] It uses maintained Universe source, not the committed artifact.
- [ ] It asserts representative source graph coverage.
- [ ] It reports all error-severity diagnostics on failure.
- [ ] It passes with zero errors.
- [ ] Any compiler/source fixes have focused owner regressions.

## Verification efficiency

- [ ] No workspace-wide Cargo gate was required for P1 completion.
- [ ] Normal verification used `-j 2`.
- [ ] Heavy tests used `--test-threads=1`.
- [ ] Cargo target/sccache state was preserved.
- [ ] No repeated full Universe artifact build was used as the implementation
      inner loop.

## Artifact authority

- [ ] `TELOS_UNIVERSE_ARTIFACT_STRICT=1` was used for artifact-backed checks.
- [ ] The committed artifact was not modified.
- [ ] `committed_universe_artifact_is_current` was run once at the exit gate.
- [ ] Its result is recorded explicitly as current or stale.
- [ ] Any stale-artifact refresh is deferred to a separately authorized task.

## Integration boundary

- [ ] P1 introduced no Measure-specific workaround.
- [ ] P1 did not widen static-evaluation budgets.
- [ ] P1 did not weaken name-resolution or diagnostic authority.
- [ ] P1 did not change conformance ownership.
- [ ] P1 did not silently exclude Universe modules from analysis.

---

# 21. Completion evidence

The P1 completion record must include the exact commands and results for:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  universe_source_analyzes_without_error_diagnostics \
  -j 2 \
  -- --test-threads=1 --nocapture
```

Any focused regression commands used to repair the discovered defect.

And:

```bash
RUSTFLAGS='' cargo test \
  -p telos-core \
  --test core \
  committed_universe_artifact_is_current \
  -j 2 \
  -- --test-threads=1 --nocapture
```

Record:

```text
branch
commit SHA
Universe source error diagnostic count
artifact currentness result
artifact SHA-256 before/after
changed files
focused tests executed
```

The before/after artifact hash must be identical because P1 forbids replacing
the committed artifact.

---

# 22. Completion records

At P1 completion, create/update the program-level records with:

```text
P1 status: COMPLETE
completion: IMPLEMENTED
verification: FOCUSED_TESTED
```

provided both source semantic authority and artifact status have been
explicitly established.

If source semantics are clean but the committed artifact is stale, record the
split result rather than collapsing it into a false "complete artifact"
claim:

```text
source authority: PASS
artifact loadability: PASS/known
artifact currentness: STALE
artifact refresh: DEFERRED
```

The broader P0–P5 program must not claim final release readiness until that
deferred artifact lifecycle item is resolved.

---

# 23. Escalation boundaries

Stop and request architectural review if satisfying P1 would require any of:

- changing the meaning of canonical Universe module identity;
- changing source-vs-artifact authority precedence;
- artifact schema/version changes;
- weakening unresolved-name diagnostics;
- changing conformance ownership;
- changing semantic dependency identity;
- allowing source fallback when strict artifact mode says it is forbidden;
- rewriting the committed artifact as a side effect of a test.

Ordinary source-discovery, maintained syntax, or focused semantic fixes within
existing contracts do not require escalation.

---

# 24. Final execution sequence

The preferred implementation sequence is:

```text
1. Add the cheap zero-diagnostic source semantic test.
2. Run it immediately.
3. If green, skip directly to step 7.
4. If red, classify root diagnostics by causal family.
5. Repair the owning source/discovery/semantic defect.
6. Run only the owning focused regression + zero-diagnostic gate.
7. Confirm strict artifact-backed mode remains configured.
8. Run committed_universe_artifact_is_current once.
9. Record source authority and artifact currentness separately.
10. Update completion records; do not refresh the committed artifact.
```

This is intentionally narrow. The goal is not to repeatedly prove all of
Universe during Measure development. The goal is to establish a trustworthy
Universe baseline once, cheaply recheck source semantics when necessary, and
reserve the expensive source-to-artifact proof for the P1 exit boundary.
