# Decide when a current type hint can safely reach the editor

**Implementation ownership** [LSPX002](../../../../../implementation/LSPX002-lsp-performance/PROGRAM.md) owns language-server performance. This page supplies the local experiment and acceptance steps.


[Roadmap](README.md) · Conditional design investigation

The measured response after refresh takes about 0.2–0.3 ms at the median. The open question is how long a correct fact waits between inference and refresh. A value seen midway through a solver pass may still change during convergence. Establish when a result becomes safe to present before changing the publication contract.

## Existing path

1. [Backend::did_change](../../../../../../telos-lsp/src/backend.rs#L1465) updates the full document, records its revision and passes the parsed overlay to the worker.
2. [The analysis worker](../../../../../../telos-lsp/src/analysis_service.rs#L775) applies the overlay through the persistent semantic session. A newer epoch can cancel the computation. The worker checks staleness before making the result visible.
3. [SemanticPublicationEffects](../../../../../../telos-semantic/src/session.rs#L15746) describes changed products. In this checkout, formal changes use the changed-module set. Advisory changes use that set when full advisory analysis is requested. These signals are broader than a comparison of rendered labels.
4. [The LSP conversion](../../../../../../telos-lsp/src/analysis_service.rs#L951) requests hint refresh for formal or advisory changes. [The event loop](../../../../../../telos-lsp/src/backend.rs#L1300) visits affected open documents for diagnostics before scheduling refresh. [PublicationRefresh](../../../../../../telos-lsp/src/backend.rs#L332) coalesces concurrent refresh requests.
5. [RequestContext](../../../../../../telos-lsp/src/request_context.rs#L62) maps the URI to a compiler module and checks the source text. [The hint provider](../../../../../../telos-lsp/src/inlay_hints.rs#L29) requires an exact match and asks [the semantic editor query](../../../../../../telos-semantic/src/editor.rs#L218) for the visible range. It then applies the user's hint policy and converts offsets to protocol positions.

This path already has one publication cell and a well-defined semantic owner. Keep both for the first experiment.

## Measure the time that could actually be saved

Add diagnostic timestamps for the edited binding. Correlate them with the workspace session, generation, batch epoch, document revision, module and stable binding identity where available. Use a single monotonic clock for all server marks.

| Mark | Record when | Interpretation |
|---|---|---|
| Candidate | The checker first observes a possible type | Exploratory only. May change later. |
| Settled | The owning semantic computation finishes and its observed prerequisites are current | An experimental mark. Record later invalidations and retries. |
| Editor facts ready | Required binding, source mapping, presentation and applicable advisory inputs exist together | Earliest point to evaluate a proposed projection. |
| Committed | The accepted snapshot enters the publication cell | Existing request handlers can consume it. |
| Diagnostics complete | The event loop finishes affected-document diagnostic sends | Measures how other open files delay refresh. |
| Refresh scheduled and sent | The coalescer accepts the change and the request leaves the server | Separates event-loop work from client transport. |

Compare every candidate with the eventual committed result. If no defensible settled point exists, mark it unknown. A retrospective match on one edit does not prove a safe early result. Attribute time to the last required prerequisite, including any later invalidation. Test one, five and twenty open documents with independently varied diagnostic volume.

## Choose the least invasive change the trace supports

### A committed snapshot waits behind diagnostics

Measure scheduling the existing coalesced hint refresh immediately after the current snapshot becomes visible. Preserve diagnostic delivery, versions and eventual completion. A refresh request must not block the event loop while waiting for a client reply. Check the delayed-client case, including a second publication arriving during completion of the first refresh.

Keep this change only if the refresh moves earlier in real sessions, the handler reads an exact snapshot, diagnostics remain correct and the number of requests stays bounded. A negligible post-commit delay closes this line of work.

### Most time precedes settlement

Return to [signature validation](baseline-signatures.md) and [body scheduling](body-invalidation.md). Early publication cannot recover time spent waiting for a type to become valid. Avoid background jobs that recompute the same inference or bypass formal checking.

### A settled binding consistently waits for unrelated work

Prepare an architectural decision before implementing a separate publication. The narrowest candidate is an immutable, compiler-owned projection of the current binding facts and their source locations. The proposal must answer all of the following.

- Which existing product proves the type, and which operation certifies that all observations are current?
- How does a request bind the document, source identity, workspace generation, semantic authority and line index to the same revision?
- What invalidates the projection after a dependency-only edit, cancellation, configuration change, close, rename or workspace restart?
- How does hover consume compatible facts? What happens when the full snapshot arrives, particularly if it omits or contradicts the hint?
- What happens to an unchanged visible hint during a malformed edit? Which policies hide unknown, heuristic, explicit or obvious types?
- How much duplicate memory, additional computation and refresh traffic does the design introduce?

Before any user-visible experiment, compute the proposed projection privately and compare it with the ordinary final answer. Compare absence as well as presence, label, tooltip, source position and formal versus advisory origin. Record mismatches, including cancelled revisions that must never become visible. An unexplained discrepancy blocks publication.

## Race and correctness tests

| Sequence | Required behavior |
|---|---|
| Arithmetic → comparison → arithmetic before the first solve finishes | Only the latest applicable result becomes visible. No infrastructure error for ordinary cancellation. |
| Current text → edit an imported declaration → identical current text | A matching text string alone cannot validate old dependency evidence. |
| Insert a blank line and a non-ASCII character before the binding | Label follows its new position in the negotiated protocol encoding. |
| Add an explicit annotation or delete the binding | The old inferred hint disappears. An empty list is correct here. |
| Change a trait default or witness while a request is pending | Recheck actual observations and reject stale results. |
| Change files while the client delays refresh acknowledgement | Preserve the pending refresh for the newest committed facts. No unbounded refresh loop. |

Extend [the JSON-RPC tests](../../../../../../telos-lsp/tests/jsonrpc_inlay_hints.rs), the worker gate tests and the refresh-coalescing tests. Add a negative request while the worker is blocked and a positive request after exact publication. Keep the LSP free of speculative type inference. Advisory evidence must never strengthen a formal claim.
