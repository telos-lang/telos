# P25 — Prior art, theorem scope, and publication claim audit

**Status:** NOT RUN as a new audit. The existing [literature ledger](../literature-evidence.md) records the earlier bounded reading; no additional literature verification is claimed here.

## Why this is a verification task

A mechanically correct implementation can still support an overstated or already-established research claim. The 2003 dynamic-updating calculus already allows running code to observe a newer module version. Julia world age, modular multimethod checking, class upgrade systems, and optimization dependencies are substantial precedents. The contribution must identify the exact new composition and its limits.

## Primary-source audit

Build a matrix with systems as rows and properties as columns: typed old callers; new runtime-selected overloads; visibility to a later send within an old activation; per-send immutable snapshot; finite exported dependencies; negative/optimization facts; separate artifacts; update-time checking scope; data/layout evolution; proof strength; measured implementation. Each cell needs a primary-source section/page or `not established`, not a guess from an abstract.

Re-read the locally available Juliette/world-age, Bierman 2003, UpgradeJ, modular multimethod, HotSpot, and Java evolution papers against those exact properties. Retrieve missing primary sources for Proteus/Mutatis Mutandis, Ginseng, JVOLVE, transactional version consistency, MultiJava/Relaxed MultiJava, overloaded-function calculi, and relevant separate-compilation work before making priority claims. Mark inaccessible copies unavailable. Do not promote a secondary survey or a preprint's proposed theorem into completed evidence.

## Manuscript audit

For each abstract/introduction/conclusion claim, identify its exact theorem, implemented path, or experiment. Distinguish paper argument from machine-checked proof; finite closed universe from arbitrary Telos; type contracts from application refinement; world identity from cache epoch; live visibility from version consistency; metadata covariance from checked bodies; unguarded binding from guarded deoptimization.

Inspect every “no recompilation,” “safe,” “decidable,” “incremental,” “cheap,” and “first” statement. Attach its quantifier and scope. Verify that current implementation status cites the owning source/revision and does not reuse an earlier compile result for a later dirty tree. Synthetic traces and expected data must never be described as observations.

## Adversarial reviewer exercise

Ask independent reviewers to attack: (1) this is existing DSU; (2) the checker assumes its theorem; (3) emitted dependencies are incomplete; (4) the finite universe excludes useful changes; (5) optimization forces rejection of most updates; (6) old code retention makes the system impractical. Require an evidence-backed response or narrow the claim. A persuasive paragraph is not a substitute for missing experiments.

## Acceptance and artifacts

Save source versions, page anchors, the comparison matrix, reviewer objections/resolutions, and a claim-to-evidence ledger using [evidence/claim-ledger.md](../../probes/evidence/claim-ledger.md). Withdraw a priority claim if a source already establishes it. Mark unfinished proof/implementation/evaluation work explicitly. Publication readiness requires every central claim to have evidence or an honest limitation, not a uniformly green table.
