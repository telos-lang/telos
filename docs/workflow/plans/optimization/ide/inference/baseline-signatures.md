# Avoid rebuilding identical baseline signatures

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. Related compiler and qualification work stays with [opt.compile.archon.borrow-current-callable-signatures](../../../../tasks/closed/opt.compile.archon.borrow-current-callable-signatures.md), [opt.semantic.retained-session-delta-floor](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md).


[Roadmap](README.md) · First implementation priority · Proposed experiment

The first patch saved writes to the semantic database. The next question is how much work the compiler does before it knows those writes are unnecessary. A local expression such as `a < 1` may need a comparison signature. It should be possible to explain why the session also visits any unrelated built-in callable.

## Follow one callable through the existing system

1. [SemanticWorkspaceSession::from_baseline](../../../../../../telos-semantic/src/session.rs#L2132) starts with a session store and a collection of base callable signatures. The [base signature loop](../../../../../../telos-semantic/src/session.rs#L6832) walks this collection. It distinguishes immutable query roots, already current dependencies, enum-owned getters and retained source contracts awaiting their real providers.
2. [query_bootstrap_callable_signature](../../../../../../telos-semantic/src/db/query.rs#L4364) asks the declaration-contract provider for the declaration facts. A contract describes what the declaration promises. The effective signature also carries return validation and inferred return evidence from the body. These can change independently.
3. [query_callable_effective_signature](../../../../../../telos-semantic/src/db/query.rs#L4409) composes the effective result from the current contract. Its input depends on the contract's input and product fingerprints. A change in body evidence can still change the result while that input stays the same.
4. [refresh_callable_signature_provenance](../../../../../../telos-semantic/src/db/mod.rs#L1461) can now keep the previous allocation when every field, diagnostic and ownership check matches. At this point cloning, composition, fingerprinting and lookup may already have happened.

The earlier profile (unavailable in this checkout, `../../../../logs/opt/results/ide-inference-2026-12-13/03-semantic-profile.md`) found 538 of 1,103 semantic-update stack samples under the base signature call site. It used a debug server before the latest reuse patch. Nested samples overlap. Reprofile the current candidate before estimating how much release time remains here.

## First patch should explain the work

Instrument the loop and the provider separately in a diagnostic build. Use the existing semantic observability feature and database lifecycle events. Distinguish calls from the base loop, trait declarations and effective surfaces. A counter inside the shared provider alone mixes them.

| Measurement per revision | Question it answers |
|---|---|
| Base entries visited, immutable hits, current hits, deferrals, provider calls | Is traversal or provider execution the common case? |
| Contract projections, portable input hashes, portable product hashes, effective constructions | Which operations survive a successful validation? |
| Current hits, revalidations, provenance refreshes, replacements and blocked outcomes | How often does work produce a different row? |
| Time in traversal, contract formation, composition, hashing, validation and publication | Which change can affect the 127 ms interval? |
| First mismatching field or edge and its producer | Why was ordinary reuse insufficient? |

Count each visit once by terminal outcome. Record separately how many operations occurred inside that outcome. Use exclusive time for nested phases or show their nesting explicitly. Distinguish cancellations from failures. Keep full keys only in bounded diagnostic samples and avoid formatting every key inside the timed loop.

Compare first open, first edit, second edit, an unchanged-type arithmetic edit, a comparison and a revert. Run the same changes in the one-method and 64-sibling fixtures. If the base counts stay stable while sibling work rises, investigate that difference in [body invalidation](body-invalidation.md). If the baseline costs little after optimization, stop this experiment.

## Candidate implementation order

### Borrow before allocating

Start at the base-loop call site. Identify values cloned only to check equality or compute a fingerprint. Pass borrowed inputs through private helpers where their lifetimes permit it. Materialize an owned product at the point where the provider actually needs to publish or return one. Keep public query interfaces and the existing provider responsible for every miss.

Validate this change in isolation. Count removed constructions even when a query still needs a digest. Reject a change that merely moves the allocation to an earlier lookup or retains a complete second signature table.

### Reuse a proven baseline input

Consider skipping repeated fingerprint work only if profiling justifies it. First prove what makes the input stable. The [portable hash functions](../../../../../../telos-semantic/src/db/fingerprint.rs#L2329) interpret types through the store and distinguish source-sensitive inputs from semantic products. A matching callable ID, pointer, prior generation or type-store index cannot establish equivalence.

For the first experiment, restrict eligibility to a baseline-owned declaration whose input identity and type interpretation can already be proven by the owning session. Require the same producer, current contract evidence, complete effective state and matching diagnostics and spans. Preserve the ordinary current-revision validation and transaction rollback. If the session cannot prove those facts without reproducing the expensive work, keep the normal provider and record the missing evidence.

Avoid extending the optimization initially to tracked source declarations, trait defaults, generated accessors, imported prior generations or a transition between native and source implementations. These paths carry additional ownership or dependency rules. Never let a dependency-free bootstrap provider overwrite a tracked contract.

### Reduce traversal only with a complete account of readers

If per-entry work becomes cheap and an all-entry walk still dominates, record which later consumers rely on that walk to make evidence current. [SemanticDb::dependency_fingerprint](../../../../../../telos-semantic/src/db/mod.rs#L351) distinguishes local validation from immutable evidence. A retained local row may be unavailable until its owner validates it in the current revision.

A narrower worklist needs an explicit answer for first use, previously shallow modules, removed overlays, unobserved new readers and same-revision invalidation. Compare proposed selections with the full walk in a diagnostic build. Any missed prerequisite stops this change. Changing query authority or validation lifetime requires architectural review.

## Acceptance cases

| Mutation | Required result |
|---|---|
| Unrelated arithmetic edit | Stable eligible signatures keep their products. Current evidence remains observable. |
| Move a method or parameter, keeping its meaning | Update source spans and diagnostic locations. Preserve the semantic product when valid. |
| Change inferred return or return validation with a stable declaration | The new effective state reaches consumers. |
| Change a contract or replace the defining implementation | The correct producer refreshes its row and dependency observations. |
| Remove a default or generated member | Retire old authority and any body-derived evidence. |
| Cancel between validation and publication, then retry | Restore the prior committed products and produce the same final snapshot as a fresh session. |

Start with [the existing signature regression](../../../../../../telos-semantic/tests/semantic/impls/queries.rs#L3092) and the moved-provenance tests in the same file. Add cases for changed diagnostics, source identity and rollback where the proposed shortcut first becomes eligible. Prove both that the expected work disappeared and that a changed input still takes the slower path. Use [paired release runs](verification.md) to decide whether the saving reaches the editor.
