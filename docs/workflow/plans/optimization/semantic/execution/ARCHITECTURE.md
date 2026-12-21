# Semantic execution architecture and ownership

## Decisions

**FIXED**: canonical semantic identity and normative checker behavior remain authoritative. Optimizations return equivalent semantic outcomes and observed dependency sets; unresolved, dynamic, blocked, ambiguous, cancelled and exhausted states are not interchangeable. A cache may avoid work but cannot fabricate proof, bypass mandatory validation or acquire additional budget. Published snapshots remain immutable. No parallel semantic engine or weaker checker mode.

**MECHANICALLY FLEXIBLE**: internal helper names, map/arena layout, queue implementation and partition shape may adapt to measured behavior and existing APIs. Do not introduce new public representations solely to match pseudocode.

**VERIFY-FIRST**: source anchors are from `5e18f8cfc8a3ea3f9d4ba3bcaad6e9fa622e8eff`. Revalidate before edits, especially mutation/caller inventories, active authority, publication seams and branch status. Structural source observations are not hotspot measurements.

## Target computation model

```text
semantic request
  -> canonical identity / immutable environment / exact authority
  -> indexed candidate discovery (including applicable empty buckets)
  -> definitive cheap filter or validated reusable value
  -> dirty constraint/edge or semantic transfer execution
  -> transactional speculation when necessary
  -> authoritative proof and semantic publication
  -> dependency-local retained or portable product
```

Every level may fall back to the existing authoritative computation when eligibility is not established. Fallback and terminal are distinct.

## Source-confirmed work amplification

| Source at audit baseline | Observed residual | Owner |
|---|---|---|
| `checker/inference.rs:3656+` | Whole edge clone and global dirty flag; constraint worklist already exists | inference-edge-worklist |
| `impls.rs:3625+`, `trait_dispatch.rs:523+` | Broad exact/target and trait requirement enumeration | candidate-index |
| `checker/flow/graph.rs:65+`, `flow/worklist.rs:92+` | AST-backed attachment; callback-driven solver; production replay | cfg-transfer |
| `checker/context.rs:2538+`, `inference.rs:6268+` | Candidate coordinator forks | candidate-transaction |
| `checker/expression.rs:6166+` | Contextual candidate probes reject only definitive contradiction | candidate-pruning |
| `types/relation.rs:449+`, `checker/context.rs:1765+` | Existing bounded memo; key/dependency overhead | goal-memoization |
| `types/substitution.rs:582+`, `types/specialization.rs:157+` | Per-application memo, structural clone, receiver projection | substitution-deps |
| `session.rs:2232+`, `db/mod.rs:679+` | Residual root/map copies; conditional scheduler snapshot | snapshot-delta |
| `incremental/policy.rs` | Evidence/value/session distinction; open-world persistence conservative | pre-provider-reuse |

Lazy import is a cost hypothesis pending the admission/decode census, not a confirmed current global decoding defect.

## Key boundaries

- **Inference:** one scheduler owns dirty constraints, bounds and directional subtype edges; no independent convergence loop. Rollback restores all solver state including scheduling/provenance, not consumed resources.
- **Flow:** source elaboration fixes stable identities, while transfers evaluate context-sensitive obligations under current facts. Full input keys are safe defaults; narrower keys require complete read sets. Edge retraction and explicit terminal status are production gates. Final publication replay may remain until complete products are available.
- **Candidate search:** canonical contribution storage owns semantics; secondary indexes enumerate conservative supersets. Lookup observes all applicable candidate products, including empty/fallback buckets. Search order never changes normative selection. Derived/blanket/inherited/structural heads must remain discoverable.
- **Proof reuse:** in-process TypeId and pointer lifetimes are not portable identity. Use collision-resolved exact authority, bounded caches and dependency replay. Begin with definitive closed goals. Canonical generic responses must relocate local variables and constraints without escaping binders.
- **Substitution:** summaries describe free dependencies and never use Unknown as disjoint. Checked failure behavior and receiver Self semantics remain intact.
- **Publication and imports:** distinguish evidence validity from possession of usable checked value. Preserve complete mandatory artifact validation, deterministic relocation and atomic publication. Separate optional materialization from admission and measure costs. No new persistence authority outside ARTF003.

## Dependency and ownership decisions

opt.compile.qualification-baseline gates performance claims for all tickets. opt.semantic.open-world-candidate-buckets is the canonical candidate-authority contract, while the new candidate-index ticket owns concrete search reduction and coordinates its certification. opt.compile.pre-provider-query-gates/003 may advance while candidate indexing is in progress; opt.semantic.callable-body-evidence/006 portable open-world values require certified complete observations. opt.semantic.cfg-worklist-loop-fixed-point-analysis/005 retain production flow obligations notwithstanding opt.semantic.flow-transfer-identity/008 focused infrastructure closure. opt.semantic.retained-session-delta-floor/013 own retained-session residuals. opt.semantic.row-solver-transaction-journal row rollback is reused rather than recreated. Preserve opt.semantic.inference-worklist-solver/002/003/007 existing improvements.

## Stop conditions

Escalate if an optimization requires changing normative semantics, incomplete authority is needed for performance, a cache cannot preserve terminal/publication behavior, or a new artifact schema is required without approved compatibility rules. If measured costs do not justify a change, record deferred-with-evidence instead of expanding scope. Prior focused or structural closure does not establish release speedup.
