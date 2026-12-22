# Compiler proposal acceptance audit

This index records the implementation disposition of the numbered proposals. The linked canonical tickets own remaining requirements and acceptance. Historical measurements retain their original scope. The [original audit](../../../../logs/planning/optimization/compiler/incremental/proposal-history/ACCEPTANCE-AUDIT.md) preserves the earlier evidence and owner links.

| Proposal | Recorded disposition | Canonical owner |
|---|---|---|
| [01](01-retain-exact-check-generations.md) | Partial | [T0238](../../../../tasks/planned/opt.compile.retained-check-worker.md) |
| [02](02-drive-package-checks-by-source-delta.md) | Partial | [T0177](../../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md) |
| [03](03-share-native-dispatch-in-impl-and-trait-passes.md) | Scoped complete | [T0038](../../../../tasks/open/opt.compile.incremental-query-locality.md) |
| [04](04-check-dependencies-without-executable-freeze.md) | Scoped complete | [T0049](../../../../tasks/open/opt.compile.package-build-scheduling-and-incrementality.md) |
| [05](05-decode-each-dependency-once-per-command.md) | Scoped complete | [T0050](../../../../tasks/open/opt.artifact.io-and-validation-reuse.md) |
| [06](06-limit-structural-diffs-to-mutated-modules.md) | Partial | [T0113](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md) |
| [07](07-schedule-bodies-by-observed-producers.md) | Partial | [T0095](../../../../tasks/open/opt.semantic.body-value-reuse.md) |
| [08](08-index-source-body-locations.md) | Implemented, focused verified | [T0199](../../../../tasks/open/opt.compile.callable-source-body-location-index.md) |
| [09](09-index-portable-query-evidence.md) | Partial | [T0200](../../../../tasks/open/opt.artifact.portable-structural-evidence-index.md) |
| [10](10-check-independent-bodies-in-parallel.md) | Deferred pending locality gates | [T0130](../../../../tasks/planned/opt.semantic.parallelism-prerequisites.md) |
| [11](11-solve-nested-loops-by-dirty-transfer.md) | Partial | [T0081](../../../../tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md) |
| [12](12-parallelize-standalone-check-dependencies.md) | Scoped complete | [T0106](../../../../tasks/open/opt.compile.package-dag-locality.md) |
| [13](13-project-and-assemble-packages-once.md) | Open | [T0049](../../../../tasks/open/opt.compile.package-build-scheduling-and-incrementality.md) |
| [14](14-validate-semantic-wire-once.md) | Partial | [T0050](../../../../tasks/open/opt.artifact.io-and-validation-reuse.md) |
| [15](15-share-relocated-query-keys-and-prefixes.md) | Partial | [T0128](../../../../tasks/open/opt.semantic.compact-query-id-dependency-graph.md) |
| [16](16-separate-compiler-and-executable-admission.md) | Open | [T0041](../../../../tasks/open/opt.artifact.installation-and-runtime-projection.md) |
| [17](17-read-validated-universe-tables-in-place.md) | Open | [T0041](../../../../tasks/open/opt.artifact.installation-and-runtime-projection.md) |
| [18](18-reuse-the-admitted-closure-before-freeze.md) | Partial | [T0095](../../../../tasks/open/opt.semantic.body-value-reuse.md) |
| [19](19-share-module-roots-on-body-edits.md) | Open | [T0113](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md) |
| [20](20-publish-observations-once-and-journal-edge-deltas.md) | Partial | [T0131](../../../../tasks/open/opt.semantic.semantic-db-transaction-delta-journal.md) |
| [21](21-requalify-the-intrinsic-registry-receipt.md) | Scoped complete | [T0050](../../../../tasks/open/opt.artifact.io-and-validation-reuse.md) |
| [22](22-index-metadata-callables-by-pool.md) | Implemented, focused verified | [T0201](../../../../tasks/open/opt.runtime.pool-callable-candidate-index.md) |
| [23](23-join-lowering-bindings-by-source-site.md) | Implemented, focused verified | [T0202](../../../../tasks/open/opt.compile.lowering-binding-occurrence-join.md) |
| [24](24-resolve-universe-bindings-once.md) | Partial | [T0203](../../../../tasks/open/opt.runtime.universe-binding-resolution.md) |
| [25](25-register-type-roots-with-one-tree-search.md) | Implemented, focused verified | [T0204](../../../../tasks/open/opt.artifact.type-root-entry-registration.md) |
| [26](26-collect-source-type-targets-once.md) | Implemented, source verified | [T0205](../../../../tasks/open/opt.semantic.source-target-collection-and-ordering.md) |
| [27](27-borrow-source-identities-during-sort.md) | Implemented, source verified | [T0205](../../../../tasks/open/opt.semantic.source-target-collection-and-ordering.md) |
| [28](28-skip-empty-formal-binding-attachments.md) | Implemented, focused verified | [T0202](../../../../tasks/open/opt.compile.lowering-binding-occurrence-join.md) |
