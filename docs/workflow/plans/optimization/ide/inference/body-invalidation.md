# Limit body checking to the edit and its actual readers

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. Related compiler and qualification work stays with [opt.semantic.retained-session-delta-floor](../../../../tasks/open/opt.semantic.retained-session-delta-floor.md), [opt.compile.incremental-query-locality](../../../../tasks/open/opt.compile.incremental-query-locality.md).


[Roadmap](README.md) · Second implementation priority · Proposed investigation

Changing a local expression can alter its hint without changing anything a caller observes. A superficially similar edit can change an inferred result or a static value that another module reads. The scheduler needs to distinguish those cases using observed inputs and products.

## Use two controls and one failing workload

The [retained sibling test](../../../../../../telos-core/tests/core/modules/plan_parity.rs#L661) showed that initialization checks both methods, an exact repeat checks neither, and the edit and revert check only the edited method. Keep this as a positive control for the compiler. In the LSP, 64 siblings add about 26 ms to the current median. That difference alone cannot tell us whether the extra time went to parsing, validation, solving or index construction.

The retained Archon trace (unavailable in this checkout, `../../../../logs/opt/results/debug-2026-12-12/continuation/retained-providers.txt`) gives a harder case. The first Ecom edit entered the checker 272 times for 250 distinct keys across 39 modules. The revert entered it 44 times for 22 keys across five modules. Each had 22 entries beyond the distinct count. The larger difference is how many keys entered at all. First explain that population, then investigate repeated entries.

Ecom's LSP currently fails during discovery. Use that Archon trace to design the questions. Collect independent LSP evidence on the small fixtures and Semver. Never attribute those 272 calls to an editor edit.

## Trace the decision at each boundary

| Boundary | Evidence to capture |
|---|---|
| [Initial work sets](../../../../../../telos-semantic/src/session.rs#L3176) | Changed body or declaration, retired producer, old dependent, trait-relative default, structural change or first deep analysis |
| [Dependency replay](../../../../../../telos-semantic/src/db/query.rs#L3864) | The first prerequisite without current evidence and its eventual state after its provider runs |
| [Body query](../../../../../../telos-semantic/src/db/query.rs#L7342) | Required signature kind, definition observation, provisional or final environment, input fingerprint and reuse decision |
| [Source relocation](../../../../../../telos-semantic/src/db/query.rs#L7607) | Old and new ranges, retained source availability, token correspondence and semantic product check |
| [Actual checker entry](../../../../../../telos-semantic/src/db/query.rs#L7805) | Body or expression checker, callable identity, attempt, duration, terminal outcome and newly discovered dependencies |
| [Convergence](../../../../../../telos-semantic/src/session.rs#L12012) | Why work was parked, what changed before retry and which readers were admitted after a product transition |
| [Publication](../../../../../../telos-semantic/src/session.rs#L15738) | Formal, advisory, source-index and diagnostic effects, including modules visited without body execution |

Group records by workspace generation, document revision, stable callable identity and attempt. Preserve the distinction between module functions, declaration members, implementation methods, witnesses and generated callables. Names alone can merge unrelated owners or overloads.

For each candidate keep its original admission reason, the first failed reuse check, the producer key and the previous observation. Record the producer's current input and product after settlement. When no edge caused entry, record the direct reason, such as a new body or missing prior product. A digest absent during replay is different from a changed digest.

## Worked decision examples

Suppose method B read method A's effective signature in the prior revision. Method C shares the file but has no observed dependency on A. These are proposed test scenarios.

| Change in A | What to expect from B | What to check for C |
|---|---|---|
| Change `a + 1` to `a < 1` in an unused local. The returned expression stays `a`. | Validate the existing observation if A's effective result and all other inputs remain stable. | No checker entry caused solely by sharing a file. |
| Change a return expression in a fixture where the return is inferred | Recheck B if the result it observed changed. Check further readers only when their observations change. | A later source position may require relocation. |
| Insert a line before both methods | Refresh source coordinates and diagnostics. Reuse semantic work where correspondence is proven. | The same coordinate rules apply even without a dependency on A. |
| Replace an implementation without changing its printed signature | Inspect the defining-owner edge and dispatch selection. Old observations may no longer describe the call. | Check for actual selection or witness dependencies before expecting reuse. |
| Change a static constant discovered during checking | Park an unsettled reader and resume when its required producer is ready. | No synthetic edge to every method in the module. |

## How to choose the correction

1. **Admitted and reused cheaply.** Leave the current scheduling rule alone unless candidate traversal is a measured cost. The existing session deliberately separates requesting work from discarding products.
2. **Dependency temporarily unavailable.** Trace the owner that must make it current. If it later publishes the same product, investigate ordering or deferred validation. Never copy the old observation forward to make it appear current.
3. **Real product change.** Follow the recorded readers. A changed product may legitimately reach many modules. Use the dependency index and current observations to stop propagation when a subsequent product is stable.
4. **Same callable entered twice.** Compare the two attempts' definition, environment, witness selection, observed edges and newly discovered dependencies. A late constant or provisional environment may justify another pass. Coalesce only work proven equivalent and preserve budget accounting and cancellation.
5. **Only provenance changed.** Use the existing relocation path. Missing source bytes, ambiguous token correspondence or a changed definition observation require the normal fallback.
6. **Few checker entries but a large time increase.** Measure full-document parse, source-index assembly, declaration-index comparison, advisory production and publication separately. Increasing the number of siblings also changes source size. Add a similar-size file padded with comments to separate size from callable count.

Change one decision at a time. Keep the existing worklist and database responsible for scheduling and invalidation. A new owner, dependency semantics or fallback rule requires review before implementation.

## Verification

Extend [recomputation metrics and parity tests](../../../../../../telos-semantic/tests/semantic/incremental/recomputation_metrics.rs). Existing tests cover unused exports, exact consumers under high fan-out, hierarchy edits and presentation parity. Reuse their fixtures and extend the projection where it omits the changed binding or source range.

Compare each successful revision to a fresh analysis of the same workspace with the same overlays. Include definitions, effective returns, hover, hint locations, diagnostics and the dependencies needed by the next revision. After a cancellation or malformed edit, verify recovery with a change in another file and an exact-text revert. A warm result can look right once while retaining a wrong edge that fails on the next edit.

Report candidate count, unique checker keys, total checker entries, repeated attempts, relocations, changed products and time to the correct hint. A smaller count is useful only when the negative controls still invalidate their readers.
