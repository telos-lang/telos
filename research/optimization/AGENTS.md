# Optimization research agent contract

Follow repository-level AGENTS.md and any narrower guidance. Begin with the initiative README, STATUS, CHARTER, QUESTIONS and FINDINGS; verify the live tree and relevant existing tickets. Preserve unrelated work, release/debug targets and incremental caches. Do not change production code, activate tickets, commit or push unless explicitly authorized.

## Mission

Document **how optimization or feature X is actually implemented in language/runtime Y**, at a level suitable for a Telos principal architect to design and plan a production implementation. A high-level survey is insufficient. Use primary literature, normative documentation, upstream source code, tests, benchmarks and revision history. Trace real execution and compilation paths from entry point to final machine/runtime operation; inspect slow paths as well as fast paths. Do not infer implementation merely from a paper or feature name.

## Required analysis

For each implementation, identify its upstream repository, revision/tag, target architecture, configuration, relevant source paths, symbols, call graph and authoritative semantics. Record:

- Problem, observable contract, assumptions, preconditions, non-goals and target workload.
- Compiler/runtime pipeline placement, pass ordering, dependencies, input/output IR, analysis results, invalidation and consumers.
- Concrete types, structs, enums, interfaces, ownership, lifetimes, object/field layouts, ABI, representation choices and storage costs; quote relevant complete definitions or cohesive functions when licensing permits.
- Algorithms with actual control/data flow, transfer functions, worklists, termination, complexity, memory use, heuristics, budgets and fallbacks; explain why each step is required.
- Transformation walkthroughs: source → original IR → transformed IR → lowered code → runtime behavior; identify exactly which operations, allocations, checks, dispatches or copies disappear and which remain.
- Correctness invariants, proof obligations, failure/exception behavior, identity, effects, aliasing, concurrency, GC/RC and interoperability implications where relevant.
- Performance mechanisms, cost models, compile-time tradeoffs, upstream benchmark evidence and conditions, counterexamples and regressions.
- Telos correspondence: live source paths/symbols, gaps, owner layer, reusable infrastructure, required representation and interface changes, viable implementation slices, test and measurement requirements.

Use the shared [source audit template](templates/source-audit.md) and [literature review template](templates/literature-review.md). Prefer one coherent dossier per mechanism and implementation, split into files only when useful.

## Source collection and attribution

Record immutable permalinks (commit plus file and line range), revision, license and access date. Preserve exact source excerpts in fenced blocks, identify verbatim versus adapted snippets, retain required attribution and notices, and quote full definitions/interfaces/functions only to the extent permitted by the source license and applicable quotation limits. Do not silently rewrite quoted code. Link to larger source regions rather than mirroring entire repositories or copyrighted documents; use revision-pinned local clones outside tracked research artifacts if necessary. Distinguish upstream documentation claims from source-confirmed behavior and independent measurements.

## Evidence and transfer

Use evidence classifications in methodology/evidence-requirements.md. Separate fact, derivation, hypothesis and proposed Telos design. Compare alternative implementations using equivalent semantics, representation, workload and hardware; do not assume equal algorithm names imply equal performance. Explain remaining overhead and what Telos must implement to remove it. Specify verification for both correctness and runtime/compiler cost before claiming parity.

Update STATUS, FINDINGS and QUESTIONS at durable checkpoints. Keep large traces, builds and clones out of Git; retain compact reproducible evidence and provenance. Reuse existing Telos instrumentation. Research outputs must support a patch-grade plan, not invent unsupported source paths or interfaces.
