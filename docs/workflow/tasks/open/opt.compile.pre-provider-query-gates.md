---
ticket_code: T0091
---

# opt.compile.pre-provider-query-gates — Finish ARTF003 S6 pre-provider reuse gates

Priority: **P0 incremental**  
State: **OPEN — ARTF003 S6 reuse gates remain incomplete**\
Dependencies: 001A; 002A precedes 003, 002B consumes 003  
Audit baseline: `ac98856b7b1c165fda97ef09ab5ff5b4956957be` (2026-12-05; prior source audit bdbd41e; comparison showed no relevant source changes).

## Existing ownership / references

- [opt.compile.incremental-query-locality](opt.compile.incremental-query-locality.md)
- [opt.semantic.cross-process-body-proof-persistence](opt.semantic.cross-process-body-proof-persistence.md)

[Program](../../plans/optimization/compiler/coordination/README.md) · [Verification](../../plans/optimization/compiler/coordination/verification/README.md) · [ARTF003 canonical program](../../../implementation/ARTF003-incremental-compilation/PROGRAM.md). Existing tickets own their original contracts; this task owns the residual execution slice, not a parallel implementation.

## Defect and significance

Some providers obtain their fingerprint only after forming their semantic result. Existing signature/hierarchy pre-provider gates are progress, but not all declaration/definition work is gated. A reuse counter can hide expensive provider execution.

## Source anchors

`telos-semantic/src/session.rs`; `telos-semantic/src/db/query.rs`; `telos-semantic/src/db/fingerprint.rs`; `telos-semantic/src/incremental/green.rs`; `ARTF003 S6`

Revalidate named symbols at implementation HEAD. Source-confirmed complexity is not a measured package-level speedup.

## Implementation sequence

Inventory every provider/producer (including pre-query session work), fingerprint direct input before execution, and migrate remaining S6 families in dependency order. For DeclarationShell/CallableDefinition coordinate 003: gate structural work per declaration rather than wrapping an already-computed value. Preserve dependency recorder coverage and distinguish direct inputs from observed product edges. Add pre-provider counter at the actual producer boundary. Do not suppress diagnostics or constructor lifecycle invalidation.

## Invariants and acceptance

Body-only edit: unrelated shell/signature/field/definition providers zero; changed signature/import must invalidate exactly affected producers; cold/warm diagnostics and canonical bytes equal. An unchanged recomputed fingerprint cuts off downstream work. S6/003 may co-develop; no circular dependency.

All changes preserve normative language semantics, exact evidence and resource terminal states, deterministic cold/warm results, cancellation and atomic publication. Record tests, counters, raw evidence, commit and any unresolved limits in [STATUS](../../plans/optimization/compiler/coordination/STATUS.md). Do not mark measured closure without matched release evidence.

## Integration against actual S6 state

The [canonical S6 notes](../../../implementation/ARTF003-incremental-compilation/STATUS.md) name `signature_direct_input_fingerprint`, `hierarchy_edge_direct_input_fingerprint`, and `declaration_surface_root_input_fingerprint`. Retain these gates. DeclarationShell and CallableDefinition do not currently contain their own providers: `session.rs` constructs DeclarationTypeInfo/effective definitions in structural passes first. Moving a validation call just before inserting the completed product does not avoid that work.

**Delivery sequence:** (a) characterize current pre-provider gates with existing `s6_body_only_edit_runs_no_hierarchy_or_signature_providers`; (b) move the structural decision to the declaration worklist boundary in session.rs, consuming opt.compile.source-syntax-summaries summaries; (c) attach actual dependency recorder and retire removed keys; (d) ensure a changed direct input with equal product cuts off consumers; (e) compare allocation and provider counters including structural work outside DB. opt.compile.pre-provider-query-gates (slice A) establishes the shared gate interface before opt.compile.source-syntax-summaries; opt.compile.pre-provider-query-gates (slice B) completes shell/definition gating after 003. This is a staged dependency, not circular whole-ticket completion.

Do not skip effective definitions when superclass/member changes alter the inherited surface. Module-level prepass still needs correct addition/removal and name-resolution input; use per-declaration dirty keys with conservative fallback when unknown. If a valid green value is absent, request it and record a provider execution even if evidence remains green. No arbitrary provider execution through an oracle that cannot access current inputs safely.

Test changed declaration signature with unchanged body, superclass edit, constructor field lifecycle, imported alias rebinding, module deletion, and cold-equivalent diagnostics with stale prior source ranges. Inspect both direct query metrics and enclosing structural-pass metrics.


## 2026-12-08 — typed prior acquisition and dependency classification

[ACQ-023/024 analysis](../../plans/optimization/compiler/archon/analysis/selected-importer-and-prior-acquisition.md): typed exact/changed-source acquisition and CheckOnly seed experiment implemented. Ecom edited root reduces body recomputes 362 -> 329 but total debug wall regresses 13.13%; changed-source route remains opt-in, not default. Dependency module-world equality is not semantic authority; exact reuse gate preserved. Existing S8/S9/S12 completion/qualification criteria remain open.

## Live-tree reconciliation

Source inspection on 2026-12-21. telos-semantic/src/incremental/green.rs::IncrementalRevision::try_mark_green separates green validation from provider execution. db/query.rs::query_bootstrap_callable_signature_with_baseline_fingerprint is an existing pre-provider seam.

Inventory actual producers for shells, signatures, fields and definitions; require counters at producer boundaries and cold/warm parity for body and authority edits. No tests or builds were run for this review.
