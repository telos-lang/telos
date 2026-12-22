# Status — semantic execution optimization

Date: 2026-12-07  
State: **WAVE A IMPLEMENTED / FOCUSED_TESTED** (Release gate G3 not run; opt.compile.qualification-baseline release baseline open)  
Audit baseline: `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff`

Wave A bounded slices were authorized and implemented with per-slice structural counters and reference-oracle differential tests. Release-level speedup qualification (G3) remains `NOT_RUN` pending opt.compile.qualification-baseline release baseline.

| Arch Rank | Exec Order | Ticket | Scope | State |
|---:|---:|---|---|---|
| 2 | A1 | [opt.semantic.inference-edge-worklist](../../../../tasks/open/opt.semantic.inference-edge-worklist.md) | Whole-edge adjacency + `BTreeSet<EdgeId>` worklist + `edge_pairs` O(1) dedup | **IMPLEMENTED / FOCUSED_TESTED** ([log](../../../../logs/opt/2026-12-07-semantic-inference-edge-worklist.md)) |
| 7 | A2 | [opt.semantic.candidate-index](../../../../tasks/open/opt.semantic.candidate-index.md) | `ConformanceSecondary` layered indexes + `TraitSurfaceTable` selector index + opt.semantic.open-world-candidate-buckets bucket authority verification | **IMPLEMENTED / FOCUSED_TESTED** ([log](../../../../logs/opt/2026-12-07-semantic-candidate-index-and-selector-buckets.md)) |
| 5 | A3 | [opt.semantic.goal-memoization](../../../../tasks/open/opt.semantic.goal-memoization.md) | Hit-path slice only (`ScopedRelationCache::get` single lookup, borrow-only hit, precomputed `constraints_hash` on `GenericEvidenceEnvironment`) | **IMPLEMENTED / FOCUSED_TESTED** ([log](../../../../logs/opt/2026-12-07-semantic-relation-cache-hit-path.md)) |
| 6 | A4 | [opt.semantic.substitution-deps](../../../../tasks/open/opt.semantic.substitution-deps.md) | Closed/disjoint slice only (`FreeTypeDeps` summary cache in `TypeStore`, pure `apply_with_arena_memo` fast exit) | **IMPLEMENTED / FOCUSED_TESTED** ([log](../../../../logs/opt/2026-12-07-semantic-substitution-closed-disjoint-deps.md)) |
| 1 | B1 | [opt.semantic.cfg-worklist-loop-fixed-point-analysis](../../../../tasks/open/opt.semantic.cfg-worklist-loop-fixed-point-analysis.md) | Production transfer execution + acceptance residual | **OPEN / PARTIAL** |
| 3 | B2 | [opt.semantic.candidate-transaction](../../../../tasks/planned/opt.semantic.candidate-transaction.md) | Full | PLANNED |
| 4 | B3 | [opt.semantic.candidate-pruning](../../../../tasks/open/opt.semantic.candidate-pruning.md) | Authenticated inherited discovery filter exists. Broader application filtering remains | **OPEN / PARTIAL** |
| 8 | C1 | [opt.compile.pre-provider-reuse](../../../../tasks/open/opt.compile.pre-provider-reuse.md) | Diagnostic acquisition exists; general provider-free serving remains gated | **OPEN / PARTIAL** |
| 9 | C2 | [opt.semantic.retained-session-delta-floor](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md) | Retained-session copy/scan floor census + measured correction | **OPEN / MEASURE-FIRST** |
| 10 | Gate | [opt.compile.lazy-semantic-import](../../../../tasks/planned/opt.compile.lazy-semantic-import.md) | Investigation gate | PLANNED |

opt.compile.qualification-baseline baseline remains open; opt.semantic.flow-transfer-identity/008 provide focused infrastructure, not production replay elimination. opt.semantic.open-world-candidate-buckets/005/006 remain outstanding; opt.semantic.retained-session-delta-floor is measure-first. See [README](README.md) for actual execution order and [VERIFICATION](VERIFICATION.md) for gates.

Keep lifecycle placement and task links current as remaining work progresses; link each evidence record and reconcile existing owner tickets without double-counting completed work.
