# IMPLEMENTATION INCIDENT

## 1. Identity

- Program: IDE inference optimization
- Checkpoint: `docs/workflow/plans/optimization/ide/inference/README.md` roadmap; no numbered checkpoint
- Plan: `docs/workflow/plans/optimization/ide/inference/universe-publication.md`
- Task/Gate: Runtime ordering leaves a semantic prerequisite absent
- Repository: `/Users/altunhasanli/telos-lang/.worktrees/compiler-optimization`
- Branch: `perf/compiler-optimization`
- Starting revision: `74d2755d5ddd46ed0e235953b40434518faada06`
- Current revision: `74d2755d5ddd46ed0e235953b40434518faada06` plus uncommitted work

## 2. Escalation trigger

Trigger 7: semantic authority would move between layers. Trigger 8 also
applies: the correction changes the cross-layer contract between the module
linker and semantic session.

## 3. Required invariant

- Runtime cycles remain diagnosed and their modules do not gain executable
  initialization rows.
- Semantic analysis uses canonical module names and interfaces. It does not
  reconstruct imports or invent empty interfaces in the LSP.
- Unresolved imports and blocked modules remain visible through canonical
  diagnostics.
- Current overlays, module identities, interfaces and import edges belong to
  one workspace generation.

## 4. Expected architecture

The publication plan requires the semantic layer to resolve names for
cycle-participating source modules without treating them as runtime-initialized.
It explicitly rejects deleting cycle checks, inventing empty interfaces, or
omitting all blocked sources from semantic analysis.

`ModuleLinker::link_semantic` already builds a `SemanticLinkedProgram` with
symbolic imports and no runtime slots or cycle validation. Workspace updates
currently use the tolerant runtime linker. Its `LinkedProgram` omits blocked
runtime rows, while the semantic session looks those rows up for formal work.

## 5. Observed behavior

- A disk batch containing a package marker and `import universe.math as math`
  discovers 74 sources and reports 51 blocked modules. Universe.any has a
  source and interface, a `RuntimeCycle` diagnostic, and no linked runtime row.
- The semantic update fails with
  `linked module prerequisite is missing for semantic source ModuleId { project: Universe, path: any }`.
  The same failure was recorded for Measure and Ecom first publication.
- The runtime-cycle module regression confirms that an unrelated user module
  still has a linked runtime row while the cycle participant does not.
- After removing the user's math import in the same module session, the loaded
  Universe source closure still contains its internal runtime cycle. The
  diagnostic path runs from Universe.any through behavior, callable and
  reflection modules back through traits to Universe.any. A text change to the
  importer alone does not clear the retained provider-owned cycle.
- The provider-identity defect is separately fixed and covered by module and
  semantic tests. That change preserves a provider ID only when the configured
  provider maps the existing Universe package module to the same source ID.

## 6. Minimal reproduction

The saved module reproducer is
`docs/workflow/logs/opt/results/ide-inference-2026-12-13/reproduce-modules.sh`.
The focused current test is:

```sh
RUSTFLAGS='' RUSTC_WRAPPER='' cargo test --offline -p telos-modules \
  --test workspace_session runtime_cycle_retains_semantic_source_but_blocks_runtime_link_row \
  -- --exact --test-threads=1
```

It passes and asserts the module-layer split:

```text
Universe.any: source present, interface present, runtime row absent, blocked
independent user module: interface and runtime row present
```

The semantic publication failure is retained in
`docs/workflow/logs/opt/results/ide-inference-2026-12-13/04-package-publication-incident.md`
and its Measure/Ecom pilot records.

Expected behavior: semantic analysis can use the canonical symbolic facts for
the current source generation while the runtime linker continues to reject
runtime initialization of the cyclic component.

## 7. Relevant code path

```text
AnalysisService worker
  -> SemanticWorkspaceSession::apply_module_mutations_with_cancel
  -> WorkspaceModuleSession::apply_batch / derive_rebuild
  -> ModuleLinker::link_component_interfaces_tolerant
  -> SemanticWorkspaceSession::update_module_workspace_with_cancel
  -> update_module_workspace_with_execution_mode_and_cancel
  -> update_module_workspace_with_link_and_budget(..., None, ...)
  -> hierarchy and class-surface phases require input.linked.modules[Universe.any]
```

Relevant locations:

- `telos-lsp/src/analysis_service.rs:812` — interactive overlay batch
- `telos-semantic/src/session.rs:2291-2334` — module update entry points and
  optional semantic-link entry point
- `telos-semantic/src/session.rs:7145` and `:7623` — missing runtime-row
  lookups for source-backed semantic work
- `telos-modules/src/session.rs:2584-2711` — tolerant component linking and
  blocked runtime products
- `telos-modules/src/linker.rs:874` — tolerant runtime component linker
- `telos-modules/src/linker.rs:923` — symbolic semantic linker

## 8. Scoped implementation diff

`telos-modules/src/session.rs` now preserves a virtual provider module's
identity during filesystem marker reclassification only when its Universe
owner, package kind and provider-to-source mapping all agree. Tests cover
marker order, removal, re-addition, an importer overlay, provider override,
and a real file that changes ownership. No runtime-cycle or semantic-link
contract has been changed.

## 9. Evidence

- `cargo test --offline -p telos-modules --test workspace_session`: 32 passed.
- The same module test with `--features test-support`: 32 passed.
- `cargo test --offline -p telos-semantic --test semantic
  package_marker_reclassification_publishes_canonical_universe_import`:
  1 passed. The second-batch marker published the exact source without errors,
  retained one provider source row and kept the canonical Universe module ID.
- Existing source-backed Measure and Ecom probes report the missing linked
  prerequisite above.
- A fresh strict release build after the provider-identity correction
  (`44cba19743d0101ad3bcdbfbc6ae6a6e894139c5b20b8a7253ff8554a4ca65e4`)
  repeated the failure on the first Measure and Ecom document opens. Neither
  produced a refresh or hint within 30 seconds. The raw events and fixture
  identities are in [the package pilot record](provider-fix-package-pilots/README.md).
- Existing image-backed Measure experiment reached a publication but then
  failed at `TraitHeaderTable::insert` with
  `cannot overwrite a canonical trait header`. Its report is
  `docs/workflow/logs/opt/results/ide-inference-2026-12-13/06-image-experiment-and-next-steps.md`.

## 10. Implementer's causal hypothesis

The runtime-only linked product is serving as the semantic name-resolution
authority. When runtime initialization rejects a component, its source and
interface remain available but its `LinkedModule` row does not. Semantic
analysis then cannot resolve the source shard's prerequisite. The existing
symbolic linker may supply those canonical names without granting runtime
initialization, but its tolerant behavior for unresolved imports and retained
source closures has not been established.

## 11. Alternative hypotheses

- WorkspaceModuleSession may need to retire provider-owned source modules that
  become unreachable after an importer changes; current behavior retains the
  loaded Universe cycle.
- The symbolic semantic linker may fail a whole workspace on one unresolved
  import, so it may need a tolerant per-module product or a distinct blocked
  semantic result.
- A canonical baseline image may provide some immutable interfaces, but the
  prior image-backed constructor experiment failed on trait-header ownership
  and does not establish safe overlay handling.

## 12. Attempts already made

- Provider identity fix: preserving the ID only when the configured provider's
  module-to-source mapping matches the current source ID was predicted to stop
  the synthetic duplicate. Marker-order, overlay-close and semantic
  publication regressions now pass.
- Image-backed constructor experiment: it published the initial Measure
  snapshot, then panicked while replacing a canonical trait header. No change
  was made to bypass that ownership assertion.
- Cycle-break probe: removing the user's math import did not remove the
  provider-owned Universe cycle from the retained session. The recovery
  assertion was removed because the cycle remains in the source graph; this
  result is recorded as evidence for the source-closure decision.

No serious attempt has changed semantic authority or runtime linking.

## 13. Why local authority is insufficient

The choice determines whether source-backed editor semantics consume a
separate symbolic link, a tolerant dual-purpose module product, or remain
blocked by runtime cycles. It also determines who owns link freshness when
overlays, imports or provider source closures change. Those are semantic
authority and cross-layer ownership decisions, not local implementation
details.

## 14. Decision requested

Should the next patch have `WorkspaceModuleSession` publish a generation-bound
`SemanticLinkedProgram` for the exact current interfaces and resolved imports,
alongside the existing tolerant runtime product, and have formal editor
analysis consume that symbolic product while leaving runtime cycle checks and
blocked runtime rows unchanged? The product would need canonical handling for
unresolved imports and invalidation on overlay, import and source-closure
changes.

If that direction is not approved, specify whether cycle participants should
remain unavailable to formal editor analysis until a different source-closure
or linker model is selected.
