---
ticket_code: T0238
---

# opt.compile.retained-check-worker — Qualify a retained check worker

State: **PLANNED**  
Priority: **P0 / gated**

[T0157](../closed/opt.compile.archon.exact-noop-root-check.md) closes the exact build-backed hit only. Phase B remains no-go until compiler-only publication cost, capability policy and independent admission authority are established. [T0177](../open/opt.compile.archon.typed-check-prior-acquisition.md) separately owns changed-source acquisition.


## Compiler incremental scope and acceptance

The following requirements govern the residual scope of the linked proposals. Historical plans and measurements remain in the proposal history. Recheck source symbols before implementation.

### 01 · Retained check worker

A check-only request may retain a successful compiler-owned generation only after exact input and authority equality is established. Include discovery and negative lookups, source bytes and paths, target/options, compiler, Universe, framework and ordered dependency identities. Use a coherent request view; failed, cancelled or racing checks cannot replace the last good generation.

If the decision authorizes a worker, route eligible standalone production checks through the existing compiler path. Exclude development, test, image and documentation requests until their obligations are supported. Validate discovery and source reads against one coherent view, including same-size replacements and negative lookups. Watcher events may force a miss.

The optional Archon transport needs a versioned private endpoint, authenticated compatible peers, bounded memory and idle eviction. Serialize requests per compatible owner, release package locks before client waits and preserve one-shot fallback for transport failure. Semantic failures retain their normal exit status. A successful check must not publish a root build artifact.

**Acceptance**

Phase B remains no-go pending an independent admission/capability decision and measured compiler-only publication cost. If authorized, prove two in-process requests before an opt-in private worker. Compare cold diagnostics and exit status across edits, revert, corruption, changed authority, races and eviction. Require zero root capture, semantic updates and providers on an eligible second request, and measure end-to-end client cost.

[Planning record](../../plans/optimization/compiler/incremental/01-retain-exact-check-generations.md) · [Original proposal](../../logs/planning/optimization/compiler/incremental/proposal-history/01-retain-exact-check-generations.md)

Source entry points to recheck

- [archon/src/build.rs](../../../../archon/src/build.rs)
- [telos-core/src/toolchain/execute.rs](../../../../telos-core/src/toolchain/execute.rs)
