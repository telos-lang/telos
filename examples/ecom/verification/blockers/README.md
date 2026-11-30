# Ecom blocker register

Audited against `feat/const-data`, HEAD `9c848a004` plus local ecom changes, 2026-11-30. Source-only audit: no compiler, Archon, runtime suite, or benchmark execution. These are workload-specific engineering records, not new language specifications.

## Status vocabulary

- **Source-confirmed**: an explicit rejection, missing required public declaration, or manifest inconsistency is visible in source. This is not a newly observed execution failure.
- **Previously observed; retest required**: a failure reported in the earlier baseline. New compiler commits may have fixed it.
- **Investigation candidate**: a concrete workload and suspected boundary; not a confirmed defect.
- **Verification gate**: missing evidence/infrastructure, not a language implementation defect.
- **Resolved**: only after a fresh successful reproduction/acceptance test, with commit and evidence recorded; keep the record.

## Register

| ID | Priority | Status | Owner area | Issue |
| --- | --- | --- | --- | --- |
| [ECOM-001](ECOM-001-lexer-native-prefix.md) | P0 | Source-confirmed | Compiler / lexer | Numeric suffixes starting with i, j or k are rejected |
| [ECOM-002](ECOM-002-lexer-exponent-prefix.md) | P0 | Source-confirmed | Compiler / lexer | Exponent scanner consumes ordinary e/E suffix identifiers |
| [ECOM-003](ECOM-003-unbound-family-acquisition.md) | P0 | Source-confirmed | Compiler / semantic checker | Unbound Family references explicitly rejected |
| [ECOM-004](ECOM-004-frozen-family-surface.md) | P0 | Source-confirmed | Universe / callable acquisition | Specified frozen-family API absent from Universe source |
| [ECOM-005](ECOM-005-exact-method-acquisition.md) | P0 | Source-confirmed | Universe / callable reflection | Typed exact-arm extraction and narrowing API not exposed |
| [ECOM-006](ECOM-006-structural-observation.md) | P0 | Source-confirmed | Universe / reflection | Viewer-scoped structural observation not exposed |
| [ECOM-007](ECOM-007-gadt-conditional-dispatch.md) | P1 | Previously observed; retest required | Compiler / runtime dispatch | Constrained exact GADT variant methods previously produced dNU |
| [ECOM-008](ECOM-008-sequence-lowering.md) | P1 | Previously observed; retest required | Compiler / lowering | Valid contextual sequence literal previously lacked lowering evidence |
| [ECOM-009](ECOM-009-universe-artifact-compatibility.md) | P0 | Previously observed; retest required | Toolchain / artifact | Pre-existing Universe artifact had native catalog fingerprint mismatch |
| [ECOM-010](ECOM-010-dependency-lock.md) | P0 | Source-confirmed | Package / Archon | Dependency lock does not describe current manifest |
| [ECOM-011](ECOM-011-measure-const-contract.md) | P1 | Investigation candidate | measure / static evaluator | Audit transitive const eligibility of measure arithmetic |
| [ECOM-012](ECOM-012-static-bilateral-evidence.md) | P1 | Investigation candidate | Compiler / static execution | Generic reflected operator evidence and value-indexed result publication |
| [ECOM-013](ECOM-013-static-profile-publication.md) | P1 | Investigation candidate | Compiler / static evaluation and artifact | Multi-module static production profile and consumer materialization |
| [ECOM-014](ECOM-014-negative-diagnostic-baseline.md) | P1 | Verification gate | Verification / harness | Negative cases cannot yet produce approved regression results |

## Triage order

1. ECOM-009 and ECOM-010: establish a compatible toolchain and dependency resolution. No language diagnosis should rely on a failing artifact bootstrap.
2. ECOM-001 and ECOM-002: remove lexical blockers; use tiny ordinary-call controls to isolate downstream static evaluation independently.
3. ECOM-003 through ECOM-006: close missing callable/reflection public surfaces in parallel with compiler owners. Do not weaken source typing to make ecom compile.
4. ECOM-007 and ECOM-008: recheck earlier regressions with current implementation; update the historical records rather than re-reporting them as fresh failures.
5. ECOM-011 through ECOM-013: run increasingly composed static and runtime algebra probes. Capture first causal failure, exact selected callable/evidence and whether the static outcome is reduced, invalid, blocked, dynamic or budget-exhausted.
6. ECOM-014: review negative diagnostics after the positive package builds. Record artifact parity and incremental invalidation as separate subsequent verification milestones.

## Maintenance protocol

Add one stable ID per independently actionable causal issue; link dependent issues rather than counting downstream diagnostics as separate defects. For each reproduction record the compiler revision, toolchain/Universe identity, fixture, exact diagnostic/terminal and span, expected result, and commands. Keep source defects, library/API defects, compiler defects and verification gates separate. If an investigation confirms a different cause, update the record or split it with a cross-reference. No run is authorized by this register itself.
