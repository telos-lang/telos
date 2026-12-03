# Semantic package modernization

Scope: this plan directory only. Baseline: `413156e24ca288496542ebcd0623de5ecb6a57c9`. No production package, Rust compiler, Universe, manifest outside the plan, or language specification edits. This workstream improves existing implementation before additional semantic complexity; it does not replace C0–C8.

## Execution sequence

| Stage | Work | Status |
|---|---|---|
| M0 | Inventory, language feature qualification, style rules | initial GitHub source review |
| M1 | Direct traversal, search, transforms, tests | 24 source modules refactored across two traversal batches; executable gate open |
| M2 | Analysis composition and relation algebra | map/flatMap/traverse and lazy proof aggregation staged |
| M3 | Typed indexes, ordered dedup, arena abstraction | initial type/row interning and substitution cache indexes staged |
| M4 | Structural interning keys and storage ownership | planned |
| M5 | corpus-wide modernization, regression and performance qualification | planned |

Read [candidate Universe additions](universe/README.md), [collection operations](collection-operations.md), [semantic abstractions](semantic-abstractions.md), [qualification and blockers](verification.md).

## Rules

Preserve the existing semantic contract in M1; do not combine traversal changes with identity/hash, proof-rule, or storage representation changes. Separate code changes from compiler defects; record actual observed failures rather than assume unsupported features. Do not use a count target as a substitute for code review. Keep explicit loops for true algorithmic state.

## First source batch

| Module | Before | After |
|---|---:|---:|
| index | 13 | 2 |
| module_link | 21 | 3 |
| types/elaborate | 9 | 2 |
| types/store | 18 | 5 |
| symbol/scope | 5 | 2 |
| types/relation | 9 | 4 |
| workspace | 1 | 0 |
| Total | 76 | 18 |

Counts are line-leading while statements, not AST counts. Seven source modules out of the staged package are covered. The remaining modules and tests require review. This is structural evidence only, not parser or runtime evidence.

## Second traversal and composition batch

17 further source modules: 140 line-leading while statements reduced to 30 in the traversal-only pass (workspace graph/authority, symbol index, signatures, constraints, aliases, hierarchy, substitution and conformance). Follow-up composition, library additions and indexes eliminate additional loops. Some indexed pair traversals, duplicate reporting and fixpoint loops are retained deliberately.

The staged semantic code now depends on three proposed List members (copy, appendAll, findLast); these are source-drafted separately under modernization/universe. Do not claim the package compiles against unchanged Universe. See verification for the promotion order.
