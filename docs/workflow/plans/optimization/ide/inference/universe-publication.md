# Restore first publication in Measure and Ecom

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. Related compiler and qualification work stays with [opt.semantic.package-correctness-blockers](../../../../tasks/open/opt.semantic.package-correctness-blockers.md), [opt.semantic.live-universe-revisions](../../../../tasks/open/opt.semantic.live-universe-revisions.md).


[Roadmap](README.md) · Correctness work that can begin while latency work proceeds

A package can pass an Archon check and still fail to produce an editor snapshot. The editor discovers disk files in batches and accepts newer overlays during discovery. The order in which a marker, an importer and a virtual dependency enter the session can expose states absent from a complete package load.

Both release servers failed to publish a usable first snapshot for Measure (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/evidence/measure-final.json`) and Ecom (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/evidence/ecom-final.json`). The two minimal failures below are independently reproducible. Neither explains every possible failure in Ecom. The image experiment is a third, separate failure in a diagnostic program.

## Preserve the controls first

Use the existing module reproducer (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/reproduce-modules.sh`) and recorded traces (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/evidence/module-minimal.txt`) as the initial evidence. Convert the small batches into permanent tests using [the workspace session fixtures](../../../../../../telos-modules/tests/workspace_session.rs). Record module identity, kind, source ID, linked membership, blocked membership, diagnostics and aliases after every batch. Keep the successfully opened Semver package and isolated Rational file as controls.

### A virtual package acquires a synthetic duplicate

Submit a source containing `from universe.diagnostic import ArgumentError`. Submit an empty package marker in a second batch. The prior trace goes from four to eight sources. The same `telos://universe/diagnostic` appears as a valid Universe package and as a blocked synthetic module. The duplicate rejects `expose` at bytes 598–611.

The [builtin loader](../../../../../../telos-modules/src/builtin_interface.rs#L119) uses the provider URI for display. [derive_reclassification](../../../../../../telos-modules/src/session.rs#L2124) collects committed and changed sources and passes display paths through filesystem classification. [kind_for_source_delta](../../../../../../telos-modules/src/session.rs#L2102) can default a new identity to an ordinary module.

Which existing authority confirms that a source belongs to the virtual provider when a filesystem marker changes? The preferred design preserves the provider's ID and package kind for a verified provider-owned source. Check the existing module-to-URI mapping, source ID and ownership together. A matching string prefix alone cannot authorize a source. Real filesystem overlays and explicit provider overrides need their own precedence tests.

Test marker first, marker last, one combined batch, removal, re-addition, closing an overlay and a genuine standalone file entering a package. Compare each final state with a fresh session. Require a single canonical mapping, no synthetic duplicate, no stale reverse alias and no lost diagnostics for a real invalid exposure. A blanket ban on reclassification would break the real-file case.

### Runtime ordering leaves a semantic prerequisite absent

A single source containing `import universe.math as math` yielded 74 sources, 51 blocked modules and a runtime cycle. Universe.any existed as source but lacked a linked row. The full Measure batch produced 112 sources and 52 blocked modules.

[The tolerant component linker](../../../../../../telos-modules/src/linker.rs#L1751) computes runtime order and omits blocked modules. [The semantic session](../../../../../../telos-semantic/src/session.rs#L7082) can still require a linked interface when visiting such a shard. Log which producer supplied the source, whether an interface exists and which operation first asks for the missing row. Preserve the original cycle diagnostic in that trace.

Which authority supplies semantic names for a cycle participant, and which facts must remain blocked? Compare [semantic linking](../../../../../../telos-modules/src/linker.rs#L923) against the existing immutable authority for the exact same module set. Check how each treats live overlays, unresolved imports, interface-only cycles and genuine runtime cycles in user code. A semantic interface cannot grant executable initialization order. Do not delete cycle checks, invent empty interfaces or omit all blocked sources from semantic analysis.

The decision must specify how independent files remain usable, which diagnostics reach the editor, what happens when the user breaks the cycle and which producer owns subsequent invalidation.

## Why switching the constructor is unsafe today

The image comparison (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/06-image-experiment-and-next-steps.md`) passed the same 38 files to two sessions. The source-backed scan failed on Universe.any. The image-backed scan produced 41 diagnostics across its snapshot. The first overlay then hit `cannot overwrite a canonical trait header` in [TraitHeaderTable::insert](../../../../../../telos-semantic/src/traits.rs#L1888).

Capture the declaration ID at [resolver publication](../../../../../../telos-semantic/src/resolver.rs#L239), the parent table's origin at [session initialization](../../../../../../telos-semantic/src/session.rs#L5456), the source module, previous generation, requested deep modules and reason for scheduling that header. The backtrace alone does not identify the conflicting declaration.

If an immutable declaration was scheduled locally, explain how it entered the source queue. If an earlier workspace table became the parent, explain why that snapshot was treated as immutable. These lead to different corrections. Keep the ownership assertion and ordinary server constructor until the distinction is proven and reviewed.

## Verification order after the decisions

1. Prove URI identity and module kind under every marker order. Exercise a real user module whose identity should change.
2. Verify semantic visibility, blocked products and runtime diagnostics for both cycle fixtures. Remove the cycle and compare recovery to a fresh load.
3. Run the Measure scan, overlay, edit, revert and close. Compare successful snapshots across the agreed authorities, including diagnostic codes, primary spans and binding positions.
4. Repeat with incremental discovery, a single batch and a superseding edit during a scan. Discard stale candidates. Ensure cancellation does not lose pending module deltas.
5. Re-run each real package through stdio at both workspace roots. Require correct open, changed type and revert before collecting warm statistics. Report each package separately.

Until those decisions are recorded, the safe deliverables are regression fixtures, observations and a scoped incident update. The existing incident (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/04-package-publication-incident.md`) describes the original failure boundaries.
