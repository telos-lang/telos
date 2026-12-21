# Archon check work still outstanding

The [completion register](../../../../../logs/planning/optimization/compiler/archon/closed.md) preserves measured and structural results separately. Each ticket has one lifecycle file in [workflow tasks](../../../../../tasks/README.md). ACQ identifiers cross-reference earlier measurements. ACQ-005 remains reserved.

| Ticket | Priority | Status | Target / result log |
|---|---:|---|---|
| [ACQ-002](../../../../../tasks/open/opt.compile.archon.exact-noop-root-check.md) | P0 | Phase A implemented; Phase B deferred/gated | [Exact no-op root freshness](../../../../../logs/opt/2026-12-07-archon-check-exact-noop-freshness.md) |
| ACQ-005 (reserved) | Deferred | Not implemented | Single formal-dependency replay boundary; [analysis](../analysis/callable-body-initial-critical-path.md) |
| [ACQ-023](../../../../../tasks/open/opt.compile.archon.typed-check-prior-acquisition.md) | P0 incremental | Experimental implementation; default changed-source route gated by latency regression | [Focused analysis](../analysis/selected-importer-and-prior-acquisition.md) |
| [ACQ-024](../../../../../tasks/open/opt.compile.archon.dependency-change-classification.md) | P0 incremental | Classifier implemented; cross-dependency reuse blocked | [Identity separation analysis](../analysis/selected-importer-and-prior-acquisition.md) |
| [ACQ-035](../../../../../tasks/open/opt.compile.archon.checked-body-send-facts-roundtrip.md) | P0 checked value | REAL_WORKLOAD_PARTIAL; V1+supplement 3/3; body FP 1/3 | [Analysis](../analysis/checked-body-send-facts-roundtrip.md) |
| [ACQ-036](../../../../../tasks/open/opt.compile.archon.source-native-callable-binding-relocation.md) | P0 checked identity | A: REAL_WORKLOAD_PARITY; B: IN_MEMORY_RECEIPT_VERIFIED; durable authority open | [Analysis](../analysis/source-native-binding-relocation.md) |
| [ACQ-037](../../../../../tasks/open/opt.compile.archon.portable-dependency-frontier.md) | P0 portable frontier | A: DATA PORTABILITY; B: 15/15 FRONTIER + CURRENTNESS VERIFIED; C: ENUM PORTABILITY/COMPLETENESS VERIFIED; provider install open | [Frontier](../analysis/portable-observed-callable-dependency-frontier.md) · [Enum](../analysis/portable-enum-declaration-fingerprints.md) |
| [ACQ-038](../../../../../tasks/open/opt.compile.archon.reconstructed-checked-body-acquisition.md) | P0 checked value | A: FOCUSED PRE-PROVIDER ACQUISITION VERIFIED; B: SELECTED REAL-ECOM W1/E1 FRESH-STORE SHADOW INSTALL 6/6; persistent transport and cost gates open | [Ticket](../../../../../tasks/open/opt.compile.archon.reconstructed-checked-body-acquisition.md) |
| [ACQ-040](../../../../../tasks/planned/opt.compile.archon.portable-checked-body-candidate-payload.md) | P0 checked value | Planned — portable candidate payload | [Ticket](../../../../../tasks/planned/opt.compile.archon.portable-checked-body-candidate-payload.md) |
| [ACQ-041](../../../../../tasks/planned/opt.compile.archon.cross-process-candidate-transport.md) | P0 incremental | Planned — separate-process candidate transport and qualification | [Ticket](../../../../../tasks/planned/opt.compile.archon.cross-process-candidate-transport.md) |
| [ACQ-042](../../../../../tasks/planned/opt.compile.archon.receiving-generation-dependency-reconstruction.md) | P0 semantic | Planned — receiving-generation dependency authority | [Ticket](../../../../../tasks/planned/opt.compile.archon.receiving-generation-dependency-reconstruction.md) |
| [ACQ-043](../../../../../tasks/planned/opt.compile.archon.checked-body-acquisition-economics.md) | P0 performance | Planned — acquisition cost and avoided provider work | [Ticket](../../../../../tasks/planned/opt.compile.archon.checked-body-acquisition-economics.md) |
| [ACQ-044](../../../../../tasks/planned/opt.compile.archon.checked-body-eligibility-and-production-policy.md) | P0 policy | Planned — eligibility and default-path decision | [Ticket](../../../../../tasks/planned/opt.compile.archon.checked-body-eligibility-and-production-policy.md) |

[ACQ-020 and ACQ-027](../../../../../logs/planning/optimization/compiler/archon/closed.md) are in the completion register.
