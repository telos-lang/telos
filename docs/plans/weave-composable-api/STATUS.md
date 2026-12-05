# Status

**IMPLEMENTATION_IN_PROGRESS / PARTIAL / UNVERIFIED / NOT_RUNTIME_VERIFIED**

Planning baseline: 2026-12-01, branch feat/const-data, HEAD d7cde8d1c38ff21f7ed3c1f38cc1f541e5dc5dd8. Worktree contains extensive unrelated dirty changes; packages/weave had no scoped git-status output during the planning snapshot. Recheck before executing.

Completed: source-based ergonomic audit, canonical design direction, semantic constraints, candidate public APIs, prioritized migration, acceptance gates and focused probe backlog.

Next execution boundary: C0 inventory and baseline; record actual build/test state; C1 correctness and state isolation. Do not begin a broad API rename while those regressions remain uncharacterized.

Open gates: explicit surface selection and viewer authority; generic decorator representation and heterogeneous composition; callable reference/pack inference; const duration and attribute artifact equivalence; List/MutList and KeyEq migration; structured error causes; optional testkit dependency; selective transformations (specification dependent).

The planning operation did not change source, tests, manifests or authoritative specs. Implementation began on 2026-12-05 in the isolated `packages/weave-composable-api` copy under [WEAV001.C1.P1](../../implementation/WEAV001-composable-behavior-api/C1-direct-transformations/WEAV001.C1.P1-direct-result-transformations.md). The copy currently adds direct `catching` and `deferring` functions with TelosDoc and root exports. The original `packages/weave` remains untouched. No compiler, runtime, example, benchmark or test verification was run for the copy, as requested. Examples remain target interfaces unless explicitly identified as current code. Update this file with evidence on each checkpoint; do not mark blocked or unrun work complete.

## Current execution boundary

W11 has started in the isolated package copy. W00 and the complete W-C0 inventory/baseline remain open. The W11 acceptance evidence and tests remain unacquired; no implementation or verification status is promoted beyond `PARTIAL / UNVERIFIED`. Continue with direct transformations only until their typed surface behavior is established. Do not start the broad API migration before the planned correctness work.

## Gap-closure pass

Added detailed interfaces, explicit-S realization ladder, runtime policy contracts, export migration matrix, case matrix and three source drafts. Identified source/spec proxy mismatch and unsupported parameterized associated member form. No runtime evidence claimed. Next boundary still C0/C1; direct transforms may proceed independently of ordinary explicit-S proxy gate.
