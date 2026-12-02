# First-wave production promotion and validation runbook

**Status:** implementation-ready execution plan; no production source has been modified.

This runbook converts the reviewed Wave A–E shadows into production changes
without collapsing documentation migration, semantic repairs, generated files,
and artifact regeneration into one unreviewable patch.

Primary inputs:

- `../work/shadow-universe/MANIFEST.md`;
- `wave-a-prerequisites.md`;
- `wave-b-prerequisites.md`;
- `wave-c-prerequisites.md`;
- `lifecycle-metadata.md`;
- per-wave shadow files and normalized patches.

---

# 1. Promotion invariants

## P1 — promote one wave at a time

Order:

```text
A -> B -> C -> D -> E
```

Do not apply `all-waves.patch` directly.

It is a review artifact, not the preferred production mechanism.

Each wave must reach its own semantic/mechanical gate before the next wave
changes production source.

## P2 — refresh shadows before applying

Immediately before each wave:

1. re-read current production targets;
2. compare them with the staged shadow;
3. preserve intervening production changes;
4. regenerate the per-wave diff from current source;
5. re-run the non-comment audit.

Never assume the currently stored patch still applies cleanly after unrelated
agents have modified the worktree.

## P3 — documentation must not hide semantic repairs

For Waves A–C, prerequisite semantic/signature changes are implemented and
tested **before** public comments that depend on them are promoted.

For Waves D–E, the patch must remain documentation-only.

## P4 — lifecycle metadata is orthogonal

First-wave comments do not require `@since` or `@deprecated` to promote.

Do not block A–E on lifecycle metadata implementation because the staged docs
intentionally contain no fabricated release provenance.

Lifecycle metadata may land independently before or after the first-wave docs.

## P5 — generated files are generated, never hand-edited

When native signatures change:

```bash
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root .
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root . --check
```

Review the scoped generated diff.

Do not manually patch `telos-native-surface/src/generated.rs`.

---

# 2. Baseline capture

Before the first production edit, record:

```bash
git status --short
git diff --check
```

Do not clean, reset, or stage unrelated user/agent changes.

Record the pre-existing dirty paths separately from task-owned paths.

## Baseline focused gates

Run lightweight gates that establish the local branch is usable before blaming
new changes:

```bash
RUSTFLAGS='' cargo check -p telos-ast -p telos-semantic -p telos-core
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root . --check
```

For Telosdoc tooling baseline:

```bash
RUSTFLAGS='' cargo test -p telos-doc
RUSTFLAGS='' cargo test -p telos-semantic --test semantic documentation
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test presentation_test
```

If a baseline fails, record the exact failure and discriminate it before
claiming a regression.

Do not weaken the target assertions to accommodate unrelated failures.

---

# 3. Wave A execution gate

## A0 — implement prerequisites first

Follow `wave-a-prerequisites.md` in three slices:

```text
A1 canonical Any ownership
A2 identityHash split
A3 Behavior.superclass typing
```

Do not copy Wave A Telosdoc into production until all three slices typecheck.

## A1 focused semantic tests

Required new/focused evidence:

- canonical root Any declaration owns `TypeData::Any`;
- value-position Any is a class object;
- type-position Any is the top proper type;
- cold and incremental declaration shells agree;
- artifact round-trip preserves top type vs Any class object.

Run the directly affected semantic suite/filter plus the established class-tower
foundation lane:

```bash
RUSTFLAGS='' cargo test -p telos-semantic --test semantic foundations::canonical_universe_source_hierarchy
RUSTFLAGS='' cargo test -p telos-semantic universe
```

Use exact new test names once implemented rather than relying only on broad
filters.

## A2 hash tests

Run focused object/data/reflection hash tests proving:

- `identityHash` stability for aliases;
- ordinary Object does not acquire Hash evidence;
- Data/ADT structural hashing is unchanged;
- TypeDescriptor structural hash is unchanged.

Then:

```bash
RUSTFLAGS='' cargo test -p telos-core --lib object_hash
RUSTFLAGS='' cargo test -p telos-core --lib structural_hash
```

Filters are illustrative if test names move; the implementation must record the
actual selected tests and selected count.

## A3 superclass tests

Run:

```text
Dog.superclass == Animal
Dog.class.superclass == Animal.class
Any.class.superclass == Class
```

through both semantic/source typing and runtime reflection.

## A4 native surface gate

Because A2/A3 alter native signatures/names:

```bash
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root .
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root . --check
```

## A5 canonical Universe source check

Build/reuse the repository binaries and run the canonical package check:

```bash
target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml
```

Expected: Universe checks with no semantic errors.

## A6 scratch Universe artifact

Do not overwrite the committed artifact during intermediate validation.

Use a scratch path:

```bash
RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe build \
  --state packages/universe/.telos \
  --output /tmp/telosdoc-wave-a-universe.telosc \
  --fresh

target/debug/telos verify /tmp/telosdoc-wave-a-universe.telosc
```

Only synchronize `artifacts/universe.telosc` at a deliberate artifact-sync gate.

## A7 promote docs

Refresh the Wave A shadow against the now-correct production source, then move
the reviewed comments into production.

Regenerate the Wave A patch and verify that its remaining non-comment changes
are already-accounted-for production changes, not newly introduced doc edits.

---

# 4. Wave B execution gate

## B0 — prerequisite

Implement the typed Bool branch signatures from `wave-b-prerequisites.md`.

Do not mix the broad Hash-conformance cleanup into this wave unless that work
has an independently reviewed plan and is ready.

## B1 native/source signature gate

After source/native metadata changes:

```bash
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root .
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root . --check
```

## B2 sacred/ordinary parity

Required paired fixtures:

```text
literal block ifTrue
variable-held callable ifTrue
literal paired branches
variable-held paired callables
heterogeneous paired result types
```

Each literal/ordinary pair must infer the same public result type.

Runtime tests must prove the same selected-callback behavior and Some-lift.

## B3 Universe source check

```bash
target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml
```

## B4 promote docs

Refresh Wave B shadow and regenerate its patch.

Expected non-comment diff after prerequisites are in production:

```text
0 newly introduced semantic lines from the documentation transfer
```

The earlier shadow's Bool signature diff should disappear because production
already contains it.

---

# 5. Wave C execution gate

Wave C is split into four prerequisite slices:

```text
C1 intrinsic trait syntax/authority
C2 Family Option reflection
C3 interception precision
C4 SelectorPattern canonical surface
```

Run each focused suite before combining them.

## C1 parser/semantic intrinsic-trait gate

At minimum:

```bash
RUSTFLAGS='' cargo test -p telos-ast intrinsic_trait
RUSTFLAGS='' cargo test -p telos-semantic intrinsic_trait
```

Required assertions:

- `intrinsic trait` parses;
- native/foreign trait does not;
- authored conformance to intrinsic trait is rejected;
- compiler-derived CallSite/ArmOf/etc evidence still satisfies bounds;
- incremental structural fingerprints observe the modifier.

## C2 Family gate

Run source/native/runtime tests for:

```text
exact family: selector Some / pattern None
pattern family: selector None / pattern Some
isExact agrees
```

Then regenerate/check native surface.

## C3 typed interception gate

Required semantic/artifact assertions:

- `Invocation.selector : Site::Sel`;
- `Invocation.message : Message<Site::Sel,...>`;
- Transformation preserves the same precision;
- `MappedArmOf.Source` is only `ArmOf<S>`;
- no source Intercepted proof can be fabricated through mapped provenance.

Run focused semantic tests and presentation/artifact round-trip tests.

## C4 SelectorPattern gate

Test:

- parse canonical pattern text;
- exact selector input rejection/coercion policy;
- `exactly`;
- setter-family helper;
- subscript-setter-family helper;
- everything helper;
- helper-created == parsed canonical pattern;
- metadata/static-value round trip;
- `Selector.parse` guidance names a real public API.

## C5 native surface

```bash
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root .
RUSTFLAGS='' cargo run -p telos-native-surface-gen -- --root . --check
```

## C6 Universe and artifact gates

```bash
target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml

RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe build \
  --state packages/universe/.telos \
  --output /tmp/telosdoc-wave-c-universe.telosc \
  --fresh

target/debug/telos verify /tmp/telosdoc-wave-c-universe.telosc
```

## C7 promote docs

Refresh the Wave C shadow only after C1–C4 are green.

The regenerated documentation-transfer diff must not reintroduce the old
Family/CallSite/provenance signatures.

---

# 6. Wave D execution gate

Wave D is documentation-only.

That is a hard invariant.

## D1 pre-apply diff audit

Generate the candidate diff and filter added/removed lines that are not:

- `///`;
- `//!`;
- comment-only formatting.

Expected:

```text
non-comment source changes = 0
```

If any executable/signature line changes, stop and classify it separately.

## D2 semantic spot checks

No tests are required solely because prose changed, but every public semantic
claim must still match current source/runtime.

Reconfirm:

- Record logical keys remain canonicalized separately from presentation order;
- mutable keyed iterators still fail-fast with `#concurrentMutation`;
- no new List mutation-visibility promise entered the docs.

## D3 Universe check

Because declaration references in Telosdoc can still fail semantic docs:

```bash
target/debug/archon check --toolchain . --manifest-path packages/universe/Archon.toml
```

Then run Telosdoc/documentation gates in section 8.

---

# 7. Wave E execution gate

Wave E is also documentation-only.

## E1 diff audit

Expected:

```text
non-comment source changes = 0
```

## E2 semantic claim checks

Verify current tests/source still support:

- Future settle-once behavior;
- `await` re-raises rejection;
- aggregate/race behavior documented;
- cooperative single-threaded/non-preemptive Fiber model;
- `CannotYieldAcrossNativeFrame`;
- Fiber `try` returns uncaught Error through the erased result channel.

Do not settle Future producer/subscription ownership policy during doc transfer.

## E3 focused concurrency gate

Use existing Future semantic lane where applicable:

```bash
RUSTFLAGS='' cargo test -p telos-semantic --test semantic universe_future
```

Run focused Fiber/core tests selected by the actual modified claims if needed.

---

# 8. Cross-wave Telosdoc validation

After each promoted wave, not only after all five:

## Parser

```bash
RUSTFLAGS='' cargo test -p telos-doc
```

## Semantic documentation

```bash
RUSTFLAGS='' cargo test -p telos-semantic --test semantic documentation
```

## Portable presentation

```bash
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test presentation_test
```

## Doc site

```bash
RUSTFLAGS='' cargo test -p telos-doc-site
```

Where practical also run:

```bash
RUSTFLAGS='' cargo clippy \
  -p telos-compiler-artifact \
  -p telos-semantic \
  -p telos-doc-site \
  -p telos-doc \
  --all-targets

RUSTDOCFLAGS='-D warnings' cargo doc -p telos-doc-site --no-deps
```

Do not claim a gate passed unless it actually ran to completion.

---

# 9. Real Universe documentation artifact gate

After a coherent promoted wave, build a fresh scratch artifact:

```bash
RUSTFLAGS='' cargo run -p telos-cli --bin telos -- universe build \
  --state packages/universe/.telos \
  --output /tmp/telosdoc-universe.telosc \
  --fresh

target/debug/telos verify /tmp/telosdoc-universe.telosc
```

Generate a documentation bundle:

```bash
RUSTFLAGS='' cargo run -p telos-cli --bin telos -- doc artifact \
  /tmp/telosdoc-universe.telosc \
  --format bundle \
  --output /tmp/telosdoc-universe-docs.json \
  --plain
```

For full renderer review, generate the site into a scratch directory and run
the site's checker using the current CLI command supported by the repository.

Inspect at least these entry points manually:

- Any;
- AnyForm;
- Class / Meta / Metaclass;
- Option / Result;
- Iter / Iterate;
- Eq / Hash;
- Selector / Message;
- Method / Family;
- TypeDescriptor;
- Tuple / Record / Pack;
- List / Map / Set;
- Future / Fiber.

Review both full page and hover/summary presentation where available.

---

# 10. Checked-example gate

Every `telos` code fence copied into production docs must be classified:

```text
run
no_run
compile_fail
ignore
```

where the current Telosdoc syntax supports that mode.

Do not leave conceptual pseudocode in an executable Telos fence.

Use `text` fences for classification diagrams such as:

```text
instance -> class object -> metaclass
```

Before promotion, inventory every executable example in the wave and either:

- run it through the checked-example pipeline;
- or convert it to `text` if it is conceptual.

---

# 11. Link/reference gate

Use semantic Telosdoc reference resolution, not a Markdown-only link checker.

Required properties:

- every `[`...`]` declaration reference resolves uniquely;
- member links resolve to the intended side/selector;
- no comment depends on an unexported/internal declaration unless that owner is
  intentionally visible in the same docs retention mode;
- no renamed prerequisite leaves stale links.

Pay special attention to:

- `AnyForm`, `TypeForm`, `Type`;
- `Meta`, `Class`, `Metaclass`;
- `Method`, `Family`, `AssociatedFamily`;
- `TypeDescriptor`, `TypeShape`;
- persistent/mutable collection peer links.

---

# 12. Patch-shape audits

Before every wave is considered complete, regenerate a normalized production
diff and classify every non-comment line.

Expected after prerequisites are already landed:

| Wave | Documentation-transfer non-comment diff |
| --- | ---: |
| A | 0 |
| B | 0 |
| C | 0 |
| D | 0 |
| E | 0 |

The stored shadows currently show semantic lines in A–C only because they stage
prerequisites ahead of production. Once prerequisites are implemented first,
the subsequent documentation transfer itself should become comment-only.

Any new non-comment line discovered during promotion is a new semantic change
and requires its own review/test evidence.

---

# 13. Formatting and worktree hygiene

Run scoped formatting/checking, then inspect the diff.

For Rust changes:

```bash
cargo fmt --all -- --check
```

If formatting must be applied, review every formatted path to avoid pulling
unrelated work into the task.

For source/docs:

```bash
git diff --check
```

Do not reset unrelated dirty files.

---

# 14. Committed Universe artifact synchronization

Some repository tests/build lanes rewrite `artifacts/universe.telosc`.

Treat the committed artifact as a separate deliberate synchronization step.

During focused implementation:

- build scratch artifacts under `/tmp`;
- inspect `git status -- artifacts/` after any Universe test known to rebuild;
- do not accidentally commit a test-rewritten artifact.

At the final artifact-sync gate:

1. build the canonical cold Universe artifact intentionally;
2. replace the committed artifact only if repository policy requires it;
3. run:

```bash
RUSTFLAGS='' cargo test -p telos-core --test core committed_universe_artifact_is_current
```

4. verify the final artifact:

```bash
target/debug/telos verify artifacts/universe.telosc
```

5. inspect artifact size/schema changes, especially if lifecycle metadata bumps
   PRESENTATION schema.

---

# 15. Lifecycle metadata gate

`lifecycle-metadata.md` is independent from first-wave content promotion.

If implemented during the same program, add these gates:

```bash
RUSTFLAGS='' cargo test -p telos-doc
RUSTFLAGS='' cargo test -p telos-ast deprecated
RUSTFLAGS='' cargo test -p telos-semantic deprecated
RUSTFLAGS='' cargo test -p telos-compiler-artifact --test presentation_test
RUSTFLAGS='' cargo test -p telos-doc-site
```

Also test dependency-artifact deprecation warnings with documentation retention
disabled.

Do not add `@since` values to Universe until provenance is actually known.

---

# 16. Rollback boundaries

Each wave should be reversible without reverting later waves.

Recommended logical commits/slices:

```text
A1 canonical Any
A2 identityHash
A3 superclass typing
A4 Wave A Telosdoc

B1 Bool signature precision
B2 Wave B Telosdoc

C1 intrinsic traits
C2 Family reflection typing
C3 interception precision
C4 SelectorPattern surface
C5 Wave C Telosdoc

D1 Wave D Telosdoc
E1 Wave E Telosdoc

M1..M7 lifecycle metadata (independent)
```

If a wave fails the Universe/artifact/docs gate, stop there. Do not continue
promoting later comments in order to make the tree look complete.

---

# 17. Final first-wave certification

First-wave promotion is complete only when all of the following are true:

- production source no longer contradicts the reviewed A–C semantic contracts;
- Waves D/E remained documentation-only;
- native surface generation/check is clean after every relevant native change;
- canonical Universe source check passes;
- fresh scratch Universe artifact builds and verifies;
- Telosdoc parser tests pass;
- semantic documentation tests pass;
- PRESENTATION artifact tests pass;
- doc-site tests pass;
- checked examples and semantic references pass;
- rendered docs have been inspected at representative foundation/daily/P2 pages;
- final `git diff --check` is clean;
- committed Universe artifact is either intentionally synchronized and current
  or explicitly left untouched according to repository policy;
- no `@since` or deprecation metadata was fabricated merely to complete the
  documentation campaign.

At that point, the first-wave Telosdoc migration can be called production-ready,
not merely authored.