# 02 · Carry the package semantic session across source edits

**Priority P0 for edit latency.** Keep the live semantic database and update the changed package through its module session. This is the first change to implement in the semantic integration layer. Test it in process independently of [01](01-retain-exact-check-generations.md). Use that worker to deliver it across CLI calls.

## Why retaining the whole session matters

The [edited Ecom build census](../archon-check-performance-qualification/analysis/callable-body-acquisition-eligibility-census.md) found 329 checker invocations over 298 keys. Module functions accounted for 1,653 of 1,943 summed checker ms. The [earlier edited check experiment](../archon-check-performance-qualification/analysis/selected-importer-and-prior-acquisition.md) cut recomputations from 362 to 329 but increased debug wall time by 13.13% with extra admission. These are separate diagnostic experiments. The key question is how many unrelated providers a single edit can avoid without importing another artifact.

* `telos-core/src/modules/package_image.rs` creates a local semantic session after discovery. Even the resumed branch reconstructs a session over prior evidence. The session goes out of scope at the end of capture.
* `modules/compile.rs::link_analyze_finalize_for_package_image` uses generation zero and `link_analyze_finalize_in_session` passes complete sources to `update_with_budget_and_cancel`. Retaining only the returned snapshot drops the module mutation history.
* `modules/compile_session.rs::ProgramCompilationSession` already connects batch mutations to `update_executable_module_workspace` for a synthetic standalone fixture. Package ownership, external modules, entry reachability and availability require a package adapter.
* `telos-semantic/src/session.rs::update_module_workspace_with_link_and_budget` passes removals, identity changes, graph state and changed modules through the canonical delta path. It merges pending failed updates. `db/query.rs` counts actual invocations immediately before checker dispatch.

## Build sequence

1. Introduce one package check owner in core. Pin the admitted base, workspace and project mapping, product request, entry, availability, policy, compile and attribute modes. Initialize the real resolved module universe from package discovery. Prove its interfaces, resolution, canonical import products and symbolic link match the existing path before using delta mode. Do not reuse the fixture's synthetic IDs or its Universe-only import restriction.
2. Begin with one private body replacement, fixed discovery and exact dependency closure. Keep full discovery as a temporary oracle. Feed the actual source revision, location and parsed unit through the existing module session. Preserve source ownership checks and denied dependency reads. Advance generation once per batch. Reuse the session's DB, type store and static authorities. Run the ordinary executable requirement projection, link finalization, owned diagnostic checks and package identity calculation every time they are required.
3. Extend to a batch of edits, deletion, renaming, import changes and reachability changes. Revisit negative resolution decisions and prune unreachable modules. Until the adapter proves complete change coverage, fall back to fresh discovery and analysis on those cases. Replace full discovery with indexed invalidation only after equivalent discovery is demonstrated.
4. Keep last successful check input and working module revision separate. After semantic failure use pending delta recovery only when complete. After a link, cancellation or finalization failure with uncertain state discard the working session. Incoming requests must never read a half-published revision. A changed external base, project mapping, product mode or toolchain starts a new owner. Bound retained bytes and revision history. Eviction is always legal.
5. Keep session-only facts in the session. No durable policy change, cross-store raw ID reuse or ACQ-040 dependency. Reuse decisions stay in SemanticDb. Preserve the existing build path and the experimental prior path as independent controls.

## Acceptance

Add package parity cases alongside `telos-core/tests/core/modules/plan_parity.rs`. For every revision compare a fresh check, a retained check and, in a test-only inspection arm, normalized semantic products, observed dependency edges, source attachments, diagnostics with ranges, projected requirements and finalization failures. Exercise an unchanged sibling with a shifted source offset, private body edit, inferred public result change, added previously absent candidate, witness removal, static key edit, bad edit then different valid edit, deletion, cancellation and revert. Include source-denied dependencies.

Require zero provider entries for demonstrably unaffected bodies in a fixed independent-module fixture. A changed inferred result must wake its actual consumers. In Ecom change one small body and separately one expensive module function. Break down all actual provider invocations by callable and reason, count re-parsed modules, measure discovery, validation, update, finalization and RSS after repeated edit cycles. Compare matched observer-off release edit medians and tails with fresh exact-only check and with the experimental admitted prior. Report the first cold request separately. Reject promotion if savings disappear after discovery or worker overhead, or a semantic difference survives.

## Delivery gate

Planning only, 2026-12-12. Source inspected in dirty `feat/const-data` at `c444b3e7670c`. Recheck the named symbols and baseline before implementation. Use one focused discriminator during development. Defer workspace certification. On adoption, track the decision, baseline failures and results in the owning checkpoint, then leave a walkthrough and handoff with unresolved risks. Stop for any change to semantic authority, observable errors or the equality oracle.
